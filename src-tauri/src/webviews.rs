// Child creation, visibility and focus adapted from Cloister's src-tauri/src/runtime/webviews.rs.
// Bounds placement is adapted from its src-tauri/src/platform/mod.rs.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::async_runtime::Mutex;
use tauri::webview::{NewWindowFeatures, NewWindowResponse, WebviewBuilder};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Rect, State, Webview, WebviewUrl};
use url::Url;

use crate::activation::{Activation, ActivationResult};
use crate::services::{Service, ServiceSpec};

static NEXT_POPUP: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
pub struct ServiceViews {
    opening: Mutex<()>,
    session: Mutex<Session>,
}

#[derive(Default)]
struct Session {
    activation: Activation,
    bounds: Option<Rect>,
    creating: Option<Service>,
}

#[derive(Deserialize)]
pub struct ContentBounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl ContentBounds {
    fn into_rect(self) -> Result<Rect, String> {
        if ![self.x, self.y, self.width, self.height]
            .into_iter()
            .all(f64::is_finite)
            || self.x < 0.0
            || self.y < 0.0
            || self.width <= 0.0
            || self.height <= 0.0
        {
            return Err("The content area has invalid bounds.".into());
        }

        Ok(Rect {
            position: LogicalPosition::new(self.x, self.y).into(),
            size: LogicalSize::new(self.width, self.height).into(),
        })
    }
}

// Creating a WebView2 child from a synchronous command can deadlock on Windows.
#[tauri::command]
pub async fn activate_service(
    shell: Webview,
    views: State<'_, ServiceViews>,
    service_id: Service,
    request_id: u64,
    bounds: ContentBounds,
) -> Result<ActivationResult, String> {
    let fallback_bounds = bounds.into_rect()?;
    let app = shell.app_handle();
    let (service, ready_view) = {
        let mut session = views.session.lock().await;
        if !session.activation.request(request_id) {
            return Ok(session.activation.current());
        }
        let service = service_id.spec();
        // Reuse loaded views without waiting for a different service to open.
        // Tauri registers a new child before ensure_loaded finishes hiding it.
        let ready = if session.creating != Some(service_id) {
            app.get_webview(service.label)
        } else {
            None
        };
        (service, ready)
    };

    let loaded = if let Some(view) = ready_view {
        Ok(view)
    } else {
        load_service(&shell, &views, service_id, &service).await
    };

    let mut session = views.session.lock().await;
    let bounds = session.bounds.unwrap_or(fallback_bounds);
    Ok(session
        .activation
        .finish(request_id, service_id, |previous| {
            let previous = service_view(app, previous);
            let result = loaded.and_then(|webview| {
                let previous_to_hide = previous
                    .as_ref()
                    .filter(|view| view.label() != webview.label());
                show_and_focus(&webview, previous_to_hide, bounds)
                    .map_err(|error| format!("Could not show {}. {error}", service.name))
            });
            if result.is_err() {
                restore_view(previous);
            }
            result
        }))
}

pub fn preload(app: &AppHandle, chats: Vec<Service>) {
    let Some(shell) = app.get_webview("shell") else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let views = app.state::<ServiceViews>();
        for chat in chats {
            let spec = chat.spec();
            if load_service(&shell, &views, chat, &spec).await.is_err() {
                eprintln!("Could not preload {}. Select it to try again.", spec.name);
            }
        }
    });
}

async fn load_service(
    shell: &Webview,
    views: &ServiceViews,
    service_id: Service,
    service: &ServiceSpec,
) -> Result<Webview, String> {
    let _opening = views.opening.lock().await;
    views.session.lock().await.creating = Some(service_id);
    let loaded = ensure_loaded(shell, service_id, service);
    views.session.lock().await.creating = None;
    loaded
}

fn service_view(app: &AppHandle, service: Option<Service>) -> Option<Webview> {
    service
        .map(Service::spec)
        .and_then(|spec| app.get_webview(spec.label))
}

fn restore_view(view: Option<Webview>) {
    if let Some(view) = view {
        let _ = view.show();
        let _ = view.set_focus();
    }
}

fn ensure_loaded(
    shell: &Webview,
    service_id: Service,
    service: &ServiceSpec,
) -> Result<Webview, String> {
    let app = shell.app_handle();
    if let Some(existing) = app.get_webview(service.label) {
        return Ok(existing);
    }

    let data_directory = app
        .path()
        .app_local_data_dir()
        .map_err(|error| format!("Could not locate local app data. {error}"))?
        .join(service.profile_path());
    std::fs::create_dir_all(&data_directory)
        .map_err(|error| format!("Could not create the {} profile. {error}", service.name))?;

    let url = service
        .url
        .parse()
        .map_err(|error| format!("Could not parse the {} URL. {error}", service.name))?;
    let builder = WebviewBuilder::new(service.label, WebviewUrl::External(url))
        .data_directory(data_directory.clone())
        .focused(false)
        .devtools(false);

    let builder = if service_id.is_work_chat() {
        let builder = builder
            .on_navigation(work_navigation)
            .on_new_window(work_popup_handler(app.clone(), service_id, data_directory));
        if service_id == Service::Teams {
            builder
                .on_document_title_changed(crate::unread::title_handler(service_id))
                .on_page_load(|view, load| {
                    if !crate::unread::is_teams_chat_page(load.url()) {
                        crate::unread::clear(&view, Service::Teams);
                    }
                })
        } else {
            builder
        }
    } else if service_id.is_chat() {
        builder.on_document_title_changed(crate::unread::title_handler(service_id))
    } else {
        // Classroom and its identity providers run in the same profile, using
        // ordinary HTTPS navigation and the default WebView2 user agent.
        let app = app.clone();
        let label = service.label;
        builder
            .on_navigation(classroom_navigation)
            .on_new_window(move |url, _| {
                if classroom_navigation(&url) {
                    if let Some(view) = app.get_webview(label) {
                        let _ = view.navigate(url);
                    }
                }
                NewWindowResponse::Deny
            })
    };

    // Child builders start visible. Keep the new child outside the client area until it is hidden.
    let webview = shell
        .window()
        .add_child(
            builder,
            LogicalPosition::new(-1.0, -1.0),
            LogicalSize::new(1.0, 1.0),
        )
        .map_err(|error| format!("Could not open {}. {error}", service.name))?;
    if let Err(error) = webview.hide() {
        let _ = webview.close();
        return Err(format!("Could not prepare {}. {error}", service.name));
    }
    if service_id.is_chat() {
        crate::notifications::attach(&webview, service_id);
    }
    if service_id.is_work_chat() || !service_id.is_chat() {
        restrict_remote(&webview, service_id.is_work_chat(), false);
    }
    Ok(webview)
}

fn classroom_navigation(url: &Url) -> bool {
    url.scheme() == "https"
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
}

fn work_navigation(url: &Url) -> bool {
    url.as_str() == "about:blank"
        || (classroom_navigation(url)
            && !url
                .host_str()
                .is_some_and(|host| host == "localhost" || host.ends_with(".localhost")))
}

fn work_popup_handler(
    app: AppHandle,
    service: Service,
    profile: PathBuf,
) -> impl Fn(Url, NewWindowFeatures) -> NewWindowResponse<tauri::Wry> + Send + 'static {
    move |url, features| {
        if !work_navigation(&url) {
            return NewWindowResponse::Deny;
        }
        match open_work_popup(&app, service, &profile, features) {
            Ok(Some(window)) => NewWindowResponse::Create { window },
            Ok(None) => NewWindowResponse::Deny,
            Err(_) => {
                eprintln!("Could not open the {} web popup.", service.spec().name);
                NewWindowResponse::Deny
            }
        }
    }
}

fn open_work_popup(
    app: &AppHandle,
    service: Service,
    profile: &Path,
    features: NewWindowFeatures,
) -> tauri::Result<Option<tauri::WebviewWindow>> {
    let Some(owner) = app.get_webview_window("shell") else {
        return Ok(None);
    };
    if !owner.is_visible()? || owner.is_minimized()? {
        return Ok(None);
    }

    let spec = service.spec();
    let sequence = NEXT_POPUP.fetch_add(1, Ordering::Relaxed);
    let label = format!("{}-popup-{sequence}", spec.label);
    let window = tauri::WebviewWindowBuilder::new(
        app,
        label,
        WebviewUrl::External(Url::parse("about:blank").expect("valid empty popup URL")),
    )
    .title(spec.name)
    .inner_size(850.0, 680.0)
    .parent(&owner)?
    // On Windows this carries the opener's WebView2 environment into the popup.
    .window_features(features)
    .data_directory(profile.to_path_buf())
    .devtools(false)
    .on_navigation(work_navigation)
    .on_new_window(work_popup_handler(
        app.clone(),
        service,
        profile.to_path_buf(),
    ))
    .build()?;

    restrict_remote(window.as_ref(), true, true);
    Ok(Some(window))
}

fn restrict_remote(_webview: &Webview, _block_external_schemes: bool, _popup: bool) {
    #[cfg(windows)]
    {
        use webview2_com::{
            LaunchingExternalUriSchemeEventHandler,
            Microsoft::Web::WebView2::Win32::ICoreWebView2_18, WindowCloseRequestedEventHandler,
        };
        use windows::core::Interface;

        let app = _webview.app_handle().clone();
        let label = _webview.label().to_owned();
        let _ = _webview.with_webview(move |platform| unsafe {
            let Ok(view) = platform.controller().CoreWebView2() else {
                return;
            };
            if let Ok(settings) = view.Settings() {
                let _ = settings.SetIsWebMessageEnabled(false);
            }
            if _block_external_schemes {
                if let Ok(core) = view.cast::<ICoreWebView2_18>() {
                    let _ = core.add_LaunchingExternalUriScheme(
                        &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| {
                            if let Some(args) = args {
                                args.SetCancel(true)?;
                            }
                            Ok(())
                        })),
                        &mut 0,
                    );
                }
            }
            if _popup {
                let _ = view.add_WindowCloseRequested(
                    &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                        if let Some(window) = app.get_webview_window(&label) {
                            let _ = window.close();
                        }
                        Ok(())
                    })),
                    &mut 0,
                );
            }
        });
    }
}

fn show_and_focus(
    webview: &Webview,
    previous: Option<&Webview>,
    bounds: Rect,
) -> tauri::Result<()> {
    webview.set_bounds(bounds)?;
    if let Some(previous) = previous {
        previous.hide()?;
    }
    if let Err(error) = webview.show().and_then(|()| webview.set_focus()) {
        let _ = webview.hide();
        return Err(error);
    }
    Ok(())
}

#[tauri::command]
pub async fn set_content_bounds(
    app: AppHandle,
    views: State<'_, ServiceViews>,
    bounds: ContentBounds,
) -> Result<(), String> {
    let mut session = views.session.lock().await;
    let bounds = bounds.into_rect()?;
    session.bounds = Some(bounds);
    if let Some(webview) = service_view(&app, session.activation.active) {
        webview
            .set_bounds(bounds)
            .map_err(|error| format!("Could not position the active service. {error}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classroom_allows_https_identity_redirects_without_external_protocols() {
        for address in [
            "https://classroom.google.com/",
            "https://accounts.google.com/v3/signin/identifier",
            "https://identity.example.test/saml/sign-in",
        ] {
            assert!(classroom_navigation(&Url::parse(address).unwrap()));
        }
        for address in [
            "http://identity.example.test/sign-in",
            "https://user:password@example.test/",
            "mailto:someone@example.test",
            "microsoft-edge:https://example.test/",
            "file:///C:/index.html",
        ] {
            assert!(!classroom_navigation(&Url::parse(address).unwrap()));
        }
    }

    #[test]
    fn work_chat_navigation_keeps_web_sign_in_and_blocks_external_app_launches() {
        for address in [
            "https://app.slack.com/client",
            "https://slack.com/signin",
            "https://teams.microsoft.com/",
            "https://teams.cloud.microsoft/v2/",
            "https://login.microsoftonline.com/organizations/oauth2/v2.0/authorize",
            "https://identity.example.test/saml/sign-in",
            "about:blank",
        ] {
            assert!(work_navigation(&Url::parse(address).unwrap()), "{address}");
        }
        for address in [
            "slack://open",
            "msteams://teams.microsoft.com/",
            "ms-teams:launch",
            "microsoft-edge:https://teams.microsoft.com/",
            "mailto:user@example.test",
            "https://tauri.localhost/",
            "http://example.test/",
        ] {
            assert!(!work_navigation(&Url::parse(address).unwrap()), "{address}");
        }
    }
}
