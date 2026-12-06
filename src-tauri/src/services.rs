// The service entries use Cloister's src-tauri/src/services/catalog.rs.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Service {
    Telegram,
    Discord,
    WhatsApp,
    Classroom,
    Slack,
    Teams,
    Messenger,
    Gmail,
}

pub struct ServiceSpec {
    id: &'static str,
    pub name: &'static str,
    pub label: &'static str,
    pub url: &'static str,
}

impl Service {
    pub const ALL: [Self; 8] = [
        Self::Telegram,
        Self::Discord,
        Self::WhatsApp,
        Self::Classroom,
        Self::Slack,
        Self::Teams,
        Self::Messenger,
        Self::Gmail,
    ];

    pub fn spec(self) -> ServiceSpec {
        match self {
            Self::Telegram => ServiceSpec {
                id: "telegram",
                name: "Telegram",
                label: "svc-telegram",
                url: "https://web.telegram.org/a/",
            },
            Self::Discord => ServiceSpec {
                id: "discord",
                name: "Discord",
                label: "svc-discord",
                url: "https://discord.com/app",
            },
            Self::WhatsApp => ServiceSpec {
                id: "whatsapp",
                name: "WhatsApp",
                label: "svc-whatsapp",
                url: "https://web.whatsapp.com/",
            },
            Self::Classroom => ServiceSpec {
                id: "classroom",
                name: "Classroom",
                label: "svc-classroom",
                url: "https://classroom.google.com/",
            },
            Self::Slack => ServiceSpec {
                id: "slack",
                name: "Slack",
                label: "svc-slack",
                url: "https://app.slack.com/client",
            },
            Self::Teams => ServiceSpec {
                id: "teams",
                name: "Microsoft Teams",
                label: "svc-teams",
                url: "https://teams.microsoft.com/",
            },
            Self::Messenger => ServiceSpec {
                id: "messenger",
                name: "Messenger",
                label: "svc-messenger",
                url: "https://www.facebook.com/messages/",
            },
            Self::Gmail => ServiceSpec {
                id: "gmail",
                name: "Gmail",
                label: "svc-gmail",
                url: "https://mail.google.com/",
            },
        }
    }

    pub fn supports_preferences(self) -> bool {
        self != Self::Classroom
    }

    pub fn uses_profile_popups(self) -> bool {
        self.is_work_chat() || self.has_contextual_signals()
    }

    pub fn has_contextual_signals(self) -> bool {
        matches!(self, Self::Messenger | Self::Gmail)
    }

    pub fn is_service_page(self, url: &Url) -> bool {
        if url.scheme() != "https"
            || url.port().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return false;
        }
        match (self, url.host_str()) {
            (Self::Messenger, Some("www.facebook.com")) => {
                let path = url.path().trim_end_matches('/');
                path == "/messages"
                    || ["/messages/t/", "/messages/e2ee/t/"]
                        .iter()
                        .any(|prefix| path.starts_with(prefix))
            }
            (Self::Gmail, Some("mail.google.com")) => {
                let path = url.path().trim_end_matches('/');
                path == "/mail"
                    || path.strip_prefix("/mail/u/").is_some_and(|account| {
                        !account.is_empty() && account.bytes().all(|byte| byte.is_ascii_digit())
                    })
            }
            _ => false,
        }
    }

    pub fn is_work_chat(self) -> bool {
        matches!(self, Self::Slack | Self::Teams)
    }

    pub fn is_chat_host(self, host: &str) -> bool {
        match self {
            Self::Slack => host == "app.slack.com",
            Self::Teams => matches!(
                host,
                "teams.microsoft.com" | "teams.cloud.microsoft" | "teams.live.com"
            ),
            _ => false,
        }
    }
}

impl ServiceSpec {
    pub fn profile_path(&self) -> PathBuf {
        Path::new("profiles").join(crate::profile::folder_name(self.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_services_have_stable_ids_and_separate_profiles() {
        let mut profiles = std::collections::HashSet::new();
        for service in Service::ALL {
            assert!(profiles.insert(service.spec().profile_path()));
        }
        for (key, service, name, label, url) in [
            (
                "slack",
                Service::Slack,
                "Slack",
                "svc-slack",
                "https://app.slack.com/client",
            ),
            (
                "teams",
                Service::Teams,
                "Microsoft Teams",
                "svc-teams",
                "https://teams.microsoft.com/",
            ),
            (
                "messenger",
                Service::Messenger,
                "Messenger",
                "svc-messenger",
                "https://www.facebook.com/messages/",
            ),
            (
                "gmail",
                Service::Gmail,
                "Gmail",
                "svc-gmail",
                "https://mail.google.com/",
            ),
        ] {
            assert_eq!(
                serde_json::from_value::<Service>(key.into()).unwrap(),
                service
            );
            let spec = service.spec();
            assert_eq!((spec.name, spec.label, spec.url), (name, label, url));
            #[cfg(windows)]
            assert_eq!(spec.profile_path(), Path::new("profiles").join(label));
        }
    }

    #[test]
    fn classroom_has_an_independent_persistent_profile() {
        let id: Service = serde_json::from_str(r#""classroom""#).unwrap();
        let spec = id.spec();
        assert_eq!(spec.url, "https://classroom.google.com/");
        assert_eq!(spec.label, "svc-classroom");
        assert_eq!(
            spec.profile_path(),
            Path::new("profiles").join(crate::profile::folder_name("classroom"))
        );
        assert!(!id.supports_preferences());
        for chat in [Service::Telegram, Service::Discord, Service::WhatsApp] {
            assert_ne!(spec.profile_path(), chat.spec().profile_path());
        }
    }

    #[test]
    fn telegram_keeps_its_label_and_windows_profile() {
        let telegram = Service::Telegram.spec();
        assert_eq!(telegram.label, "svc-telegram");
        assert_eq!(telegram.url, "https://web.telegram.org/a/");
        #[cfg(windows)]
        assert_eq!(telegram.profile_path(), Path::new("profiles/svc-telegram"));
    }

    #[test]
    fn discord_uses_a_separate_view_and_profile() {
        let discord = Service::Discord.spec();
        assert_eq!(discord.label, "svc-discord");
        assert_eq!(discord.url, "https://discord.com/app");
        #[cfg(windows)]
        assert_eq!(discord.profile_path(), Path::new("profiles/svc-discord"));
        assert_ne!(
            discord.profile_path(),
            Service::Telegram.spec().profile_path()
        );
    }

    #[test]
    fn whatsapp_uses_its_official_url_and_own_stable_profile() {
        let whatsapp = Service::WhatsApp.spec();
        assert_eq!(whatsapp.url, "https://web.whatsapp.com/");
        assert_eq!(whatsapp.label, "svc-whatsapp");
        let profile = whatsapp.profile_path();
        #[cfg(windows)]
        assert_eq!(profile, Path::new("profiles/svc-whatsapp"));
        #[cfg(not(windows))]
        assert_eq!(profile, Path::new("profiles/whatsapp"));
        for service in [Service::Telegram, Service::Discord] {
            let existing = service.spec();
            assert_ne!(whatsapp.label, existing.label);
            assert_ne!(profile, existing.profile_path());
        }
    }
}
