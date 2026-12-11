// Opt-in tracing for popup, navigation and download decisions.
//
// Debug builds always trace to their console. Release builds trace only when
// ORIOLE_DEBUG_LINKS=1 is set, and stay quiet otherwise. The old name,
// MESSAGING_DEBUG_LINKS=1, is still accepted for v0.4.0 so instructions
// written before the rename keep working.

use std::sync::OnceLock;

use url::Url;

pub fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        cfg!(debug_assertions)
            || ["ORIOLE_DEBUG_LINKS", "MESSAGING_DEBUG_LINKS"]
                .into_iter()
                .any(|name| std::env::var_os(name).is_some_and(|value| value == "1"))
    })
}

/// A URL as it may appear in a trace line: data: payloads are dropped and
/// long URLs are capped, like the download history stores them.
pub fn shown(raw: &str) -> String {
    match Url::parse(raw) {
        Ok(url) => crate::downloads::stored_url(&url),
        Err(_)
            if raw
                .get(..5)
                .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:")) =>
        {
            "data:…".into()
        }
        Err(_) => raw.chars().take(256).collect(),
    }
}

pub fn shown_opt(url: Option<&Url>) -> String {
    url.map_or_else(|| "-".into(), |url| shown(url.as_str()))
}

macro_rules! link_trace {
    ($($arg:tt)*) => {
        if $crate::trace::enabled() {
            eprintln!("[links] {}", format_args!($($arg)*));
        }
    };
}
pub(crate) use link_trace;
