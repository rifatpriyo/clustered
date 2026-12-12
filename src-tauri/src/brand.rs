// The app's name, read from `productName` in tauri.conf.json so every place
// Windows shows it (caption, tray, message boxes, notifications) agrees.

use tauri::{Manager, Runtime};

/// Used only if the config has no product name.
pub const FALLBACK: &str = "oriole";

pub fn name<R: Runtime>(app: &impl Manager<R>) -> &str {
    app.config().product_name.as_deref().unwrap_or(FALLBACK)
}

/// A caption such as "oriole" or "oriole · Settings".
pub fn caption(name: &str, pane: Option<&str>) -> String {
    pane.map_or_else(|| name.to_owned(), |pane| format!("{name} · {pane}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caption_names_the_app_then_the_pane() {
        assert_eq!(caption("oriole", None), "oriole");
        assert_eq!(caption("oriole", Some("Settings")), "oriole · Settings");
        assert_eq!(caption("oriole", Some("Telegram")), "oriole · Telegram");
    }
}
