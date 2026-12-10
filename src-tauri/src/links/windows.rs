use std::{
    collections::VecDeque,
    ptr::null,
    sync::{Arc, Mutex},
    time::Duration,
};

use tauri::{AppHandle, Manager, Webview};
use url::Url;
use webview2_com::{
    take_pwstr,
    Microsoft::Web::WebView2::Win32::{ICoreWebView2, ICoreWebView2NewWindowRequestedEventArgs3},
    NavigationStartingEventHandler, NewWindowRequestedEventHandler,
};
use windows::core::{Interface, PWSTR};
use windows_sys::Win32::UI::{
    Shell::ShellExecuteW,
    WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING, SW_SHOWNORMAL},
};

use super::{can_open_outside, internal_destination, provider_relay, BrowserLink, PendingPopup};
use crate::services::Service;
use crate::trace::{link_trace, shown, shown_opt};

const BLANK: &str = "about:blank";
const POPUP_TIMEOUT: Duration = Duration::from_secs(10);

pub struct PopupRequest {
    url: Url,
    pub raw: String,
    pub source: Option<Url>,
    pub user: bool,
}

#[derive(Clone, Default)]
pub struct PopupRequests(Arc<Mutex<VecDeque<PopupRequest>>>);

impl PopupRequests {
    pub fn take(&self, url: &Url) -> Option<PopupRequest> {
        let mut requests = self.0.lock().expect("popup requests");
        let index = requests.iter().position(|request| request.url == *url)?;
        requests.remove(index)
    }

    fn push(&self, request: PopupRequest) {
        let mut requests = self.0.lock().expect("popup requests");
        if requests.len() == 32 {
            requests.pop_front();
        }
        requests.push_back(request);
    }
}

unsafe fn current_url(core: &ICoreWebView2) -> Option<Url> {
    let mut uri = PWSTR::null();
    core.Source(&mut uri).ok()?;
    Url::parse(&take_pwstr(uri)).ok()
}

pub fn attach(
    view: &Webview,
    service: Service,
    requests: PopupRequests,
    pending: Option<PendingPopup>,
) {
    let app = view.app_handle().clone();
    let label = view.label().to_owned();
    let trace_label = label.clone();
    let pending = Arc::new(Mutex::new(pending));
    if pending.lock().expect("popup intent").is_some() {
        let pending = pending.clone();
        let app = app.clone();
        let label = label.clone();
        // An abandoned blank WindowProxy must not keep a hidden window alive.
        tauri::async_runtime::spawn_blocking(move || {
            std::thread::sleep(POPUP_TIMEOUT);
            if pending.lock().expect("popup intent").take().is_some() {
                link_trace!("{label} pending popup timed out -> close");
                update_popup(&app, &label, false);
            }
        });
    }
    if view
        .with_webview(move |platform| unsafe {
            let Ok(core) = platform.controller().CoreWebView2() else {
                return;
            };
            // Wry defers its popup callback to the window's message loop. This
            // companion event only supplies the native gesture and source details
            // that Tauri's popup callback does not expose.
            let popup = NewWindowRequestedEventHandler::create(Box::new(move |core, args| {
                let (Some(core), Some(args)) = (core, args) else {
                    return Ok(());
                };
                let mut raw = PWSTR::null();
                let mut user = false.into();
                args.Uri(&mut raw)?;
                let raw = take_pwstr(raw);
                args.IsUserInitiated(&mut user)?;
                let raw = if raw.is_empty() {
                    BLANK.to_owned()
                } else {
                    raw
                };
                let Ok(url) = Url::parse(&raw) else {
                    return Ok(());
                };
                let source = current_url(&core);
                let same_frame_origin = args
                    .cast::<ICoreWebView2NewWindowRequestedEventArgs3>()
                    .map_or(true, |args| {
                        let frame_url = args.OriginalSourceFrameInfo().ok().and_then(|frame| {
                            let mut uri = PWSTR::null();
                            frame.Source(&mut uri).ok()?;
                            Url::parse(&take_pwstr(uri)).ok()
                        });
                        source
                            .as_ref()
                            .zip(frame_url.as_ref())
                            .is_some_and(|(page, frame)| page.origin() == frame.origin())
                    });
                link_trace!(
                    "{trace_label} NewWindowRequested raw={} source={} gesture={} same_frame_origin={same_frame_origin}",
                    shown(&raw),
                    shown_opt(source.as_ref()),
                    user.as_bool()
                );
                requests.push(PopupRequest {
                    url,
                    raw,
                    source,
                    user: user.as_bool() && same_frame_origin,
                });
                Ok(())
            }));
            if core.add_NewWindowRequested(&popup, &mut 0).is_err() {
                eprintln!("Could not read {} popup gestures.", service.spec().name);
            }

            let mut relay = None;
            let navigation = NavigationStartingEventHandler::create(Box::new(move |core, args| {
                let (Some(core), Some(args)) = (core, args) else {
                    return Ok(());
                };
                let mut raw = PWSTR::null();
                args.Uri(&mut raw)?;
                let raw = take_pwstr(raw);
                if raw == BLANK {
                    link_trace!("{label} NavigationStarting about:blank -> ignored");
                    return Ok(());
                }
                let mut user = false.into();
                let mut redirected = false.into();
                let mut id = 0;
                args.IsUserInitiated(&mut user)?;
                args.IsRedirected(&mut redirected)?;
                args.NavigationId(&mut id)?;

                let intent = pending.lock().expect("popup intent").take();
                if let Some(intent) = intent {
                    let pending_trace = |decision: &str| {
                        link_trace!(
                            "{label} pending-intent first destination raw={} source={} user={} -> {decision}",
                            shown(&raw),
                            shown(intent.source.as_str()),
                            intent.initiated_by_user
                        );
                    };
                    if let Some(link) = intent.first_destination(service, &raw) {
                        pending_trace("browser launch, close popup");
                        args.SetCancel(true)?;
                        launch(&app, service, link);
                        update_popup(&app, &label, false);
                    } else if Url::parse(&raw).is_ok_and(|url| {
                        internal_destination(service, &url)
                            || (super::authentication_page(service, &intent.source)
                                && super::web_url(&raw).is_some_and(|url| url.scheme() == "https"))
                    }) {
                        pending_trace("show popup");
                        update_popup(&app, &label, true);
                    } else {
                        pending_trace("cancel, close popup");
                        args.SetCancel(true)?;
                        update_popup(&app, &label, false);
                    }
                    return Ok(());
                }

                let source = current_url(&core);
                if !redirected.as_bool() {
                    relay = None;
                    if user.as_bool()
                        && source
                            .as_ref()
                            .is_some_and(|url| can_open_outside(service, url))
                        && Url::parse(&raw).is_ok_and(|url| provider_relay(service, &url))
                    {
                        relay = Some(id);
                    }
                }
                // Only a redirect in the same user-initiated provider relay may
                // carry the gesture forward. Background redirects stay in WebView2.
                let deliberate = if redirected.as_bool() {
                    relay == Some(id)
                } else {
                    user.as_bool()
                };
                if let Some(link) =
                    BrowserLink::from_activation(service, source.as_ref(), &raw, deliberate)
                {
                    link_trace!(
                        "{label} NavigationStarting {} -> browser launch",
                        shown(&raw)
                    );
                    args.SetCancel(true)?;
                    relay = None;
                    launch(&app, service, link);
                }
                Ok(())
            }));
            if core.add_NavigationStarting(&navigation, &mut 0).is_err() {
                eprintln!("Could not route {} web links.", service.spec().name);
            }
        })
        .is_err()
    {
        eprintln!("Could not configure {} link handling.", service.spec().name);
    }
}

fn after_callback(app: &AppHandle, action: impl FnOnce(&AppHandle) + Send + 'static) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || action(&handle));
    });
}

fn update_popup(app: &AppHandle, label: &str, show: bool) {
    let label = label.to_owned();
    after_callback(app, move |app| {
        if let Some(window) = app.get_webview_window(&label) {
            if show {
                let _ = window.show();
                let _ = window.set_focus();
            } else {
                let _ = window.close();
            }
        }
    });
}

pub fn launch(app: &AppHandle, service: Service, link: BrowserLink) {
    after_callback(app, move |app| {
        let Some(window) = app.get_window("shell") else {
            return;
        };
        if !window.is_visible().unwrap_or(false) || window.is_minimized().unwrap_or(true) {
            return;
        }
        let hwnd = window
            .hwnd()
            .map_or(std::ptr::null_mut(), |handle| handle.0);
        let opened = link.open_with(|url| {
            let wide: Vec<_> = url.encode_utf16().chain([0]).collect();
            // ShellExecute uses Windows' registered handler for this URL scheme.
            let result = unsafe {
                ShellExecuteW(
                    hwnd,
                    windows_sys::core::w!("open"),
                    wide.as_ptr(),
                    null(),
                    null(),
                    SW_SHOWNORMAL,
                )
            };
            let code = result as isize;
            if code > 32 {
                Ok(())
            } else {
                Err(code)
            }
        });
        if let Err(code) = opened {
            eprintln!(
                "Could not open a link from {} (Windows code {code}).",
                service.spec().name
            );
            unsafe {
                MessageBoxW(
                    hwnd,
                    windows_sys::core::w!("Couldn't open your default browser. Try the link again or check your Windows default apps."),
                    windows_sys::core::w!("Messaging"),
                    MB_ICONWARNING,
                );
            }
        }
    });
}
