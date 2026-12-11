// Carries people over from Messaging (the app's name before v0.4.0).
//
// Tauri names the app's folders after the identifier, which changed from
// app.desktop-messaging to app.oriole. Every service sign-in lives in the old
// local folder, so both folders are moved (never copied) before the shell
// window exists. If a move can't happen, Oriole stops and says why rather than
// start with empty profiles while the old ones still exist.

use std::{
    io,
    path::{Path, PathBuf},
};

use tauri::{App, Manager};

use crate::trace::link_trace;

/// The identifier Messaging used, and so the name of its data folders.
pub const LEGACY_IDENTIFIER: &str = "app.desktop-messaging";
/// Messaging's name in the Run key and in Windows' startup approvals.
pub const LEGACY_PRODUCT_NAME: &str = "Messaging";
/// Messaging's banner icon, left in the toast icon folder.
const LEGACY_TOAST_ICON: &str = "messaging.png";

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The old folder became the new one.
    Moved,
    /// Both exist, so the new one is used and the old one is left alone.
    BothExist,
    /// No old folder: a fresh install, or the move already happened.
    NothingToMove,
}

/// Moves `old` to `new` if only `old` exists. A failed move leaves `old` as it was.
pub fn migrate_dir(old: &Path, new: &Path) -> io::Result<Outcome> {
    if !old.try_exists()? {
        return Ok(Outcome::NothingToMove);
    }
    if new.try_exists()? {
        return Ok(Outcome::BothExist);
    }
    // One rename on the same volume: every profile moves whole or not at all.
    std::fs::rename(old, new)?;
    Ok(Outcome::Moved)
}

fn legacy_sibling(new: &Path) -> Option<PathBuf> {
    Some(new.parent()?.join(LEGACY_IDENTIFIER))
}

/// Moves the roaming (settings) and local (profiles) folders. Returns false
/// when a move failed and Oriole must not start.
pub fn run(app: &App) -> bool {
    let path = app.path();
    let folders = [
        ("settings", path.app_config_dir()),
        ("profiles", path.app_local_data_dir()),
    ];
    let mut ok = true;
    // Each folder on its own, so a half-finished move completes next launch.
    for (kind, new) in folders {
        let Ok(new) = new else { continue };
        let Some(old) = legacy_sibling(&new) else {
            continue;
        };
        match migrate_dir(&old, &new) {
            Ok(Outcome::Moved) => link_trace!("migrate {kind} moved from {}", old.display()),
            Ok(Outcome::BothExist) => link_trace!(
                "migrate {kind} kept {}; {} was left alone",
                new.display(),
                old.display()
            ),
            Ok(Outcome::NothingToMove) => {}
            Err(error) => {
                eprintln!(
                    "Could not move {} to {}. {error}",
                    old.display(),
                    new.display()
                );
                ok = false;
            }
        }
    }
    if ok {
        clean_up(app);
    } else {
        explain_failed_move(crate::brand::name(app));
    }
    ok
}

#[cfg(windows)]
fn explain_failed_move(name: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION};
    let wide = |text: &str| -> Vec<u16> { text.encode_utf16().chain([0]).collect() };
    let text = wide(&format!(
        "{name} is moving your sign-ins and settings from Messaging. Quit Messaging (right-click its icon in the tray, then Quit), then open {name} again."
    ));
    let title = wide(name);
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_ICONINFORMATION,
        );
    }
}

#[cfg(not(windows))]
fn explain_failed_move(_name: &str) {}

/// Removes what Messaging registered with Windows. Best effort: each step
/// that fails writes a trace line and the rest carry on.
fn clean_up(app: &App) {
    if let Ok(icons) = app.path().app_local_data_dir() {
        let stale = icons.join("toast-icons").join(LEGACY_TOAST_ICON);
        match std::fs::remove_file(&stale) {
            Ok(()) => link_trace!("migrate removed {}", stale.display()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => link_trace!("migrate could not remove {}: {error}", stale.display()),
        }
    }
    #[cfg(windows)]
    windows::clean_up(app);
}

/// Startup at sign-in, as Messaging and Oriole register it.
pub trait StartupEntries {
    /// Whether Messaging is set to start at sign-in (registered and not
    /// turned off in Task Manager).
    fn legacy_enabled(&self) -> bool;
    /// Whether Messaging has any Run or startup approval entry left.
    fn legacy_present(&self) -> bool;
    fn remove_legacy(&self) -> io::Result<()>;
    fn enable_current(&self) -> io::Result<()>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Handover {
    /// Nothing of Messaging's is registered.
    Nothing,
    /// Messaging's entries were removed and Oriole now starts at sign-in.
    Enabled,
    /// Messaging's entries were removed; it was not set to start.
    Removed,
    /// Left alone, because only an installed Oriole can register itself.
    NotInstalled,
}

/// Moves "start at sign-in" from Messaging to Oriole. Oriole registers
/// itself before Messaging's entries go, so a failure never loses the choice.
pub fn hand_over_startup(entries: &impl StartupEntries, installed: bool) -> io::Result<Handover> {
    if !entries.legacy_present() {
        return Ok(Handover::Nothing);
    }
    if !installed {
        return Ok(Handover::NotInstalled);
    }
    let enabled = entries.legacy_enabled();
    if enabled {
        entries.enable_current()?;
    }
    entries.remove_legacy()?;
    Ok(if enabled {
        Handover::Enabled
    } else {
        Handover::Removed
    })
}

/// Windows' Task Manager marks a startup entry off by setting any of the
/// last eight bytes of its approval value; the autostart plugin reads it the same way.
fn approval_allows(value: Option<&[u8]>) -> bool {
    value.is_none_or(|bytes| bytes.len() < 8 || bytes[bytes.len() - 8..].iter().all(|b| *b == 0))
}

#[cfg(windows)]
mod windows {
    use std::io;

    use tauri::{
        utils::{config::BundleType, platform::bundle_type},
        App,
    };
    use tauri_plugin_autostart::ManagerExt;
    use winreg::{
        enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE},
        RegKey,
    };

    use super::{
        approval_allows, hand_over_startup, StartupEntries, LEGACY_IDENTIFIER, LEGACY_PRODUCT_NAME,
    };
    use crate::trace::link_trace;

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED_KEY: &str =
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

    pub(super) fn clean_up(app: &App) {
        let user = RegKey::predef(HKEY_CURRENT_USER);
        match user.delete_subkey_all(format!(
            r"Software\Classes\AppUserModelId\{LEGACY_IDENTIFIER}"
        )) {
            Ok(()) => link_trace!("migrate removed the Messaging notification identity"),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                link_trace!("migrate could not remove the Messaging notification identity: {error}")
            }
        }
        let entries = Registry { app };
        let installed = matches!(bundle_type(), Some(BundleType::Nsis | BundleType::Msi));
        match hand_over_startup(&entries, installed) {
            Ok(super::Handover::Nothing) => {}
            Ok(handover) => link_trace!("migrate startup {handover:?}"),
            Err(error) => link_trace!("migrate could not hand over startup: {error}"),
        }
    }

    struct Registry<'a> {
        app: &'a App,
    }

    fn value_exists(key: &str, read: impl FnOnce(&RegKey) -> io::Result<()>) -> bool {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(key, KEY_READ)
            .and_then(|key| read(&key))
            .is_ok()
    }

    fn remove_value(key: &str) -> io::Result<()> {
        let key = match RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(key, KEY_SET_VALUE)
        {
            Ok(key) => key,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        match key.delete_value(LEGACY_PRODUCT_NAME) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    impl StartupEntries for Registry<'_> {
        fn legacy_enabled(&self) -> bool {
            let registered = value_exists(RUN_KEY, |key| {
                key.get_raw_value(LEGACY_PRODUCT_NAME).map(drop)
            });
            let approval = RegKey::predef(HKEY_CURRENT_USER)
                .open_subkey_with_flags(APPROVED_KEY, KEY_READ)
                .and_then(|key| key.get_raw_value(LEGACY_PRODUCT_NAME))
                .ok();
            registered && approval_allows(approval.as_ref().map(|value| &value.bytes[..]))
        }

        fn legacy_present(&self) -> bool {
            [RUN_KEY, APPROVED_KEY].into_iter().any(|key| {
                value_exists(key, |key| key.get_raw_value(LEGACY_PRODUCT_NAME).map(drop))
            })
        }

        fn remove_legacy(&self) -> io::Result<()> {
            remove_value(RUN_KEY)?;
            remove_value(APPROVED_KEY)
        }

        fn enable_current(&self) -> io::Result<()> {
            self.app
                .autolaunch()
                .enable()
                .map_err(|error| io::Error::other(error.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn moves_the_old_folder_when_only_it_exists() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join(LEGACY_IDENTIFIER);
        let new = root.path().join("app.oriole");
        std::fs::create_dir_all(old.join("profiles/svc-discord")).unwrap();
        std::fs::write(old.join("profiles/svc-discord/Cookies"), "signed in").unwrap();
        assert_eq!(migrate_dir(&old, &new).unwrap(), Outcome::Moved);
        assert!(!old.exists());
        assert_eq!(
            std::fs::read_to_string(new.join("profiles/svc-discord/Cookies")).unwrap(),
            "signed in"
        );
    }

    #[test]
    fn leaves_both_alone_when_the_new_folder_exists() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join(LEGACY_IDENTIFIER);
        let new = root.path().join("app.oriole");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("appearance.json"), "old").unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(new.join("appearance.json"), "new").unwrap();
        assert_eq!(migrate_dir(&old, &new).unwrap(), Outcome::BothExist);
        assert_eq!(
            std::fs::read_to_string(old.join("appearance.json")).unwrap(),
            "old"
        );
        assert_eq!(
            std::fs::read_to_string(new.join("appearance.json")).unwrap(),
            "new"
        );
    }

    #[test]
    fn does_nothing_without_an_old_folder() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join(LEGACY_IDENTIFIER);
        let new = root.path().join("app.oriole");
        assert_eq!(migrate_dir(&old, &new).unwrap(), Outcome::NothingToMove);
        assert!(!new.exists());
        std::fs::create_dir_all(&new).unwrap();
        assert_eq!(migrate_dir(&old, &new).unwrap(), Outcome::NothingToMove);
    }

    #[test]
    fn a_failed_move_leaves_the_old_folder_untouched() {
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join(LEGACY_IDENTIFIER);
        // The destination's parent doesn't exist, so the rename fails.
        let new = root.path().join("missing").join("app.oriole");
        std::fs::create_dir_all(old.join("profiles")).unwrap();
        std::fs::write(old.join("profiles/Local State"), "kept").unwrap();
        assert!(migrate_dir(&old, &new).is_err());
        assert_eq!(
            std::fs::read_to_string(old.join("profiles/Local State")).unwrap(),
            "kept"
        );
        assert!(!new.exists());
    }

    #[test]
    fn the_old_folder_sits_next_to_the_new_one() {
        let new = Path::new(r"C:\Users\someone\AppData\Local\app.oriole");
        assert_eq!(
            legacy_sibling(new).unwrap(),
            Path::new(r"C:\Users\someone\AppData\Local").join(LEGACY_IDENTIFIER)
        );
    }

    #[derive(Default)]
    struct FakeEntries {
        present: bool,
        enabled: bool,
        fail_enable: bool,
        removed: Cell<bool>,
        calls: RefCell<Vec<&'static str>>,
        current: Cell<bool>,
    }

    impl StartupEntries for FakeEntries {
        fn legacy_enabled(&self) -> bool {
            self.enabled
        }
        fn legacy_present(&self) -> bool {
            self.present && !self.removed.get()
        }
        fn remove_legacy(&self) -> io::Result<()> {
            self.calls.borrow_mut().push("remove");
            self.removed.set(true);
            Ok(())
        }
        fn enable_current(&self) -> io::Result<()> {
            self.calls.borrow_mut().push("enable");
            if self.fail_enable {
                return Err(io::Error::other("denied"));
            }
            self.current.set(true);
            Ok(())
        }
    }

    #[test]
    fn startup_carries_over_then_the_old_entry_goes() {
        let entries = FakeEntries {
            present: true,
            enabled: true,
            ..Default::default()
        };
        assert_eq!(
            hand_over_startup(&entries, true).unwrap(),
            Handover::Enabled
        );
        assert!(entries.current.get());
        assert_eq!(*entries.calls.borrow(), ["enable", "remove"]);
        // Later launches find nothing left to do.
        assert_eq!(
            hand_over_startup(&entries, true).unwrap(),
            Handover::Nothing
        );
    }

    #[test]
    fn startup_turned_off_in_task_manager_stays_off() {
        let entries = FakeEntries {
            present: true,
            ..Default::default()
        };
        assert_eq!(
            hand_over_startup(&entries, true).unwrap(),
            Handover::Removed
        );
        assert!(!entries.current.get());
        assert_eq!(*entries.calls.borrow(), ["remove"]);
    }

    #[test]
    fn startup_is_left_alone_outside_an_installed_build_or_when_enabling_fails() {
        let entries = FakeEntries {
            present: true,
            enabled: true,
            ..Default::default()
        };
        assert_eq!(
            hand_over_startup(&entries, false).unwrap(),
            Handover::NotInstalled
        );
        assert!(entries.calls.borrow().is_empty());

        let failing = FakeEntries {
            present: true,
            enabled: true,
            fail_enable: true,
            ..Default::default()
        };
        assert!(hand_over_startup(&failing, true).is_err());
        assert_eq!(*failing.calls.borrow(), ["enable"]);
        assert!(failing.legacy_present());
    }

    #[test]
    fn task_manager_approval_reads_like_the_autostart_plugin() {
        assert!(approval_allows(None));
        assert!(approval_allows(Some(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])));
        assert!(!approval_allows(Some(&[
            3, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8
        ])));
    }
}
