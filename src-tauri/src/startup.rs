// The minimized launch flag, autostart registration and initially hidden window.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

use std::{ffi::OsStr, sync::Mutex};

use serde::Serialize;
#[cfg(windows)]
use tauri::utils::{config::BundleType, platform::bundle_type};
use tauri::{AppHandle, Manager};
#[cfg(windows)]
use tauri_plugin_autostart::{AutoLaunchManager, ManagerExt};
#[cfg(windows)]
use winreg::{
    enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_SET_VALUE},
    RegKey,
};

use crate::desktop;

pub const MINIMIZED_FLAG: &str = "--minimized";

pub fn minimized_launch(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> bool {
    args.into_iter()
        .skip(1)
        .any(|arg| arg.as_ref() == MINIMIZED_FLAG)
}

enum Phase {
    Initializing { show: bool },
    Ready,
}

impl Phase {
    fn second_launch(&mut self, minimized: bool) -> bool {
        if minimized {
            return false;
        }
        match self {
            Self::Initializing { show } => {
                *show = true;
                false
            }
            Self::Ready => true,
        }
    }

    fn ready(&mut self, tray_available: bool) -> bool {
        match std::mem::replace(self, Self::Ready) {
            Self::Initializing { show } => show || !tray_available,
            Self::Ready => false,
        }
    }
}

pub struct LaunchState(Mutex<Phase>);

impl LaunchState {
    pub fn new(minimized: bool) -> Self {
        Self(Mutex::new(Phase::Initializing { show: !minimized }))
    }
}

pub fn second_launch(app: &AppHandle, args: Vec<String>) {
    let show = app
        .state::<LaunchState>()
        .0
        .lock()
        .expect("startup state")
        .second_launch(minimized_launch(args));
    if show {
        desktop::restore(app);
    }
}

pub fn ready(app: &AppHandle, tray_available: bool) {
    let show = app
        .state::<LaunchState>()
        .0
        .lock()
        .expect("startup state")
        .ready(tray_available);
    if show {
        desktop::restore(app);
    }
}

trait Registration {
    fn registered(&self) -> Option<bool>;
    fn set_registered(&self, enabled: bool) -> bool;
}

#[cfg(windows)]
const RUN_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run";

#[cfg(windows)]
struct WindowsRegistration<'a> {
    manager: &'a AutoLaunchManager,
    app_name: &'a str,
}

#[cfg(windows)]
impl Registration for WindowsRegistration<'_> {
    fn registered(&self) -> Option<bool> {
        let entry = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(RUN_KEY)
            .and_then(|key| key.get_value::<String, _>(self.app_name));
        match entry {
            Ok(_) => self.manager.is_enabled().ok(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(false),
            Err(_) => None,
        }
    }

    fn set_registered(&self, enabled: bool) -> bool {
        // The plugin tries the machine Run key first. Only call it when
        // Windows denies machine writes, so the change stays per-user.
        if !RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE)
            .is_err_and(|error| error.kind() == std::io::ErrorKind::PermissionDenied)
        {
            return false;
        }
        if enabled {
            self.manager.enable().is_ok()
        } else {
            self.manager.disable().is_ok()
        }
    }
}

#[derive(Serialize)]
pub struct RegistrationState {
    enabled: Option<bool>,
    error: Option<&'static str>,
}

fn read_or_change(registration: &impl Registration, requested: Option<bool>) -> RegistrationState {
    let write_ok = requested.is_none_or(|enabled| registration.set_registered(enabled));
    let enabled = registration.registered();
    let error = if !write_ok || (enabled.is_some() && requested.is_some() && enabled != requested) {
        Some("Could not change startup registration. Open Oriole normally from Start and check Windows Settings > Apps > Startup.")
    } else if enabled.is_none() {
        Some("Could not read startup registration. Reopen Settings to retry.")
    } else {
        None
    };
    RegistrationState { enabled, error }
}

fn registration_state(_app: &AppHandle, _requested: Option<bool>) -> RegistrationState {
    #[cfg(windows)]
    if matches!(bundle_type(), Some(BundleType::Nsis | BundleType::Msi)) {
        let manager = _app.autolaunch();
        let registration = WindowsRegistration {
            manager: &manager,
            app_name: &_app.package_info().name,
        };
        return read_or_change(&registration, _requested);
    }
    RegistrationState {
        enabled: None,
        error: Some("Install Oriole with the Windows installer to change startup registration."),
    }
}

/// Windows Settings > Apps > Startup. Fixed here: the shell never passes a URL.
const STARTUP_SETTINGS_URI: &str = "ms-settings:startupapps";

/// Opens Startup apps in Windows Settings, where people can check what Windows allows.
#[tauri::command]
pub fn open_startup_settings(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url(STARTUP_SETTINGS_URI, None::<&str>)
        .map_err(|error| format!("Could not open Windows Settings. {error}"))
}

#[tauri::command]
pub fn startup_registration(app: AppHandle) -> RegistrationState {
    registration_state(&app, None)
}

#[tauri::command]
pub fn set_startup_registration(app: AppHandle, enabled: bool) -> RegistrationState {
    registration_state(&app, Some(enabled))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn only_an_exact_argument_after_the_executable_counts() {
        assert!(minimized_launch(["Oriole.exe", "--minimized"]));
        for args in [
            vec!["--minimized"],
            vec!["Oriole.exe"],
            vec!["Oriole.exe", "--minimized=true"],
            vec!["Oriole.exe", "--Minimized"],
            vec!["Oriole.exe", " --minimized"],
            vec!["Oriole.exe", "--other --minimized"],
        ] {
            assert!(!minimized_launch(args));
        }
    }

    #[test]
    fn four_launch_cases_select_the_expected_window_action() {
        for minimized in [false, true] {
            let mut phase = Phase::Initializing { show: !minimized };
            assert_eq!(phase.ready(true), !minimized);
            assert!(!phase.second_launch(true));
            assert!(phase.second_launch(false));
        }
    }

    #[test]
    fn tray_failure_or_an_early_ordinary_launch_shows_the_window() {
        let mut without_tray = Phase::Initializing { show: false };
        assert!(without_tray.ready(false));
        let mut ordinary = Phase::Initializing { show: false };
        assert!(!ordinary.second_launch(false));
        assert!(!ordinary.second_launch(true));
        assert!(ordinary.ready(true));
        let mut quiet = Phase::Initializing { show: false };
        assert!(!quiet.second_launch(true));
        assert!(!quiet.ready(true));
    }

    #[derive(Default)]
    struct FakeRegistration {
        registered: Cell<bool>,
        fail_write: bool,
        fail_read: bool,
        reads: Cell<usize>,
        writes: Cell<usize>,
    }

    impl Registration for FakeRegistration {
        fn registered(&self) -> Option<bool> {
            self.reads.set(self.reads.get() + 1);
            (!self.fail_read).then(|| self.registered.get())
        }

        fn set_registered(&self, enabled: bool) -> bool {
            self.writes.set(self.writes.get() + 1);
            if self.fail_write {
                return false;
            }
            self.registered.set(enabled);
            true
        }
    }

    #[test]
    fn registration_is_only_written_for_switch_changes_and_then_read_back() {
        let backend = FakeRegistration::default();
        assert_eq!(read_or_change(&backend, None).enabled, Some(false));
        assert_eq!(backend.writes.get(), 0);
        for enabled in [true, false] {
            let state = read_or_change(&backend, Some(enabled));
            assert_eq!(state.enabled, Some(enabled));
            assert_eq!(state.error, None);
        }
        assert_eq!(backend.writes.get(), 2);
        assert_eq!(backend.reads.get(), 3);
    }

    #[test]
    fn rejected_write_reports_an_error_and_returns_the_actual_registration() {
        let backend = FakeRegistration {
            registered: Cell::new(true),
            fail_write: true,
            ..Default::default()
        };
        let state = read_or_change(&backend, Some(false));
        assert_eq!(backend.writes.get(), 1);
        assert_eq!(backend.reads.get(), 1);
        assert_eq!(state.enabled, Some(true));
        assert!(state.error.unwrap().contains("Settings > Apps > Startup"));
        let unavailable = FakeRegistration {
            fail_read: true,
            ..Default::default()
        };
        let state = read_or_change(&unavailable, None);
        assert_eq!(state.enabled, None);
        assert!(state.error.unwrap().contains("Reopen Settings"));
    }
}
