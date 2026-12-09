fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "shell_state",
            "activate_service",
            "set_settings_open",
            "set_content_bounds",
            "set_rail_tooltip",
            "sync_unread",
            "desktop_alerts",
            "set_desktop_alert",
            "tray_settings",
            "set_close_to_tray",
            "set_preload_chat",
            "startup_registration",
            "set_startup_registration",
            "set_downloads_open",
            "list_downloads",
            "open_download",
            "reveal_download",
            "remove_download",
            "clear_finished_downloads",
            "appearance_settings",
            "set_theme",
        ]),
    ))
    .expect("failed to build Tauri application metadata");
}
