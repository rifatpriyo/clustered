// Latest-request activation adapted from Cloister's src-tauri/src/runtime/activation.rs.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

use serde::Serialize;

use crate::services::Service;

#[derive(Default)]
pub struct Activation {
    latest_request: u64,
    pub active: Option<Service>,
}

#[derive(Debug, Serialize)]
pub struct ActivationResult {
    active: Option<Service>,
    error: Option<String>,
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
            error: None,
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
                self.current()
            }
            Err(error) => ActivationResult {
                active: self.active,
                error: Some(error),
            },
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
}
