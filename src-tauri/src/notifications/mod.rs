// Notification routing and generic previews adapted from Cloister's
// src-tauri/src/features/notify.rs and src-tauri/src/runtime/notifications.rs.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

#[cfg(windows)]
mod windows;

use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};

use tauri::{App, AppHandle, Emitter, EventTarget, Manager, State, Webview};
use url::Url;

use crate::{desktop, services::Service, settings};

const SETTINGS_FILE: &str = "desktop-alerts.json";
type Preferences = HashMap<Service, bool>;

pub struct Alerts(Mutex<Preferences>);

pub fn setup(app: &App) {
    let preferences = settings::path(app.handle(), SETTINGS_FILE)
        .ok()
        .map(|path| settings::read(&path))
        .unwrap_or_default();
    app.manage(Alerts(Mutex::new(preferences)));
    #[cfg(windows)]
    windows::register_identity(app.handle());
}

#[tauri::command]
pub fn desktop_alerts(state: State<'_, Alerts>) -> Preferences {
    state.0.lock().expect("desktop alert settings").clone()
}

#[tauri::command]
pub fn set_desktop_alert(
    app: AppHandle,
    state: State<'_, Alerts>,
    service_id: Service,
    enabled: bool,
) -> Result<(), String> {
    if !service_id.supports_preferences() {
        return Err("Choose a service that supports desktop alerts.".into());
    }
    let path = settings::path(&app, SETTINGS_FILE)?;
    let mut preferences = state.0.lock().expect("desktop alert settings");
    let mut updated = preferences.clone();
    updated.insert(service_id, enabled);
    settings::write(&path, &updated).map_err(|_| "Could not save the desktop alert setting.")?;
    *preferences = updated;
    Ok(())
}

fn trusted_origin(service: Service, origin: &str) -> bool {
    let spec = service.spec();
    let Ok(origin) = Url::parse(origin) else {
        return false;
    };
    let expected = Url::parse(spec.url).expect("trusted service URL");
    let trusted_host = if service.is_work_chat() {
        origin.port().is_none()
            && origin
                .host_str()
                .is_some_and(|host| service.is_chat_host(host))
    } else {
        origin.origin() == expected.origin()
    };
    origin.scheme() == "https"
        && trusted_host
        && origin.username().is_empty()
        && origin.password().is_none()
        && origin.path() == "/"
        && origin.query().is_none()
        && origin.fragment().is_none()
}

fn route(
    service: Service,
    origin: &str,
    enabled: bool,
    app_foreground: bool,
    view_focused: bool,
    page: Option<&Url>,
) -> Option<(&'static str, &'static str)> {
    if !service.supports_preferences()
        || !enabled
        || !trusted_origin(service, origin)
        || (app_foreground && view_focused)
        || (service.has_contextual_signals()
            && !page.is_some_and(|url| service.is_service_page(url)))
    {
        return None;
    }
    let body = if service == Service::Gmail {
        "New email"
    } else {
        "New message"
    };
    Some((service.spec().name, body))
}

fn click_callback(service: Service, select: impl Fn(Service)) -> impl Fn() {
    let clicked = AtomicBool::new(false);
    move || {
        if !clicked.swap(true, Ordering::AcqRel) {
            select(service);
        }
    }
}

fn open_service(app: &AppHandle, service: Service) {
    if desktop::restore(app) {
        let _ = app.emit_to(EventTarget::webview("shell"), "desktop-alert-open", service);
    }
}

pub fn attach(webview: &Webview, service: Service) {
    #[cfg(windows)]
    windows::attach(webview, service);
    #[cfg(not(windows))]
    let _ = (webview, service);
}

pub fn detach_all() {
    #[cfg(windows)]
    windows::detach_all();
}

#[cfg(test)]
mod tests {
    use super::*;
    use Service::{Discord, Telegram, WhatsApp};

    #[test]
    fn work_chat_alerts_default_off_and_only_trust_chat_origins() {
        let legacy: Preferences = serde_json::from_str(r#"{"telegram":true}"#).unwrap();
        assert!(legacy[&Telegram]);
        for (service, origin) in [
            (Service::Slack, "https://app.slack.com"),
            (Service::Teams, "https://teams.microsoft.com"),
            (Service::Teams, "https://teams.cloud.microsoft"),
        ] {
            assert_eq!(
                route(
                    service,
                    origin,
                    legacy.get(&service).copied().unwrap_or(false),
                    false,
                    false,
                    None,
                ),
                None
            );
            assert_eq!(
                route(service, origin, true, false, false, None),
                Some((service.spec().name, "New message"))
            );
        }
        assert!(!trusted_origin(Service::Slack, "https://slack.com"));
        assert!(!trusted_origin(
            Service::Teams,
            "https://login.microsoftonline.com"
        ));
        assert!(!trusted_origin(
            Service::Teams,
            "https://teams.cloud.microsoft.example.test"
        ));
    }

    #[test]
    fn first_banner_keeps_its_service_after_a_second_banner_arrives() {
        let selections = Mutex::new(Vec::new());
        assert!(route(
            WhatsApp,
            "https://web.whatsapp.com/",
            true,
            true,
            false,
            None
        )
        .is_some());
        let first = click_callback(WhatsApp, |service| selections.lock().unwrap().push(service));
        assert!(route(Discord, "https://discord.com/", true, true, false, None).is_some());
        let _second = click_callback(Discord, |service| selections.lock().unwrap().push(service));
        first();
        first();
        assert_eq!(*selections.lock().unwrap(), [WhatsApp]);
    }

    #[test]
    fn focused_chat_is_suppressed_and_minimized_or_background_app_can_show() {
        let origin = "https://web.whatsapp.com/";
        assert_eq!(route(WhatsApp, origin, true, true, true, None), None);
        assert_eq!(
            route(WhatsApp, origin, true, false, true, None),
            Some(("WhatsApp", "New message"))
        );
        assert_eq!(
            route(WhatsApp, origin, true, true, false, None),
            Some(("WhatsApp", "New message"))
        );
        assert_eq!(route(WhatsApp, origin, false, false, false, None), None);
    }

    #[test]
    fn new_services_require_opt_in_and_their_service_page_for_generic_alerts() {
        let legacy: Preferences =
            serde_json::from_str(r#"{"telegram":true,"slack":true,"teams":false}"#).unwrap();
        assert!(legacy[&Telegram] && legacy[&Service::Slack]);
        assert!(!legacy[&Service::Teams]);
        for (service, origin, page, other, body) in [
            (
                Service::Gmail,
                "https://mail.google.com",
                "https://mail.google.com/mail/u/2/#sent",
                "https://accounts.google.com/AccountChooser",
                "New email",
            ),
            (
                Service::Messenger,
                "https://www.facebook.com",
                "https://www.facebook.com/messages/t/test/",
                "https://www.facebook.com/notifications/",
                "New message",
            ),
        ] {
            let page = Url::parse(page).unwrap();
            let other = Url::parse(other).unwrap();
            assert!(!legacy.contains_key(&service));
            assert_eq!(
                route(service, origin, false, false, false, Some(&page)),
                None
            );
            assert_eq!(
                route(service, origin, true, false, false, Some(&page)),
                Some((service.spec().name, body))
            );
            assert_eq!(route(service, origin, true, true, true, Some(&page)), None);
            assert_eq!(
                route(service, origin, true, false, false, Some(&other)),
                None
            );
            assert_eq!(
                route(
                    service,
                    "https://accounts.google.com",
                    true,
                    false,
                    false,
                    Some(&page)
                ),
                None
            );
            assert_eq!(route(service, origin, true, false, false, None), None);
        }
    }
    #[test]
    fn sender_must_match_the_services_exact_https_origin() {
        assert!(trusted_origin(Telegram, "https://web.telegram.org"));
        assert!(trusted_origin(Discord, "https://discord.com"));
        for origin in [
            "http://web.whatsapp.com/",
            "https://whatsapp.com/",
            "https://web.whatsapp.com.evil.example/",
            "https://web.whatsapp.com:123/",
            "https://user@web.whatsapp.com/",
            "https://web.whatsapp.com/path",
            "https://discord.com/",
        ] {
            assert!(!trusted_origin(WhatsApp, origin));
        }
    }

    #[test]
    fn preferences_start_empty_and_support_replacements_on_disk() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("settings").join(SETTINGS_FILE);
        assert!(settings::read::<Preferences>(&file).is_empty());
        settings::write(&file, &HashMap::from([(WhatsApp, true)])).unwrap();
        settings::write(&file, &HashMap::from([(WhatsApp, false), (Discord, true)])).unwrap();
        assert_eq!(
            settings::read::<Preferences>(&file),
            HashMap::from([(WhatsApp, false), (Discord, true)])
        );
    }
}
