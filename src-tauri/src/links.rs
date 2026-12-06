use url::Url;

use crate::services::Service;

#[cfg(windows)]
pub mod windows;

fn web_url(raw: &str) -> Option<Url> {
    if raw.contains('\\') || raw.chars().any(|ch| ch.is_control() || ch.is_whitespace()) {
        return None;
    }
    let url = Url::parse(raw).ok()?;
    let (scheme, _) = raw.split_once("://")?;
    let host = url.host_str()?;
    (matches!(url.scheme(), "http" | "https")
        && scheme.eq_ignore_ascii_case(url.scheme())
        && url.username().is_empty()
        && url.password().is_none()
        && !domain(host, "localhost"))
    .then_some(url)
}

fn domain(host: &str, root: &str) -> bool {
    host == root
        || host
            .strip_suffix(root)
            .is_some_and(|prefix| prefix.ends_with('.'))
}

pub fn service_document(service: Service, url: &Url) -> bool {
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    match service {
        Service::Telegram => host == "web.telegram.org",
        Service::Discord => matches!(host, "discord.com" | "www.discord.com" | "discordapp.com"),
        Service::WhatsApp => host == "web.whatsapp.com",
        Service::Classroom => host == "classroom.google.com",
        Service::Slack => domain(host, "slack.com"),
        Service::Teams => service.is_chat_host(host),
        Service::Messenger => matches!(
            host,
            "www.facebook.com" | "messenger.com" | "www.messenger.com"
        ),
        Service::Gmail => host == "mail.google.com",
    }
}

pub fn authentication_page(service: Service, url: &Url) -> bool {
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    let host = url.host_str().unwrap_or_default();
    let provider_identity = match service {
        Service::Gmail | Service::Classroom => host == "accounts.google.com",
        Service::Teams => matches!(
            host,
            "login.microsoftonline.com" | "login.microsoft.com" | "login.live.com"
        ),
        Service::Slack => host == "accounts.google.com" || host == "login.microsoftonline.com",
        Service::Messenger => {
            matches!(host, "accountscenter.facebook.com" | "www.meta.com")
                && url.path().starts_with("/accounts/")
        }
        Service::Telegram => host == "oauth.telegram.org",
        _ => false,
    };
    provider_identity
        || (service_document(service, url)
            && url.path().split('/').any(|segment| {
                matches!(
                    segment,
                    "login"
                        | "login.php"
                        | "signin"
                        | "sign-in"
                        | "workspace-signin"
                        | "oauth"
                        | "oauth2"
                        | "sso"
                        | "saml"
                        | "auth"
                        | "checkpoint"
                        | "register"
                )
            }))
}

pub fn internal_destination(service: Service, url: &Url) -> bool {
    if service_document(service, url) || authentication_page(service, url) {
        return true;
    }
    if url.scheme() != "https" || url.port().is_some() {
        return false;
    }
    match service {
        Service::Discord => matches!(
            url.host_str(),
            Some("discord.gg" | "cdn.discordapp.com" | "media.discordapp.net")
        ),
        Service::WhatsApp => matches!(url.host_str(), Some("wa.me" | "api.whatsapp.com")),
        Service::Slack => matches!(url.host_str(), Some("files.slack.com" | "slack-files.com")),
        Service::Gmail => url
            .host_str()
            .is_some_and(|host| domain(host, "mail-attachment.googleusercontent.com")),
        Service::Messenger => url
            .host_str()
            .is_some_and(|host| domain(host, "fbcdn.net") || domain(host, "fbsbx.com")),
        _ => false,
    }
}

pub fn provider_relay(service: Service, url: &Url) -> bool {
    service == Service::Discord
        && service_document(service, url)
        && url.path().trim_end_matches('/') == "/redirect"
}

pub fn can_open_outside(service: Service, source: &Url) -> bool {
    service_document(service, source) && !authentication_page(service, source)
}

pub struct BrowserLink(String);

impl BrowserLink {
    pub fn from_activation(
        service: Service,
        source: Option<&Url>,
        raw: &str,
        user: bool,
    ) -> Option<Self> {
        if !user || !source.is_some_and(|url| can_open_outside(service, url)) {
            return None;
        }
        let url = web_url(raw)?;
        (!internal_destination(service, &url)).then(|| Self(raw.to_owned()))
    }

    pub fn open_with<E>(self, open: impl FnOnce(&str) -> Result<(), E>) -> Result<(), E> {
        open(&self.0)
    }
}

pub struct PendingPopup {
    pub source: Url,
    pub initiated_by_user: bool,
}

impl PendingPopup {
    pub fn first_destination(&self, service: Service, raw: &str) -> Option<BrowserLink> {
        BrowserLink::from_activation(service, Some(&self.source), raw, self.initiated_by_user)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRIVE: &str =
        "https://drive.google.com/file/d/example/view?resourcekey=a%2Fb&usp=sharing#page=2";
    const DISCORD: &str = "https://discord.com/channels/123/456";

    #[test]
    fn deliberate_same_tab_and_new_window_links_keep_the_full_url() {
        let channel = Url::parse(DISCORD).unwrap();
        let mut launches = Vec::new();
        for target in ["http://example.com/plain", DRIVE, DRIVE] {
            BrowserLink::from_activation(Service::Discord, Some(&channel), target, true)
                .unwrap()
                .open_with(|url| {
                    launches.push(url.to_owned());
                    Ok::<_, ()>(())
                })
                .unwrap();
        }
        assert_eq!(launches, ["http://example.com/plain", DRIVE, DRIVE]);
    }

    #[test]
    fn internal_links_attachments_and_login_flows_stay_with_the_provider() {
        let channel = Url::parse(DISCORD).unwrap();
        for url in [
            DISCORD,
            "https://discord.com/redirect?url=https%3A%2F%2Fexample.com",
            "https://cdn.discordapp.com/attachments/123/file.pdf",
            "https://discord.com/login",
        ] {
            assert!(
                BrowserLink::from_activation(Service::Discord, Some(&channel), url, true).is_none()
            );
        }
        let gmail = Url::parse("https://mail.google.com/mail/u/1/#inbox").unwrap();
        assert!(BrowserLink::from_activation(
            Service::Gmail,
            Some(&gmail),
            "https://accounts.google.com/AccountChooser",
            true
        )
        .is_none());
        let sign_in = Url::parse("https://app.slack.com/workspace-signin").unwrap();
        assert!(BrowserLink::from_activation(
            Service::Slack,
            Some(&sign_in),
            "https://idp.example/sso",
            true
        )
        .is_none());
        assert!(BrowserLink::from_activation(
            Service::Discord,
            Some(&channel),
            "https://classroom.google.com/",
            true
        )
        .is_some());
    }

    #[test]
    fn background_blank_and_untrusted_requests_do_not_launch() {
        let channel = Url::parse(DISCORD).unwrap();
        let imitation = Url::parse("https://discord.com.example.com/channels").unwrap();
        assert!(
            BrowserLink::from_activation(Service::Discord, Some(&channel), DRIVE, false).is_none()
        );
        assert!(
            BrowserLink::from_activation(Service::Discord, Some(&imitation), DRIVE, true).is_none()
        );
        for url in [
            "about:blank",
            "mailto:test@example.com",
            "file:///C:/Test",
            "https://user:pass@example.com/",
            "https://tauri.localhost/",
        ] {
            assert!(
                BrowserLink::from_activation(Service::Discord, Some(&channel), url, true).is_none()
            );
        }
        let mut pending = Some(PendingPopup {
            source: channel,
            initiated_by_user: true,
        });
        let mut launches = Vec::new();
        for _ in 0..2 {
            if let Some(link) = pending
                .take()
                .and_then(|intent| intent.first_destination(Service::Discord, DRIVE))
            {
                link.open_with(|url| {
                    launches.push(url.to_owned());
                    Ok::<_, ()>(())
                })
                .unwrap();
            }
        }
        assert_eq!(launches, [DRIVE]);
    }

    #[test]
    fn opener_failure_is_reported_and_a_new_click_can_retry() {
        let channel = Url::parse(DISCORD).unwrap();
        let try_open = |failed| {
            BrowserLink::from_activation(Service::Discord, Some(&channel), DRIVE, true)
                .unwrap()
                .open_with(|_| if failed { Err(31) } else { Ok(()) })
        };
        assert_eq!(try_open(true), Err(31));
        assert_eq!(try_open(false), Ok(()));
    }
}
