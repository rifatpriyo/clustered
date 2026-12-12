use std::{
    collections::HashSet,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};

use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, AppHandle, Manager, State, Window, WindowEvent,
};

use crate::{notifications, services::Service, settings, taskbar, updates, webviews};

const TRAY_ID: &str = "oriole";
const SETTINGS_FILE: &str = "window-settings.json";

// A field missing from the file takes its value from `Default`.
#[derive(Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct WindowSettings {
    close_to_tray: bool,
    preload_chats: HashSet<Service>,
    taskbar_dot: bool,
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            close_to_tray: false,
            preload_chats: HashSet::new(),
            taskbar_dot: true,
        }
    }
}

impl WindowSettings {
    fn startup_chats(&self) -> Vec<Service> {
        Service::ALL
            .into_iter()
            .filter(|service| service.supports_preferences())
            .filter(|service| self.preload_chats.contains(service))
            .collect()
    }
}

#[derive(Default)]
pub struct Desktop {
    preferences: Mutex<WindowSettings>,
    quitting: AtomicBool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TraySettings {
    close_to_tray: bool,
    tray_available: bool,
    preload_chats: Vec<Service>,
    taskbar_dot: bool,
}

pub fn setup(app: &App) -> bool {
    let state = app.state::<Desktop>();
    if let Ok(path) = settings::path(app.handle(), SETTINGS_FILE) {
        *state.preferences.lock().expect("window settings") = settings::read(&path);
    }
    match create_tray(app) {
        Ok(()) => true,
        Err(error) => {
            eprintln!("Could not create the system tray icon. {error}");
            false
        }
    }
}

fn create_tray(app: &App) -> tauri::Result<()> {
    let name = crate::brand::name(app);
    let show = MenuItem::with_id(
        app,
        "show-window",
        format!("Open {name}"),
        true,
        None::<&str>,
    )?;
    let check = MenuItem::with_id(
        app,
        "check-for-updates",
        "Check for updates",
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(app, "quit", format!("Quit {name}"), true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &check, &quit_item])?;
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(tray_icon(app.handle())?)
        .tooltip(name)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show-window" => {
                restore(app);
            }
            "check-for-updates" => {
                if restore(app) {
                    updates::open_check(app);
                }
            }
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                restore(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// The tray draws at the small icon size (16 px at 100 %, 24 at 150 %), where
/// the icon file has a tuned layer. Shrinking the large window icon would
/// lose it, so load the small layer from the exe directly.
fn tray_icon(app: &AppHandle) -> tauri::Result<tauri::image::Image<'static>> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON};
        let size = match unsafe { GetSystemMetrics(SM_CXSMICON) } {
            size if size > 0 => size.unsigned_abs(),
            _ => 16,
        };
        if let Ok(icon) = tauri::image::Image::from_app_icon_resource(size) {
            return Ok(icon);
        }
    }
    app.default_window_icon()
        .map(|icon| icon.clone().to_owned())
        .ok_or(tauri::Error::InvalidIcon(std::io::Error::other(
            "The app icon is unavailable.",
        )))
}

/// "oriole", or "oriole · 3 unread" for three services with something unread.
pub fn set_tray_tooltip(app: &AppHandle, services: usize) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let unread = (services > 0).then(|| format!("{services} unread"));
    let tooltip = crate::brand::caption(crate::brand::name(app), unread.as_deref());
    if let Err(error) = tray.set_tooltip(Some(tooltip)) {
        crate::trace::link_trace!("tray tooltip failed: {error}");
    }
}

/// Draws the unread dot on the tray icon, or takes it off.
pub fn set_tray_dot(app: &AppHandle, show: bool) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let changed = tray_icon(app).and_then(|icon| {
        tray.set_icon(Some(if show {
            taskbar::with_dot(&icon)
        } else {
            icon
        }))
    });
    if let Err(error) = changed {
        crate::trace::link_trace!("tray dot show={show} failed: {error}");
    }
}

/// Whether the person wants the unread dot.
pub fn taskbar_dot(app: &AppHandle) -> bool {
    app.state::<Desktop>()
        .preferences
        .lock()
        .expect("window settings")
        .taskbar_dot
}

#[tauri::command]
pub fn tray_settings(app: AppHandle, state: State<'_, Desktop>) -> TraySettings {
    let preferences = state.preferences.lock().expect("window settings");
    TraySettings {
        close_to_tray: preferences.close_to_tray,
        tray_available: app.tray_by_id(TRAY_ID).is_some(),
        preload_chats: preferences.startup_chats(),
        taskbar_dot: preferences.taskbar_dot,
    }
}

#[tauri::command]
pub fn set_taskbar_dot(
    app: AppHandle,
    state: State<'_, Desktop>,
    enabled: bool,
) -> Result<(), String> {
    let mut preferences = state.preferences.lock().expect("window settings");
    let mut updated = preferences.clone();
    updated.taskbar_dot = enabled;
    let path = settings::path(&app, SETTINGS_FILE)?;
    settings::write(&path, &updated).map_err(|_| "Could not save the unread dot setting.")?;
    *preferences = updated;
    drop(preferences);
    taskbar::refresh(&app);
    Ok(())
}

#[tauri::command]
pub fn set_close_to_tray(
    app: AppHandle,
    state: State<'_, Desktop>,
    enabled: bool,
) -> Result<(), String> {
    if enabled && app.tray_by_id(TRAY_ID).is_none() {
        return Err("The system tray icon is unavailable.".into());
    }
    let mut preferences = state.preferences.lock().expect("window settings");
    let mut updated = preferences.clone();
    updated.close_to_tray = enabled;
    let path = settings::path(&app, SETTINGS_FILE)?;
    settings::write(&path, &updated).map_err(|_| "Could not save the window setting.")?;
    *preferences = updated;
    Ok(())
}

#[tauri::command]
pub fn set_preload_chat(
    app: AppHandle,
    state: State<'_, Desktop>,
    service_id: Service,
    enabled: bool,
) -> Result<(), String> {
    if !service_id.supports_preferences() {
        return Err("Choose a service that supports preloading.".into());
    }
    let mut preferences = state.preferences.lock().expect("window settings");
    let mut updated = preferences.clone();
    if enabled {
        updated.preload_chats.insert(service_id);
    } else {
        updated.preload_chats.remove(&service_id);
    }
    let path = settings::path(&app, SETTINGS_FILE)?;
    settings::write(&path, &updated).map_err(|_| "Could not save the startup chat setting.")?;
    *preferences = updated;
    Ok(())
}

pub fn preload_startup_chats(app: &AppHandle) {
    let chats = app
        .state::<Desktop>()
        .preferences
        .lock()
        .expect("window settings")
        .startup_chats();
    if !chats.is_empty() {
        webviews::preload(app, chats);
    }
}

pub fn restore(app: &AppHandle) -> bool {
    if app.state::<Desktop>().quitting.load(Ordering::Acquire) {
        return false;
    }
    let Some(window) = app.get_window("shell") else {
        return false;
    };
    if window.show().is_err() {
        return false;
    }
    if window.is_minimized().unwrap_or(false) {
        let _ = window.unminimize();
    }
    taskbar::reapply(app);
    let _ = window.set_focus();
    true
}

pub fn window_event(window: &Window, event: &WindowEvent) {
    if window.label() != "shell" {
        return;
    }
    let app = window.app_handle();
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            crate::chrome::dismiss_tooltip(window);
            let state = app.state::<Desktop>();
            let close_to_tray = state
                .preferences
                .lock()
                .expect("window settings")
                .close_to_tray;
            if close_to_tray
                && !state.quitting.load(Ordering::Acquire)
                && app.tray_by_id(TRAY_ID).is_some()
            {
                api.prevent_close();
                if window.hide().is_err() {
                    restore(app);
                }
            } else {
                begin_shutdown(app);
            }
        }
        WindowEvent::Destroyed => {
            begin_shutdown(app);
        }
        WindowEvent::Focused(focused) => {
            if !focused {
                crate::chrome::dismiss_tooltip(window);
            }
            crate::focus::sync_all(app);
        }
        WindowEvent::Moved(_)
        | WindowEvent::Resized(_)
        | WindowEvent::ScaleFactorChanged { .. } => crate::chrome::dismiss_tooltip(window),
        _ => {}
    }
}

fn begin_shutdown(app: &AppHandle) -> bool {
    if app.state::<Desktop>().quitting.swap(true, Ordering::AcqRel) {
        return false;
    }
    notifications::detach_all();
    true
}

fn quit(app: &AppHandle) {
    if !begin_shutdown(app) {
        return;
    }
    // Let the window dispose of its child webviews before the app exits.
    if !app
        .get_window("shell")
        .is_some_and(|window| window.close().is_ok())
    {
        app.exit(0);
    }
}

pub fn exit(app: &AppHandle) {
    begin_shutdown(app);
    app.remove_tray_by_id(TRAY_ID);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_to_tray_defaults_off_and_persists_both_choices() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(SETTINGS_FILE);
        assert!(!settings::read::<WindowSettings>(&path).close_to_tray);
        std::fs::write(&path, "{}").unwrap();
        assert!(!settings::read::<WindowSettings>(&path).close_to_tray);
        for close_to_tray in [true, false] {
            settings::write(
                &path,
                &WindowSettings {
                    close_to_tray,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(
                settings::read::<WindowSettings>(&path).close_to_tray,
                close_to_tray
            );
        }
    }

    #[test]
    fn legacy_window_settings_default_to_no_preloads() {
        let legacy: WindowSettings = serde_json::from_str(r#"{"closeToTray":true}"#).unwrap();
        assert!(legacy.close_to_tray);
        assert!(legacy.startup_chats().is_empty());
        assert!(legacy.taskbar_dot);
        let selected: WindowSettings =
            serde_json::from_str(r#"{"closeToTray":true,"preloadChats":["slack","classroom"]}"#)
                .unwrap();
        assert_eq!(selected.startup_chats(), [Service::Slack]);
        assert!(selected.close_to_tray);
    }

    #[test]
    fn the_unread_dot_is_on_until_turned_off() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(SETTINGS_FILE);
        assert!(settings::read::<WindowSettings>(&path).taskbar_dot);
        for taskbar_dot in [false, true] {
            let settings = WindowSettings {
                taskbar_dot,
                ..Default::default()
            };
            settings::write(&path, &settings).unwrap();
            assert_eq!(
                settings::read::<WindowSettings>(&path).taskbar_dot,
                taskbar_dot
            );
        }
    }

    #[test]
    fn a_new_service_can_preload_independently() {
        for (json, service) in [
            (r#"{"preloadChats":["messenger"]}"#, Service::Messenger),
            (r#"{"preloadChats":["gmail"]}"#, Service::Gmail),
        ] {
            let settings: WindowSettings = serde_json::from_str(json).unwrap();
            assert_eq!(settings.startup_chats(), [service]);
        }
    }
}
