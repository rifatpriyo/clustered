// Unread counts parsed from parenthesized page titles, and title reporting.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

use std::{
    collections::{HashMap, HashSet},
    sync::Mutex,
};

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
    // Unread without a number (a title marker such as "• Discord"). The rail
    // draws any badge without a digit as a dot.
    const DOT: Count = Count {
        value: 0,
        plus: false,
    };

    fn badge(self) -> String {
        if self.value == 0 {
            "•".into()
        } else if self.value > 99 {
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
    let title = title.trim();
    if service == Service::Gmail {
        // "Inbox (12) - account - Gmail". Workspace accounts end with the
        // organisation's own mail name instead of "Gmail".
        let (number, rest) = title.strip_prefix("Inbox (")?.split_once(") - ")?;
        let (account, product) = rest.split_once(" - ")?;
        if account.trim().is_empty() || product.trim().is_empty() {
            return None;
        }
        return parse_count(number);
    }
    if let Some(rest) = title.strip_prefix('(') {
        let (number, name) = rest.split_once(") ")?;
        return if service_name(service, name) {
            parse_count(number)
        } else {
            None
        };
    }
    // Unread markers without a count: "• Discord | #general", "* general | Slack"
    // and "! general | Slack" for mentions.
    let marked = match service {
        Service::Discord => title.strip_prefix("• "),
        Service::Slack => title
            .strip_prefix("* ")
            .or_else(|| title.strip_prefix("! ")),
        _ => None,
    }?;
    service_name(service, marked).then_some(Count::DOT)
}

// Whether a title (with any count removed) is the service's own page title.
fn service_name(service: Service, name: &str) -> bool {
    match service {
        Service::Telegram => matches!(name, "Telegram" | "Telegram Web" | "Telegram Air"),
        Service::Discord => name == "Discord" || name.starts_with("Discord | "),
        Service::WhatsApp => name == "WhatsApp",
        Service::Messenger => name == "Messenger",
        Service::Slack => name == "Slack" || name.ends_with(" | Slack"),
        Service::Teams => {
            matches!(name, "Microsoft Teams" | "Teams")
                || (name.starts_with("Chat | ") || name.starts_with("Chat and channels | "))
                    && name.ends_with(" | Microsoft Teams")
        }
        Service::Classroom | Service::Gmail => false,
    }
}

fn parse_count(number: &str) -> Option<Count> {
    let grouped = number.strip_suffix('+').unwrap_or(number);
    // Thousands may be grouped, as in Gmail's "1,466": each separator must be
    // followed by exactly three digits.
    let mut groups = grouped.split([',', '.', '\u{a0}', '\u{202f}']);
    let first = groups.next()?;
    let rest: Vec<&str> = groups.collect();
    let valid = |group: &str| !group.is_empty() && group.bytes().all(|d| d.is_ascii_digit());
    if !valid(first)
        || (!rest.is_empty() && first.len() > 3)
        || !rest.iter().all(|g| valid(g) && g.len() == 3)
    {
        return None;
    }
    let digits: String = std::iter::once(first).chain(rest).collect();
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
struct Counts {
    /// What each page's title says.
    titles: HashMap<Service, Option<Count>>,
    /// Services that raised a notification nobody has looked at yet. This
    /// covers pages whose title says nothing.
    alerted: HashSet<Service>,
}

impl Counts {
    /// A title's count wins. A notification alone shows a dot.
    fn badge(&self, service: Service) -> Option<String> {
        self.titles
            .get(&service)
            .copied()
            .flatten()
            .or_else(|| self.alerted.contains(&service).then_some(Count::DOT))
            .map(Count::badge)
    }

    /// Makes a change and returns the new badge if that changed it.
    fn change(
        &mut self,
        service_id: Service,
        change: impl FnOnce(&mut Self, Service),
    ) -> Option<Update> {
        let before = self.badge(service_id);
        change(self, service_id);
        let count = self.badge(service_id);
        (before != count).then_some(Update { service_id, count })
    }

    fn set(&mut self, service_id: Service, count: Option<Count>) -> Option<Update> {
        self.change(service_id, |counts, service| {
            counts.titles.insert(service, count);
        })
    }

    fn alert(&mut self, service_id: Service) -> Option<Update> {
        self.change(service_id, |counts, service| {
            counts.alerted.insert(service);
        })
    }

    /// Someone looked at the service. Its title still decides its count.
    fn seen(&mut self, service_id: Service) -> Option<Update> {
        self.change(service_id, |counts, service| {
            counts.alerted.remove(&service);
        })
    }

    fn clear(&mut self, service_id: Service) -> Option<Update> {
        self.change(service_id, |counts, service| {
            counts.titles.insert(service, None);
            counts.alerted.remove(&service);
        })
    }

    /// How many services have something unread.
    fn unread(&self) -> usize {
        Service::ALL
            .into_iter()
            .filter(|&service| self.badge(service).is_some())
            .count()
    }

    fn snapshot(&self) -> Vec<Update> {
        Service::ALL
            .into_iter()
            .filter(|service| self.titles.contains_key(service) || self.alerted.contains(service))
            .map(|service_id| Update {
                service_id,
                count: self.badge(service_id),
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
        crate::trace::link_trace!("unread {service_id:?} title {}", masked(&title));
        let count = match service_id {
            Service::Teams | Service::Messenger | Service::Gmail => webview
                .url()
                .ok()
                .and_then(|url| parse_page_title(service_id, &url, &title)),
            _ => parse_title(service_id, &title),
        };
        update(webview.app_handle(), move |counts| counts.set(service_id, count));
    }
}

// Title shape for traces: service words, digits and punctuation stay, while
// conversation, contact and account names become runs of x.
fn masked(title: &str) -> String {
    const KEEP: [&str; 16] = [
        "Discord",
        "Slack",
        "Telegram",
        "Web",
        "WhatsApp",
        "Messenger",
        "Microsoft",
        "Teams",
        "Chat",
        "Inbox",
        "Gmail",
        "Google",
        "Classroom",
        "Facebook",
        "Activity",
        "Friends",
    ];
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if KEEP.contains(&word.as_str()) {
            out.push_str(word);
        } else {
            out.extend(word.chars().map(|_| 'x'));
        }
        word.clear();
    };
    for c in title.chars().take(160) {
        if c.is_alphabetic() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(if c.is_alphanumeric() && !c.is_ascii_digit() {
                'x'
            } else {
                c
            });
        }
    }
    flush(&mut word, &mut out);
    out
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
    update(webview.app_handle(), move |counts| counts.clear(service));
}

/// The service raised a notification while nobody was looking at it.
pub fn mark_alerted(app: &AppHandle, service: Service) {
    update(app, move |counts| counts.alert(service));
}

/// The service is on screen in the active window.
pub fn seen(app: &AppHandle, service: Service) {
    update(app, move |counts| counts.seen(service));
}

#[cfg(windows)]
pub fn clear_on_source_change(webview: &Webview, service: Service) {
    use webview2_com::SourceChangedEventHandler;

    let app = webview.app_handle().clone();
    let _ = webview.with_webview(move |platform| unsafe {
        if let Ok(core) = platform.controller().CoreWebView2() {
            // Hash navigation and account switching can occur without a new document.
            let callback = SourceChangedEventHandler::create(Box::new(move |_, _| {
                update(&app, move |counts| counts.clear(service));
                Ok(())
            }));
            let _ = core.add_SourceChanged(&callback, &mut 0);
        }
    });
}

/// Every change to the unread state goes through here, on the main thread, so
/// the rail, the taskbar and the tray agree.
fn update(app: &AppHandle, change: impl FnOnce(&mut Counts) -> Option<Update> + Send + 'static) {
    let session = app.clone();
    let _ = app.run_on_main_thread(move || {
        let app = session;
        let (update, unread) = {
            let state = app.state::<UnreadCounts>();
            let mut counts = state.0.lock().expect("unread counts");
            (change(&mut counts), counts.unread())
        };
        if let Some(update) = update {
            let _ = publish(&app, update);
            crate::taskbar::set_unread(&app, unread);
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
    fn teams_clears_genuine_title_counts_and_slack_ignores_counts_in_names() {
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

    #[test]
    fn discord_counts_with_the_current_page_after_its_name() {
        for (title, badge) in [
            ("(261) Discord | Friends", "99+"),
            ("(3) Discord | #general | Study Group", "3"),
            ("(3) Discord", "3"),
            ("• Discord | #general | Study Group", "•"),
        ] {
            assert_eq!(
                parse_title(Discord, title).unwrap().badge(),
                badge,
                "{title}"
            );
        }
        for title in [
            "Discord | Friends",
            "(3) Discordant | Friends",
            "(3) Study Group | Discord",
            "• Study Group",
        ] {
            assert!(parse_title(Discord, title).is_none(), "{title}");
        }
    }

    #[test]
    fn a_title_count_wins_over_an_alert_and_seeing_a_service_keeps_its_count() {
        let mut counts = Counts::default();
        assert_eq!(counts.unread(), 0);
        let badge = |update: Option<Update>| update.unwrap().count;

        // A notification alone is a dot, and a second one changes nothing.
        assert_eq!(badge(counts.alert(Discord)).as_deref(), Some("•"));
        assert!(counts.alert(Discord).is_none());
        assert_eq!(counts.unread(), 1);
        assert_eq!(counts.snapshot()[0].count.as_deref(), Some("•"));

        // The title's count replaces the dot, and the dot comes back without it.
        assert_eq!(
            badge(report(&mut counts, Discord, "(3) Discord")).as_deref(),
            Some("3")
        );
        assert_eq!(counts.unread(), 1);
        assert_eq!(
            badge(report(&mut counts, Discord, "Discord")).as_deref(),
            Some("•")
        );
        assert_eq!(badge(counts.seen(Discord)), None);
        assert_eq!(counts.unread(), 0);

        // Looking at a service does not clear what its title still says.
        report(&mut counts, WhatsApp, "(2) WhatsApp");
        assert!(counts.alert(WhatsApp).is_none());
        assert!(counts.seen(WhatsApp).is_none());
        assert_eq!(counts.badge(WhatsApp).as_deref(), Some("2"));

        // An account switch clears both.
        counts.alert(WhatsApp);
        assert_eq!(badge(counts.clear(WhatsApp)), None);
        assert_eq!(counts.unread(), 0);
    }

    #[test]
    fn gmail_accepts_workspace_titles_and_grouped_thousands() {
        use Service::Gmail;
        let inbox = Url::parse("https://mail.google.com/mail/u/0/#inbox").unwrap();
        for (title, badge) in [
            (
                "Inbox (1,466) - student@example.edu - Example University Mail",
                "99+",
            ),
            ("Inbox (42) - person@example.com - Gmail", "42"),
        ] {
            assert_eq!(
                parse_page_title(Gmail, &inbox, title).unwrap().badge(),
                badge
            );
        }
        for number in ["1,46", "1,4666", ",466", "1466,", "1,,466", "1234,567"] {
            assert!(parse_count(number).is_none(), "{number}");
        }
        assert_eq!(parse_count("12,345").unwrap().value, 12_345);
    }

    #[test]
    fn slack_shows_a_dot_for_unread_and_mention_markers() {
        use Service::Slack;
        for title in [
            "* general | Workspace | Slack",
            "! someone | Workspace | Slack",
            "(2) Slack",
        ] {
            assert!(parse_title(Slack, title).is_some(), "{title}");
        }
        assert_eq!(
            parse_title(Slack, "* general | Slack").unwrap().badge(),
            "•"
        );
        for title in [
            "general | Workspace | Slack",
            "Slack",
            "* general | Workspace",
            "*general | Slack",
        ] {
            assert!(parse_title(Slack, title).is_none(), "{title}");
        }
    }
}
