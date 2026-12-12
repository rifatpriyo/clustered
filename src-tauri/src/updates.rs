// Check for updates: finds the latest GitHub release, downloads its installer
// and runs it. Nothing here happens unless the person asks for it.
//
// It goes through Tauri's updater rather than running the newest .exe the
// GitHub API lists, because the updater checks the installer's signature
// against the public key built into this app. Without that check, anyone who
// could swap a release file would get their code run on this PC.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Mutex,
    },
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, EventTarget, Manager, State};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

use crate::{desktop, trace::link_trace};

/// What tauri.conf.json holds until a real key is pasted in (see the README).
const PLACEHOLDER_KEY: &str = "REPLACE_WITH_UPDATER_PUBLIC_KEY";
const NOT_SET_UP: &str = "Updates aren't set up in this build.";
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);
/// The longest the installer waits for the app to tidy up.
const TIDY_UP_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct Updates {
    /// What the last check found, for the install step.
    found: Mutex<Option<Update>>,
    installing: AtomicBool,
    /// The app has shut itself down to make way for the installer.
    closing: AtomicBool,
}

#[derive(Serialize)]
pub struct UpdateInfo {
    available: bool,
    current: String,
    version: Option<String>,
    notes: Option<String>,
    date: Option<String>,
}

#[derive(Clone, Serialize)]
struct Progress {
    downloaded: u64,
    total: Option<u64>,
}

#[derive(Clone, Copy)]
enum Step {
    Check,
    Install,
}

fn usable_key(key: &str) -> bool {
    let key = key.trim();
    !key.is_empty() && key != PLACEHOLDER_KEY
}

fn set_up(app: &AppHandle) -> bool {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|config| config.get("pubkey")?.as_str())
        .is_some_and(usable_key)
}

/// Adds the updater, unless this build has no real key to check downloads with.
pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    if set_up(app) {
        app.plugin(tauri_plugin_updater::Builder::new().build())?;
    }
    Ok(())
}

/// Asks the shell to open Settings at About and check, for the tray menu.
pub fn open_check(app: &AppHandle) {
    emit(app, "open-update-check", ());
}

fn emit<T: Serialize + Clone>(app: &AppHandle, event: &str, payload: T) {
    if let Err(error) = app.emit_to(EventTarget::webview("shell"), event, payload) {
        link_trace!("{event} failed: {error}");
    }
}

/// Plain words for the person. The detail only goes to the trace.
fn explain(error: &Error, step: Step) -> String {
    link_trace!("update failed: {error:?}");
    match error {
        // A reply that isn't JSON is also a decode error, but not an offline one.
        Error::Reqwest(error)
            if !error.is_builder()
                && (!error.is_decode() || error.is_timeout() || matches!(step, Step::Install)) =>
        {
            "Couldn't reach GitHub. Check your connection and try again."
        }
        Error::ReleaseNotFound | Error::TargetNotFound(_) | Error::TargetsNotFound(_) => {
            "No update information was found for the latest release."
        }
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => {
            "The download couldn't be verified, so it wasn't installed."
        }
        _ => match step {
            Step::Check => "Couldn't check for updates.",
            Step::Install => "Couldn't install the update.",
        },
    }
    .into()
}

#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    updates: State<'_, Updates>,
) -> Result<UpdateInfo, String> {
    if !set_up(&app) {
        return Err(NOT_SET_UP.into());
    }
    let exiting = app.clone();
    let updater = app
        .updater_builder()
        // For the check only. A download takes as long as it needs, but gives
        // up once the connection goes quiet.
        .timeout(Duration::from_secs(30))
        .configure_client(|client| {
            client
                .connect_timeout(Duration::from_secs(15))
                .read_timeout(Duration::from_secs(60))
        })
        // By default the installer reopens the app with the arguments this
        // copy was started with. After a quiet start at sign-in that would put
        // it back in the tray, so ask for a plain restart instead.
        .restart_after_install(false)
        .installer_arg("/R")
        .on_before_exit(move || tidy_up(&exiting))
        .build()
        .map_err(|error| explain(&error, Step::Check))?;
    let found = updater
        .check()
        .await
        .map_err(|error| explain(&error, Step::Check))?;
    let info = UpdateInfo {
        available: found.is_some(),
        current: app.package_info().version.to_string(),
        version: found.as_ref().map(|update| update.version.clone()),
        notes: found
            .as_ref()
            .and_then(|update| update.body.as_deref())
            .map(str::trim)
            .filter(|notes| !notes.is_empty())
            .map(str::to_owned),
        date: found
            .as_ref()
            .and_then(|update| update.raw_json.get("pub_date")?.as_str())
            .map(str::to_owned),
    };
    *updates.found.lock().expect("found update") = found;
    Ok(info)
}

/// Downloads and runs the update the last check found. On success this never
/// returns: the installer closes the app, then opens the new version.
#[tauri::command]
pub async fn install_update(app: AppHandle, updates: State<'_, Updates>) -> Result<(), String> {
    let update = updates
        .found
        .lock()
        .expect("found update")
        .clone()
        .ok_or("Check for updates first.")?;
    if updates.installing.swap(true, Ordering::AcqRel) {
        return Err("The update is already being installed.".into());
    }
    let result = download_and_run(&app, update).await;
    updates.installing.store(false, Ordering::Release);
    result
}

async fn download_and_run(app: &AppHandle, update: Update) -> Result<(), String> {
    let mut downloaded = 0u64;
    let mut reported: Option<Instant> = None;
    let installer = update
        .download(
            |chunk, total| {
                downloaded += chunk as u64;
                let due = reported.is_none_or(|last| last.elapsed() >= PROGRESS_INTERVAL);
                if due || total == Some(downloaded) {
                    reported = Some(Instant::now());
                    emit(app, "update-progress", Progress { downloaded, total });
                }
            },
            || {},
        )
        .await
        .map_err(|error| explain(&error, Step::Install))?;

    // The signature is good. It is checked once more just before it runs.
    emit(app, "update-installing", ());
    let outcome = tauri::async_runtime::spawn_blocking(move || update.install(installer)).await;
    let message = match outcome {
        Ok(Ok(())) => return Ok(()),
        Ok(Err(error)) => explain(&error, Step::Install),
        Err(error) => {
            link_trace!("update install stopped: {error}");
            "Couldn't install the update.".into()
        }
    };
    // The installer didn't start, but the app has already shut itself down for
    // it. Start again rather than stay half closed.
    if app.state::<Updates>().closing.load(Ordering::Acquire) {
        app.request_restart();
    }
    Err(message)
}

/// Runs just before the installer starts and the process ends, which skips
/// the usual exit event. Notification hooks belong to the main thread, so the
/// work happens there while this thread waits.
fn tidy_up(app: &AppHandle) {
    app.state::<Updates>()
        .closing
        .store(true, Ordering::Release);
    let (done, finished) = mpsc::channel();
    let main = app.clone();
    let queued = app.run_on_main_thread(move || {
        desktop::exit(&main);
        main.cleanup_before_exit();
        let _ = done.send(());
    });
    if queued.is_err() || finished.recv_timeout(TIDY_UP_TIMEOUT).is_err() {
        link_trace!("the app did not tidy up before the update");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_need_a_real_key() {
        assert!(!usable_key(""));
        assert!(!usable_key("  "));
        assert!(!usable_key(PLACEHOLDER_KEY));
        assert!(usable_key("dW50cnVzdGVkIGNvbW1lbnQ6"));
    }

    #[test]
    fn failures_read_as_plain_words() {
        assert_eq!(
            explain(&Error::ReleaseNotFound, Step::Check),
            "No update information was found for the latest release."
        );
        let mismatch = Error::SignedVersionMismatch {
            signed: "0.5.0".into(),
            announced: "0.5.1".into(),
        };
        assert_eq!(
            explain(&mismatch, Step::Install),
            "The download couldn't be verified, so it wasn't installed."
        );
        let status = Error::Network("404".into());
        assert_eq!(explain(&status, Step::Check), "Couldn't check for updates.");
        assert_eq!(
            explain(&status, Step::Install),
            "Couldn't install the update."
        );
    }
}
