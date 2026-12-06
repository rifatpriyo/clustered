// Parenthesized count parsing and title reporting adapted from Cloister's
// src-tauri/src/services/unread.rs and src-tauri/src/runtime/webviews.rs.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

use std::{collections::HashMap, sync::Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, EventTarget, Manager, Webview};
use url::Url;

use crate::services::Service;

const EVENT: &str = "unread-count";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Count {
    value: u32,
    plus: bool,
}

impl Count {
    fn badge(self) -> String {
        if self.value > 99 {
            "99+".into()
        } else if self.plus {
            format!("{}+", self.value)
        } else {
            self.value.to_string()
        }
    }
}

// Recognize a leading count followed by the service's own title. Numbers in
// conversation names (such as "Study Group (2026)") are ordinary title text.
fn parse_title(service: Service, title: &str) -> Option<Count> {
    if service == Service::Gmail {
        let (number, account) = title.trim().strip_prefix("Inbox (")?.split_once(") - ")?;
        let account = account.strip_suffix(" - Gmail")?;
        if account.trim().is_empty() {
            return None;
        }
        return parse_count(number);
    }
    let (number, name) = title.trim().strip_prefix('(')?.split_once(") ")?;
    let recognized = match service {
        Service::Telegram => matches!(name, "Telegram" | "Telegram Web" | "Telegram Air"),
        Service::Discord => name == "Discord",
        Service::WhatsApp => name == "WhatsApp",
        Service::Messenger => name == "Messenger",
        Service::Teams => {
            matches!(name, "Microsoft Teams" | "Teams")
                || (name.starts_with("Chat | ") || name.starts_with("Chat and channels | "))
                    && name.ends_with(" | Microsoft Teams")
        }
        Service::Classroom | Service::Slack | Service::Gmail => false,
    };
    if !recognized {
        return None;
    }

    parse_count(number)
}

fn parse_count(number: &str) -> Option<Count> {
    let digits = number.strip_suffix('+').unwrap_or(number);
    if digits.is_empty() || !digits.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let value = digits.parse::<u32>().unwrap_or(u32::MAX);
    (value > 0).then_some(Count {
        value,
        plus: number.ends_with('+'),
    })
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Update {
    service_id: Service,
    count: Option<String>,
}

#[derive(Default)]
struct Counts(HashMap<Service, Option<Count>>);

impl Counts {
    fn set(&mut self, service_id: Service, count: Option<Count>) -> Option<Update> {
        if self.0.get(&service_id).copied().flatten() == count {
            return None;
        }
        self.0.insert(service_id, count);
        Some(Update {
            service_id,
            count: count.map(Count::badge),
        })
    }

    fn snapshot(&self) -> Vec<Update> {
        self.0
            .iter()
            .map(|(&service_id, &count)| Update {
                service_id,
                count: count.map(Count::badge),
            })
            .collect()
    }
}

#[derive(Default)]
pub struct UnreadCounts(Mutex<Counts>);

fn publish(app: &AppHandle, update: Update) -> tauri::Result<()> {
    app.emit_to(EventTarget::webview("shell"), EVENT, update)
}

pub fn title_handler(service_id: Service) -> impl Fn(Webview, String) + Send + 'static {
    move |webview, title| {
        let count = match service_id {
            Service::Teams | Service::Messenger | Service::Gmail => webview
                .url()
                .ok()
                .and_then(|url| parse_page_title(service_id, &url, &title)),
            _ => parse_title(service_id, &title),
        };
        update_count(webview.app_handle(), service_id, count);
    }
}

fn parse_page_title(service: Service, url: &Url, title: &str) -> Option<Count> {
    let context = match service {
        Service::Teams => is_teams_chat_page(url),
        Service::Gmail => service.is_service_page(url) && url.fragment() == Some("inbox"),
        Service::Messenger => service.is_service_page(url),
        _ => true,
    };
    if context {
        parse_title(service, title)
    } else {
        None
    }
}

pub fn is_teams_chat_page(url: &Url) -> bool {
    url.scheme() == "https"
        && url
            .host_str()
            .is_some_and(|host| Service::Teams.is_chat_host(host))
        && !url.path().split('/').any(|part| {
            matches!(
                part,
                "signin" | "sign-in" | "login" | "auth" | "oauth2" | "unsupported-browser"
            )
        })
}

pub fn clear(webview: &Webview, service: Service) {
    update_count(webview.app_handle(), service, None);
}

#[cfg(windows)]
pub fn clear_on_source_change(webview: &Webview, service: Service) {
    use webview2_com::SourceChangedEventHandler;

    let app = webview.app_handle().clone();
    let _ = webview.with_webview(move |platform| unsafe {
        if let Ok(core) = platform.controller().CoreWebView2() {
            // Hash navigation and account switching can occur without a new document.
            let callback = SourceChangedEventHandler::create(Box::new(move |_, _| {
                update_count(&app, service, None);
                Ok(())
            }));
            let _ = core.add_SourceChanged(&callback, &mut 0);
        }
    });
}

fn update_count(app: &AppHandle, service: Service, count: Option<Count>) {
    let session = app.clone();
    let _ = app.run_on_main_thread(move || {
        let app = session;
        let update = app
            .state::<UnreadCounts>()
            .0
            .lock()
            .expect("unread counts")
            .set(service, count);
        if let Some(update) = update {
            let _ = publish(&app, update);
        }
    });
}

#[tauri::command]
pub fn sync_unread(shell: Webview) -> Result<(), String> {
    let app = shell.app_handle().clone();
    // Deliver bootstrap values on the same UI-thread event stream as changes.
    // Snapshot reads and sends cannot interleave with a newer title update.
    shell
        .run_on_main_thread(move || {
            let snapshot = app
                .state::<UnreadCounts>()
                .0
                .lock()
                .expect("unread counts")
                .snapshot();
            for update in snapshot {
                let _ = publish(&app, update);
            }
        })
        .map_err(|_| "Could not sync unread badges.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Service::{Discord, Telegram, WhatsApp};

    #[test]
    fn gmail_counts_only_a_provider_title_in_the_inbox() {
        use Service::Gmail;
        let inbox = Url::parse("https://mail.google.com/mail/u/12/#inbox").unwrap();
        let title = "Inbox (12) - account - Gmail";
        assert_eq!(
            parse_page_title(Gmail, &inbox, title).unwrap().badge(),
            "12"
        );
        for title in [
            "Invoice (12) - account - Gmail",
            "Inbox (12) - Gmail",
            "Inbox (12) -  - Gmail",
            "Inbox (0) - account - Gmail",
            "Inbox (12++) - account - Gmail",
        ] {
            assert!(parse_page_title(Gmail, &inbox, title).is_none(), "{title}");
        }
        for address in [
            "https://mail.google.com/mail/u/12/#inbox/messageid",
            "https://mail.google.com/mail/u/12/#sent",
            "https://mail.google.com/mail/u/12/",
            "https://mail.google.com/mail/u/12/logout#inbox",
            "https://accounts.google.com/AccountChooser#inbox",
            "https://mail.google.com.example.test/mail/u/12/#inbox",
        ] {
            assert!(parse_page_title(Gmail, &Url::parse(address).unwrap(), title).is_none());
        }

        let mut counts = Counts::default();
        counts.set(Gmail, parse_page_title(Gmail, &inbox, title));
        assert_eq!(counts.set(Gmail, None).unwrap().count, None);
        let other = Url::parse("https://mail.google.com/mail/u/2/#inbox").unwrap();
        let count = parse_page_title(Gmail, &other, "Inbox (3) - other - Gmail");
        assert_eq!(
            counts.set(Gmail, count).unwrap().count.as_deref(),
            Some("3")
        );
    }

    #[test]
    fn messenger_ignores_conversation_names_and_facebook_notifications() {
        use Service::Messenger;
        let messages = Url::parse("https://www.facebook.com/messages/").unwrap();
        assert_eq!(
            parse_page_title(Messenger, &messages, "(3) Messenger")
                .unwrap()
                .badge(),
            "3"
        );
        let thread = Url::parse("https://www.facebook.com/messages/e2ee/t/example/").unwrap();
        assert!(parse_page_title(Messenger, &thread, "(3) Messenger").is_some());
        assert!(parse_page_title(Messenger, &thread, "Project (3) - Messenger").is_none());
        assert!(parse_page_title(Messenger, &messages, "(3) Facebook").is_none());
        for address in [
            "https://www.facebook.com/",
            "https://www.facebook.com/notifications/",
            "https://www.facebook.com/login/",
            "https://www.facebook.com/checkpoint/",
            "https://www.facebook.com/messages-disabled/",
        ] {
            assert!(
                parse_page_title(Messenger, &Url::parse(address).unwrap(), "(3) Messenger")
                    .is_none()
            );
        }
    }

    fn report(counts: &mut Counts, service: Service, title: &str) -> Option<Update> {
        counts.set(service, parse_title(service, title))
    }

    #[test]
    fn teams_clears_genuine_title_counts_and_slack_has_no_badge() {
        let mut counts = Counts::default();
        assert_eq!(
            report(&mut counts, Service::Teams, "(3) Chat | Microsoft Teams")
                .unwrap()
                .count
                .as_deref(),
            Some("3")
        );
        assert_eq!(
            report(&mut counts, Service::Teams, "Chat | Microsoft Teams")
                .unwrap()
                .count,
            None
        );
        assert!(parse_title(Service::Teams, "Team planning (3) | Microsoft Teams").is_none());
        assert!(parse_title(Service::Slack, "(3) Slack").is_none());
        assert!(parse_title(Service::Slack, "Roadmap (3) | Slack").is_none());
        assert!(is_teams_chat_page(
            &Url::parse("https://teams.cloud.microsoft/v2/").unwrap()
        ));
        assert!(!is_teams_chat_page(
            &Url::parse("https://login.microsoftonline.com/common/oauth2").unwrap()
        ));
        assert!(!is_teams_chat_page(
            &Url::parse("https://teams.microsoft.com/v2/unsupported-browser").unwrap()
        ));
    }

    #[test]
    fn counts_replace_the_previous_value_and_do_not_increment_on_repeats() {
        let mut counts = Counts::default();
        assert_eq!(
            report(&mut counts, WhatsApp, "(3) WhatsApp")
                .unwrap()
                .count
                .as_deref(),
            Some("3")
        );
        assert!(report(&mut counts, WhatsApp, "(3) WhatsApp").is_none());
        assert_eq!(
            report(&mut counts, WhatsApp, "(1) WhatsApp")
                .unwrap()
                .count
                .as_deref(),
            Some("1")
        );
        assert_eq!(
            report(&mut counts, WhatsApp, "(5) WhatsApp")
                .unwrap()
                .count
                .as_deref(),
            Some("5")
        );
    }

    #[test]
    fn displays_99_exactly_and_preserves_or_applies_the_plus() {
        for (title, badge) in [
            ("(99) Discord", "99"),
            ("(99+) Discord", "99+"),
            ("(105) Discord", "99+"),
            ("(5+) Discord", "5+"),
        ] {
            assert_eq!(parse_title(Discord, title).unwrap().badge(), badge);
        }
    }

    #[test]
    fn clears_on_plain_zero_malformed_and_unrecognized_titles() {
        for title in [
            "Telegram",
            "(0) Telegram",
            "(0+) Telegram",
            "(5++) Telegram",
            "(5) Some Group",
            "Study Group (2026)",
        ] {
            let mut counts = Counts::default();
            assert!(report(&mut counts, Telegram, "(3) Telegram Air").is_some());
            assert_eq!(report(&mut counts, Telegram, title).unwrap().count, None);
            assert_eq!(counts.snapshot()[0].count, None);
        }
    }

    #[test]
    fn hidden_services_publish_independent_counts_while_another_chat_is_active() {
        let mut activation = crate::activation::Activation::default();
        activation.request(1);
        activation.finish(1, Telegram, |_| Ok(()));
        let mut counts = Counts::default();
        let wa = report(&mut counts, WhatsApp, "(3) WhatsApp").unwrap();
        let discord = report(&mut counts, Discord, "(5) Discord").unwrap();
        assert_eq!((wa.service_id, wa.count.as_deref()), (WhatsApp, Some("3")));
        assert_eq!(
            (discord.service_id, discord.count.as_deref()),
            (Discord, Some("5"))
        );
        let snapshot = counts.snapshot();
        assert!(snapshot.contains(&wa) && snapshot.contains(&discord));
        assert!(Counts::default().snapshot().is_empty());
        assert_eq!(activation.active, Some(Telegram));
        assert_eq!(
            serde_json::to_value(wa).unwrap(),
            serde_json::json!({"serviceId": "whatsapp", "count": "3"})
        );
    }
}
