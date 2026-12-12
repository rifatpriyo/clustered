#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activation;
mod appearance;
mod brand;
mod chrome;
mod desktop;
mod downloads;
mod focus;
mod links;
mod migrate;
mod notifications;
mod profile;
mod services;
mod settings;
mod startup;
mod taskbar;
mod trace;
mod unread;
mod updates;
mod webviews;

fn main() {
    let minimized = startup::minimized_launch(std::env::args_os());
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            startup::second_launch(app, args);
        }))
        // The plugin's default click script runs in every webview, service views
        // included. It cancels each target="_blank" link and asks for an IPC
        // call those views cannot make, so attachment links did nothing.
        // Link routing lives in links.rs and webviews.rs instead.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .args([startup::MINIMIZED_FLAG])
                .build(),
        )
        .manage(desktop::Desktop::default())
        .manage(startup::LaunchState::new(minimized))
        .manage(webviews::ServiceViews::default())
        .manage(unread::UnreadCounts::default())
        .manage(taskbar::Taskbar::default())
        .manage(downloads::Downloads::default())
        .manage(appearance::Appearance::default())
        .manage(updates::Updates::default())
        .setup(move |app| {
            // Data from before the rename moves before anything creates Oriole's folders, so
            // the shell window is built here rather than from the config.
            if !migrate::run(app) {
                std::process::exit(0);
            }
            updates::setup(app.handle())?;
            let shell = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == "shell")
                .cloned()
                .ok_or("The shell window is missing from tauri.conf.json.")?;
            tauri::WebviewWindowBuilder::from_config(app.handle(), &shell)?.build()?;
            // Colour the caption before the window is first shown.
            let theme = appearance::load(app.handle());
            appearance::apply(app.handle(), theme);
            notifications::setup(app);
            downloads::setup(app.handle());
            focus::watch(app.handle());
            taskbar::watch(app.handle());
            let tray_available = desktop::setup(app);
            startup::ready(app.handle(), tray_available);
            if minimized && tray_available {
                desktop::preload_startup_chats(app.handle());
            }
            Ok(())
        })
        .on_window_event(desktop::window_event)
        .invoke_handler(tauri::generate_handler![
            webviews::shell_state,
            webviews::is_service_loaded,
            webviews::activate_service,
            webviews::set_settings_open,
            webviews::set_downloads_open,
            webviews::set_content_bounds,
            chrome::set_rail_tooltip,
            unread::sync_unread,
            notifications::desktop_alerts,
            notifications::set_desktop_alert,
            notifications::alert_previews,
            notifications::set_alert_previews,
            desktop::tray_settings,
            desktop::set_close_to_tray,
            desktop::set_preload_chat,
            desktop::set_taskbar_dot,
            startup::startup_registration,
            startup::set_startup_registration,
            startup::open_startup_settings,
            focus::is_window_active,
            downloads::list_downloads,
            downloads::open_download,
            downloads::reveal_download,
            downloads::remove_download,
            downloads::clear_finished_downloads,
            appearance::appearance_settings,
            appearance::set_theme,
            appearance::set_rail_position,
            updates::check_for_update,
            updates::install_update
        ])
        .build(tauri::generate_context!())
        .expect("failed to build oriole")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                desktop::exit(app);
            }
        });
}
