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

/// Hosts that serve a service's attachments. A window opened to one of these
/// shows a file or turns into a download.
pub fn attachment_host(service: Service, url: &Url) -> bool {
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
        Service::Discord => matches!(host, "cdn.discordapp.com" | "media.discordapp.net"),
        Service::Slack => matches!(host, "files.slack.com" | "slack-files.com"),
        Service::Gmail => domain(host, "mail-attachment.googleusercontent.com"),
        Service::Messenger => domain(host, "fbcdn.net") || domain(host, "fbsbx.com"),
        _ => false,
    }
}

/// A blob: URL created by one of the service's own pages, such as a file
/// WhatsApp decrypted in the page.
pub fn service_blob(service: Service, url: &Url) -> bool {
    url.scheme() == "blob"
        && Url::parse(url.path()).is_ok_and(|inner| service_document(service, &inner))
}

/// A service blob created by the same origin as the page that asked for it.
pub fn same_service_blob(service: Service, source: &Url, url: &Url) -> bool {
    let origin = source.origin();
    service_blob(service, url) && origin.is_tuple() && url.origin() == origin
}

/// A window the user opened to see or save one of the service's files.
pub fn file_destination(service: Service, source: &Url, url: &Url) -> bool {
    service_document(service, source)
        && (attachment_host(service, url) || same_service_blob(service, source, url))
}

pub fn internal_destination(service: Service, url: &Url) -> bool {
    if service_document(service, url)
        || authentication_page(service, url)
        || attachment_host(service, url)
    {
        return true;
    }
    if url.scheme() != "https" || url.port().is_some() {
        return false;
    }
    match service {
        Service::Discord => url.host_str() == Some("discord.gg"),
        Service::WhatsApp => matches!(url.host_str(), Some("wa.me" | "api.whatsapp.com")),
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
    fn same_service_blob_accepts_only_the_pages_own_blobs() {
        let chat = Url::parse("https://web.whatsapp.com/").unwrap();
        let blob = |raw: &str| Url::parse(raw).unwrap();
        let own = blob("blob:https://web.whatsapp.com/1b2c3d4e-0000-4000-8000-000000000000");
        assert!(same_service_blob(Service::WhatsApp, &chat, &own));
        assert!(service_blob(Service::WhatsApp, &own));

        for other in [
            "blob:https://example.com/1b2c3d4e",
            "blob:https://web.whatsapp.com.example.com/1b2c3d4e",
            "blob:http://web.whatsapp.com/1b2c3d4e",
            "blob:null/1b2c3d4e",
            "data:application/pdf;base64,JVBERi0xLjQK",
            "https://web.whatsapp.com/1b2c3d4e",
        ] {
            assert!(
                !same_service_blob(Service::WhatsApp, &chat, &blob(other)),
                "{other}"
            );
        }
        // The blob belongs to WhatsApp, not to the service asking for it.
        let discord = Url::parse(DISCORD).unwrap();
        assert!(!same_service_blob(Service::Discord, &discord, &own));
        assert!(!same_service_blob(
            Service::WhatsApp,
            &Url::parse("https://example.com/").unwrap(),
            &own
        ));
    }

    #[test]
    fn attachment_hosts_are_files_and_invites_or_other_sites_are_not() {
        let file = |service, raw: &str| attachment_host(service, &Url::parse(raw).unwrap());
        assert!(file(
            Service::Discord,
            "https://cdn.discordapp.com/attachments/1/2/report.pdf?ex=1"
        ));
        assert!(file(
            Service::Discord,
            "https://media.discordapp.net/attachments/1/2/a.png"
        ));
        assert!(file(
            Service::Slack,
            "https://files.slack.com/files-pri/T1/x.pdf"
        ));
        assert!(file(
            Service::Gmail,
            "https://mail-attachment.googleusercontent.com/attachment/u/0/"
        ));
        assert!(file(
            Service::Messenger,
            "https://scontent.xx.fbcdn.net/v/a.jpg"
        ));
        for (service, raw) in [
            (Service::Discord, "https://discord.gg/invite"),
            (Service::Discord, "https://example.com/report.pdf"),
            (
                Service::Discord,
                "http://cdn.discordapp.com/attachments/1/2/a.pdf",
            ),
            (
                Service::Discord,
                "https://cdn.discordapp.com:8443/attachments/1/2/a.pdf",
            ),
            (
                Service::Discord,
                "https://user@cdn.discordapp.com/attachments/1/2/a.pdf",
            ),
            (
                Service::Discord,
                "https://cdn.discordapp.com.example.com/a.pdf",
            ),
            (
                Service::Slack,
                "https://cdn.discordapp.com/attachments/1/2/a.pdf",
            ),
            (
                Service::WhatsApp,
                "https://cdn.discordapp.com/attachments/1/2/a.pdf",
            ),
            (Service::Gmail, "https://googleusercontent.com/a.pdf"),
        ] {
            assert!(!file(service, raw), "{service:?} {raw}");
        }
        // Invites stay with Discord but are not files.
        let invite = Url::parse("https://discord.gg/invite").unwrap();
        assert!(internal_destination(Service::Discord, &invite));
    }

    #[test]
    fn file_windows_need_a_service_page_as_their_source() {
        let channel = Url::parse(DISCORD).unwrap();
        let pdf = Url::parse("https://cdn.discordapp.com/attachments/1/2/report.pdf").unwrap();
        assert!(file_destination(Service::Discord, &channel, &pdf));
        let sign_in = Url::parse("https://accounts.google.com/").unwrap();
        assert!(!file_destination(Service::Discord, &sign_in, &pdf));
        for raw in [
            "https://discord.gg/invite",
            "https://example.com/a.pdf",
            DISCORD,
        ] {
            assert!(
                !file_destination(Service::Discord, &channel, &Url::parse(raw).unwrap()),
                "{raw}"
            );
        }
        let chat = Url::parse("https://web.whatsapp.com/").unwrap();
        let own = Url::parse("blob:https://web.whatsapp.com/1b2c3d4e").unwrap();
        assert!(file_destination(Service::WhatsApp, &chat, &own));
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
