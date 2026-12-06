fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "activate_service",
            "set_content_bounds",
            "sync_unread",
            "desktop_alerts",
            "set_desktop_alert",
            "tray_settings",
            "set_close_to_tray",
            "set_preload_chat",
            "startup_registration",
            "set_startup_registration",
        ]),
    ))
    .expect("failed to build Tauri application metadata");
}
