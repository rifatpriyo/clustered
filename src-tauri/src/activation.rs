// Latest-request activation: only the most recent service request takes effect.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

use serde::{Deserialize, Serialize};

use crate::services::Service;

/// A local shell pane drawn over the content area. While one is open the
/// active service view is hidden, because native children cover the shell.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Overlay {
    Settings,
    Downloads,
}

#[derive(Default)]
pub struct Activation {
    latest_request: u64,
    pub active: Option<Service>,
    pub overlay: Option<Overlay>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivationResult {
    pub active: Option<Service>,
    pub settings_open: bool,
    pub downloads_open: bool,
    pub error: Option<String>,
}

impl Activation {
    pub fn request(&mut self, request_id: u64) -> bool {
        if request_id <= self.latest_request {
            return false;
        }
        self.latest_request = request_id;
        true
    }

    pub fn current(&self) -> ActivationResult {
        ActivationResult {
            active: self.active,
            settings_open: self.overlay == Some(Overlay::Settings),
            downloads_open: self.overlay == Some(Overlay::Downloads),
            error: None,
        }
    }

    /// The service on screen. A pane hides it.
    pub fn visible(&self) -> Option<Service> {
        self.active.filter(|_| self.overlay.is_none())
    }

    #[cfg(test)]
    fn set_settings(
        &mut self,
        request_id: u64,
        open: bool,
        update: impl FnOnce(Option<Service>) -> Result<(), String>,
    ) -> ActivationResult {
        self.set_overlay(request_id, Overlay::Settings, open, |active, _| {
            update(active)
        })
    }

    /// Opens `overlay`, or closes it if it is the open one. Closing an overlay
    /// that is not open leaves the current one in place.
    pub fn set_overlay(
        &mut self,
        request_id: u64,
        overlay: Overlay,
        open: bool,
        update: impl FnOnce(Option<Service>, Option<Overlay>) -> Result<(), String>,
    ) -> ActivationResult {
        if !self.request(request_id) {
            return self.current();
        }
        let target = if open {
            Some(overlay)
        } else if self.overlay == Some(overlay) {
            None
        } else {
            self.overlay
        };
        if target == self.overlay {
            return self.current();
        }
        match update(self.active, target) {
            Ok(()) => {
                self.overlay = target;
                self.current()
            }
            Err(error) => self.failed(error),
        }
    }

    pub fn finish(
        &mut self,
        request_id: u64,
        service: Service,
        show: impl FnOnce(Option<Service>) -> Result<(), String>,
    ) -> ActivationResult {
        // A newer click may have arrived while creating this child.
        if request_id != self.latest_request {
            return self.current();
        }

        match show(self.active) {
            Ok(()) => {
                self.active = Some(service);
                self.overlay = None;
                self.current()
            }
            Err(error) => self.failed(error),
        }
    }

    fn failed(&self, error: String) -> ActivationResult {
        ActivationResult {
            error: Some(error),
            ..self.current()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Service::{Discord, Telegram, WhatsApp};

    #[test]
    fn slow_discord_open_cannot_take_focus_from_a_newer_telegram_click() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, Telegram, |_| Ok(()));

        activation.request(2);
        activation.request(3);
        let telegram = activation.finish(3, Telegram, |previous| {
            assert_eq!(previous, Some(Telegram));
            Ok(())
        });
        let late_discord = activation.finish(2, Discord, |_| panic!("stale view shown"));

        assert_eq!(telegram.active, Some(Telegram));
        assert_eq!(late_discord.active, Some(Telegram));
    }

    #[test]
    fn delayed_delivery_and_repeated_clicks_cannot_win_over_newer_ids() {
        let mut activation = Activation::default();
        assert!(activation.request(2));
        assert!(!activation.request(1));
        assert!(!activation.request(2));
        assert!(activation.request(3));
        activation.finish(2, Discord, |_| panic!("older click shown"));
        assert_eq!(
            activation.finish(3, Discord, |_| Ok(())).active,
            Some(Discord)
        );
    }

    #[test]
    fn rapid_switch_through_three_services_keeps_the_latest_choice() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, Discord, |_| Ok(()));

        activation.request(2);
        activation.request(3);
        activation.request(4);
        let discord = activation.finish(4, Discord, |previous| {
            assert_eq!(previous, Some(Discord));
            Ok(())
        });
        let late_whatsapp = activation.finish(2, WhatsApp, |_| panic!("stale WhatsApp view shown"));
        let late_telegram = activation.finish(3, Telegram, |_| panic!("stale Telegram view shown"));

        assert_eq!(discord.active, Some(Discord));
        assert_eq!(late_whatsapp.active, Some(Discord));
        assert_eq!(late_telegram.active, Some(Discord));
    }

    #[test]
    fn failure_preserves_the_active_service_and_allows_retry() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, Telegram, |_| Ok(()));

        activation.request(2);
        let failed = activation.finish(2, Discord, |_| Err("creation failed".into()));
        assert_eq!(failed.active, Some(Telegram));
        assert_eq!(failed.error.as_deref(), Some("creation failed"));

        activation.request(3);
        let retry = activation.finish(3, Discord, |previous| {
            assert_eq!(previous, Some(Telegram));
            Ok(())
        });
        assert_eq!(retry.active, Some(Discord));
        assert!(retry.error.is_none());
    }

    #[test]
    fn a_slow_classroom_open_cannot_replace_a_newer_chat_selection() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.request(2);
        activation.finish(2, Telegram, |_| Ok(()));
        let late = activation.finish(1, Service::Classroom, |_| panic!("stale Classroom shown"));
        assert_eq!(late.active, Some(Telegram));
    }

    #[test]
    fn delayed_work_chat_cannot_replace_a_newer_selection() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.request(2);
        activation.finish(2, Service::Teams, |_| Ok(()));
        let late = activation.finish(1, Service::Slack, |_| panic!("stale Slack shown"));
        assert_eq!(late.active, Some(Service::Teams));
    }

    #[test]
    fn settings_supersedes_pending_activation_and_restores_the_previous_service() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, Telegram, |_| Ok(()));
        activation.request(2);

        let settings = activation.set_settings(3, true, |previous| {
            assert_eq!(previous, Some(Telegram));
            Ok(())
        });
        assert!(settings.settings_open);
        assert!(
            activation
                .finish(2, Discord, |_| panic!("late service covered Settings"))
                .settings_open
        );

        let restored = activation.set_settings(4, false, |previous| {
            assert_eq!(previous, Some(Telegram));
            Ok(())
        });
        assert!(!restored.settings_open);
        assert_eq!(restored.active, Some(Telegram));
    }

    #[test]
    fn a_service_selection_leaves_settings_only_when_the_view_is_ready() {
        let mut activation = Activation::default();
        activation.set_settings(1, true, |_| Ok(()));
        activation.request(3);
        assert!(
            activation
                .set_settings(2, false, |_| panic!("stale Settings close"))
                .settings_open
        );
        assert!(
            activation
                .finish(3, Discord, |_| Err("could not show view".into()))
                .settings_open
        );

        activation.request(4);
        let opened = activation.finish(4, Discord, |_| Ok(()));
        assert!(!opened.settings_open);
        assert_eq!(opened.active, Some(Discord));
    }

    #[test]
    fn downloads_replaces_settings_and_closing_settings_keeps_downloads() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, Telegram, |_| Ok(()));
        assert!(activation.set_settings(2, true, |_| Ok(())).settings_open);

        let downloads = activation.set_overlay(3, Overlay::Downloads, true, |active, target| {
            assert_eq!(active, Some(Telegram));
            assert_eq!(target, Some(Overlay::Downloads));
            Ok(())
        });
        assert!(downloads.downloads_open && !downloads.settings_open);

        let unchanged = activation.set_settings(4, false, |_| panic!("Downloads closed"));
        assert!(unchanged.downloads_open);

        let restored = activation.set_overlay(5, Overlay::Downloads, false, |_, target| {
            assert_eq!(target, None);
            Ok(())
        });
        assert!(!restored.downloads_open && !restored.settings_open);
        assert_eq!(restored.active, Some(Telegram));
    }
}
