// WinRT toast click routing back to the service that raised the notification.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

use std::{
    cell::RefCell,
    collections::HashMap,
    sync::atomic::{AtomicU64, Ordering},
};

use tauri::{AppHandle, Manager, Webview};
use url::Url;
use webview2_com::{
    take_pwstr,
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Notification, ICoreWebView2Profile4, ICoreWebView2_24,
        COREWEBVIEW2_PERMISSION_KIND, COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
        COREWEBVIEW2_PERMISSION_STATE_ALLOW,
    },
    NotificationCloseRequestedEventHandler, NotificationReceivedEventHandler,
    PermissionRequestedEventHandler, SetPermissionStateCompletedHandler,
};
use windows::{
    core::{Interface, Result, HSTRING, PWSTR},
    Data::Xml::Dom::XmlDocument,
    Foundation::TypedEventHandler,
    Win32::System::WinRT::{RoInitialize, RO_INIT_SINGLETHREADED},
    UI::Notifications::{
        NotificationSetting, ToastNotification, ToastNotificationManager, ToastNotifier,
    },
};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::{
        Input::KeyboardAndMouse::GetFocus,
        Shell::SetCurrentProcessExplicitAppUserModelID,
        WindowsAndMessaging::{
            GetAncestor, GetForegroundWindow, IsChild, IsIconic, IsWindowVisible, GA_ROOT,
        },
    },
};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

use super::{
    banner, click_callback, leaves_unread, open_service, route, toast_xml, trusted_origin, Alerts,
    Icons, Previews, Service,
};

// WebView2 interfaces belong to the window's STA. WinRT callbacks only post an
// ID back to that thread and never capture a WebView2 COM pointer.
thread_local! {
    static HANDLERS: RefCell<HashMap<Service, Registration>> = RefCell::default();
    static TOASTS: RefCell<HashMap<u64, ActiveToast>> = RefCell::default();
}
static NEXT_TOAST: AtomicU64 = AtomicU64::new(1);

pub(super) fn register_identity(app: &AppHandle) {
    let id = &app.config().identifier;
    let display_name = crate::brand::name(app);
    // The installer also supplies this AUMID on its Start menu shortcut.
    // Register the display name for unpackaged developer runs under the same app identity.
    let user = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok((key, _)) = user.create_subkey(format!(r"Software\Classes\AppUserModelId\{id}")) {
        let _ = key.set_value("DisplayName", &display_name);
        // Without an icon, banners from developer runs show a blank square.
        if let Some(icon) = app.state::<Icons>().app() {
            let _ = key.set_value("IconUri", &icon.as_os_str());
        }
    }
    let wide: Vec<_> = id.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
        // The window thread owns the WinRT objects for its lifetime.
        let _ = RoInitialize(RO_INIT_SINGLETHREADED);
    }
}

struct Registration {
    core: ICoreWebView2_24,
    token: i64,
    permission: i64,
}

impl Drop for Registration {
    fn drop(&mut self) {
        let _ = unsafe { self.core.remove_NotificationReceived(self.token) };
        let _ = unsafe { self.core.remove_PermissionRequested(self.permission) };
    }
}

// The service's own site may send notifications, so the page raises them and
// the alert switch decides whether a banner appears. Granting up front keeps
// `Notification.permission` at "granted" for pages that never ask; the request
// handler covers the other hosts a work chat runs on.
unsafe fn allow_notifications(core: &ICoreWebView2_24, service: Service) -> Result<i64> {
    if let Ok(origin) = Url::parse(service.spec().url) {
        let origin = origin.origin().ascii_serialization();
        if let Ok(profile) = core
            .Profile()
            .and_then(|profile| profile.cast::<ICoreWebView2Profile4>())
        {
            let _ = profile.SetPermissionState(
                COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
                &HSTRING::from(origin),
                COREWEBVIEW2_PERMISSION_STATE_ALLOW,
                &SetPermissionStateCompletedHandler::create(Box::new(|_| Ok(()))),
            );
        }
    }
    let handler = PermissionRequestedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else { return Ok(()) };
        let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
        args.PermissionKind(&mut kind)?;
        if kind != COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS {
            return Ok(());
        }
        let mut uri = PWSTR::null();
        args.Uri(&mut uri)?;
        let origin = Url::parse(&take_pwstr(uri))
            .map(|url| url.origin().ascii_serialization())
            .unwrap_or_default();
        if trusted_origin(service, &origin) {
            args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW)?;
        }
        Ok(())
    }));
    let mut token = 0;
    core.add_PermissionRequested(&handler, &mut token)?;
    Ok(token)
}

pub(super) fn attach(view: &Webview, service: Service) {
    let app = view.app_handle().clone();
    let _ = view.with_webview(move |platform| {
        if HANDLERS.with_borrow(|handlers| handlers.contains_key(&service)) {
            return;
        }
        let registered = unsafe {
            let controller = platform.controller();
            (|| {
                let core = controller.CoreWebView2()?.cast::<ICoreWebView2_24>()?;
                let mut parent = Default::default();
                controller.ParentWindow(&mut parent)?;
                let mut token = 0;
                let callback =
                    NotificationReceivedEventHandler::create(Box::new(move |sender, args| {
                        let Some(args) = args else { return Ok(()) };
                        // Take ownership of every intercepted event before inspecting it.
                        args.SetHandled(true)?;
                        let mut origin = PWSTR::null();
                        args.SenderOrigin(&mut origin)?;
                        let origin = take_pwstr(origin);
                        let enabled = app
                            .state::<Alerts>()
                            .0
                            .lock()
                            .expect("desktop alert settings")
                            .get(&service)
                            .copied()
                            .unwrap_or(false);
                        let ChatFocus {
                            foreground,
                            visible,
                            focused,
                        } = chat_focus(parent.0);
                        if leaves_unread(service, &origin, enabled, foreground && visible) {
                            crate::unread::mark_alerted(&app, service);
                        }
                        let page = if enabled && service.has_contextual_signals() {
                            sender.and_then(|core| {
                                let mut source = PWSTR::null();
                                core.Source(&mut source).ok()?;
                                Url::parse(&take_pwstr(source)).ok()
                            })
                        } else {
                            None
                        };
                        crate::trace::link_trace!(
                            "notification {service:?} origin={origin} enabled={enabled} foreground={foreground} focused={focused}"
                        );
                        if let Some((name, body)) = route(
                            service,
                            &origin,
                            enabled,
                            foreground,
                            focused,
                            page.as_ref(),
                        ) {
                            let notification = args.Notification()?;
                            if let Err(error) = show_toast(&app, service, name, body, notification)
                            {
                                eprintln!(
                                    "Windows could not deliver a desktop alert (0x{:08X}).",
                                    error.code().0 as u32
                                );
                            }
                        }
                        Ok(())
                    }));
                core.add_NotificationReceived(&callback, &mut token)?;
                let permission = if service.supports_preferences() {
                    allow_notifications(&core, service).unwrap_or(0)
                } else {
                    0
                };
                Ok::<_, windows::core::Error>(Registration {
                    core,
                    token,
                    permission,
                })
            })()
        };
        match registered {
            Ok(hook) => HANDLERS.with_borrow_mut(|handlers| {
                handlers.insert(service, hook);
            }),
            Err(_) => eprintln!("WebView2 page notifications are unavailable for this view."),
        }
    });
}

struct ChatFocus {
    /// oriole is the active window.
    foreground: bool,
    /// The service is the one on screen.
    visible: bool,
    /// The service has the keyboard.
    focused: bool,
}

fn chat_focus(container: HWND) -> ChatFocus {
    unsafe {
        let window = GetAncestor(container, GA_ROOT);
        let foreground = !window.is_null()
            && IsWindowVisible(window) != 0
            && IsIconic(window) == 0
            && GetForegroundWindow() == window;
        let focus = GetFocus();
        let visible = IsWindowVisible(container) != 0;
        let focused = visible
            && !focus.is_null()
            && (focus == container || IsChild(container, focus) != 0);
        ChatFocus {
            foreground,
            visible,
            focused,
        }
    }
}

struct ActiveToast {
    page: ICoreWebView2Notification,
    toast: ToastNotification,
    notifier: ToastNotifier,
    activated: Option<i64>,
    dismissed: Option<i64>,
    failed: Option<i64>,
    page_close: Option<i64>,
}

impl Drop for ActiveToast {
    fn drop(&mut self) {
        if let Some(token) = self.activated {
            let _ = self.toast.RemoveActivated(token);
        }
        if let Some(token) = self.dismissed {
            let _ = self.toast.RemoveDismissed(token);
        }
        if let Some(token) = self.failed {
            let _ = self.toast.RemoveFailed(token);
        }
        if let Some(token) = self.page_close {
            let _ = unsafe { self.page.remove_CloseRequested(token) };
        }
    }
}

fn take_toast(id: u64) -> Option<ActiveToast> {
    TOASTS.with_borrow_mut(|toasts| toasts.remove(&id))
}

fn show_toast(
    app: &AppHandle,
    service: Service,
    title: &'static str,
    body: &'static str,
    page: ICoreWebView2Notification,
) -> Result<()> {
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(
        &app.config().identifier,
    ))?;
    // Some unpackaged identities cannot query Setting before their first
    // toast. Show still goes through Windows' notification policy.
    if notifier
        .Setting()
        .is_ok_and(|setting| setting != NotificationSetting::Enabled)
    {
        return Ok(());
    }
    // Without previews, only the service's name and a generic body reach Windows.
    let preview = app.state::<Previews>().shown().then(|| unsafe {
        let (mut sender, mut text) = (PWSTR::null(), PWSTR::null());
        let _ = page.Title(&mut sender);
        let _ = page.Body(&mut text);
        (take_pwstr(sender), take_pwstr(text))
    });
    let shown = banner(
        service,
        (title, body),
        preview
            .as_ref()
            .map(|(sender, text)| (sender.as_str(), text.as_str())),
    );
    let mut silent = false.into();
    let _ = unsafe { page.IsSilent(&mut silent) };
    let icon = app.state::<Icons>().service(service);
    let xml = XmlDocument::new()?;
    xml.LoadXml(&HSTRING::from(toast_xml(
        service,
        &shown,
        icon.as_deref(),
        silent.as_bool(),
    )))?;
    let toast = ToastNotification::CreateToastNotification(&xml)?;
    let id = NEXT_TOAST.fetch_add(1, Ordering::Relaxed);
    let mut entry = ActiveToast {
        page: page.clone(),
        toast: toast.clone(),
        notifier: notifier.clone(),
        activated: None,
        dismissed: None,
        failed: None,
        page_close: None,
    };

    let activation = app.clone();
    let click = click_callback(service, move |service| {
        let app = activation.clone();
        let _ = activation.run_on_main_thread(move || {
            if let Some(entry) = take_toast(id) {
                let _ = unsafe { entry.page.ReportClicked() };
                open_service(&app, service);
            }
        });
    });
    entry.activated = Some(toast.Activated(&TypedEventHandler::new(move |_, _| {
        click();
        Ok(())
    }))?);

    let dismissal = app.clone();
    entry.dismissed = Some(toast.Dismissed(&TypedEventHandler::new(move |_, _| {
        let _ = dismissal.run_on_main_thread(move || {
            if let Some(entry) = take_toast(id) {
                let _ = unsafe { entry.page.ReportClosed() };
            }
        });
        Ok(())
    }))?);

    let failure = app.clone();
    entry.failed = Some(toast.Failed(&TypedEventHandler::new(move |_, _| {
        let _ = failure.run_on_main_thread(move || {
            if let Some(entry) = take_toast(id) {
                let _ = unsafe { entry.page.ReportClosed() };
            }
        });
        Ok(())
    }))?);

    let mut close_token = 0;
    unsafe {
        page.add_CloseRequested(
            &NotificationCloseRequestedEventHandler::create(Box::new(move |_, _| {
                if let Some(entry) = take_toast(id) {
                    let _ = entry.notifier.Hide(&entry.toast);
                }
                Ok(())
            })),
            &mut close_token,
        )?;
    }
    entry.page_close = Some(close_token);
    TOASTS.with_borrow_mut(|toasts| toasts.insert(id, entry));
    if let Err(error) = notifier.Show(&toast) {
        take_toast(id);
        return Err(error);
    }
    let _ = unsafe { page.ReportShown() };
    Ok(())
}

pub(super) fn detach_all() {
    let toasts = TOASTS.with_borrow_mut(std::mem::take);
    for (_, entry) in toasts {
        let _ = entry.notifier.Hide(&entry.toast);
    }
    let handlers = HANDLERS.with_borrow_mut(std::mem::take);
    drop(handlers);
}
