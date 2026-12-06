// Profile naming reused from Cloister's src-tauri/src/services/profile.rs.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

/// Name of a service's persistent browser data folder.
pub fn folder_name(service_id: &str) -> String {
    if cfg!(target_os = "windows") {
        let safe: String = service_id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .take(60)
            .collect();
        format!("svc-{safe}")
    } else {
        service_id.to_string()
    }
}
