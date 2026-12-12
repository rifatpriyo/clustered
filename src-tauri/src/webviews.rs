// Service webview creation, visibility, focus and bounds placement.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tauri::async_runtime::Mutex;
use tauri::webview::{NewWindowFeatures, NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Rect, State, Webview, WebviewUrl};
use url::Url;

use crate::activation::{Activation, ActivationResult, Overlay};
use crate::services::{Service, ServiceSpec};
use crate::trace::link_trace;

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
    bounds_revision: u64,
    creating: Option<Service>,
}

impl Session {
    fn update_bounds(&mut self, measurement: ContentBounds) -> Result<Rect, String> {
        let rect = measurement.to_rect()?;
        if measurement.revision >= self.bounds_revision {
            self.bounds_revision = measurement.revision;
            self.bounds = Some(rect);
        }
        Ok(self.bounds.unwrap_or(rect))
    }
}

#[derive(Deserialize)]
pub struct ContentBounds {
    revision: u64,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl ContentBounds {
    fn to_rect(&self) -> Result<Rect, String> {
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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ShellService {
    id: Service,
    name: &'static str,
    supports_preferences: bool,
}

#[derive(Serialize)]
pub struct ShellState {
    selection: ActivationResult,
    services: [ShellService; Service::ALL.len()],
}

#[tauri::command]
pub async fn shell_state(views: State<'_, ServiceViews>) -> Result<ShellState, String> {
    let session = views.session.lock().await;
    Ok(ShellState {
        selection: session.activation.current(),
        services: Service::ALL.map(|id| ShellService {
            id,
            name: id.spec().name,
            supports_preferences: id.supports_preferences(),
        }),
    })
}

/// Whether a service's page already exists, opened before or preloaded. One
/// that is still being created does not count: the shell shows it as loading.
#[tauri::command]
pub async fn is_service_loaded(
    app: AppHandle,
    views: State<'_, ServiceViews>,
    service_id: Service,
) -> Result<bool, String> {
    let session = views.session.lock().await;
    Ok(session.creating != Some(service_id) && app.get_webview(service_id.spec().label).is_some())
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
    let app = shell.app_handle();
    let (service, ready_view, measured_bounds) = {
        let mut session = views.session.lock().await;
        let bounds = session.update_bounds(bounds)?;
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
        (service, ready, bounds)
    };

    let loaded = if let Some(view) = ready_view {
        Ok(view)
    } else {
        load_service(&shell, &views, service_id, &service).await
    };

    let mut session = views.session.lock().await;
    let bounds = session.bounds.unwrap_or(measured_bounds);
    let overlay_open = session.activation.overlay.is_some();
    let result = session
        .activation
        .finish(request_id, service_id, |previous| {
            let previous = service_view(app, previous);
            let result = loaded.and_then(|webview| {
                let previous_to_hide = previous
                    .as_ref()
                    .filter(|view| !overlay_open && view.label() != webview.label());
                show_view(&webview, previous_to_hide, bounds)
                    .map_err(|error| format!("Could not show {}. {error}", service.name))
            });
            if result.is_ok() {
                set_caption(&shell, Some(service.name));
            } else if !overlay_open {
                if let Some(view) = previous {
                    let _ = view.show();
                    let _ = focus_if_foreground(&view);
                }
            }
            result
        });
    drop(session);
    see_visible(app).await;
    Ok(result)
}

/// Clears the alert mark of the service on screen, if someone can see it:
/// oriole is the active window and no pane covers the service.
pub async fn see_visible(app: &AppHandle) {
    let visible = {
        let views = app.state::<ServiceViews>();
        let session = views.session.lock().await;
        session.activation.visible()
    };
    if let Some(service) = visible.filter(|_| crate::focus::window_active(app)) {
        crate::unread::seen(app, service);
    }
}

#[tauri::command]
pub async fn set_settings_open(
    shell: Webview,
    views: State<'_, ServiceViews>,
    request_id: u64,
    open: bool,
    bounds: ContentBounds,
) -> Result<ActivationResult, String> {
    set_overlay(shell, &views, Overlay::Settings, request_id, open, bounds).await
}

#[tauri::command]
pub async fn set_downloads_open(
    shell: Webview,
    views: State<'_, ServiceViews>,
    request_id: u64,
    open: bool,
    bounds: ContentBounds,
) -> Result<ActivationResult, String> {
    set_overlay(shell, &views, Overlay::Downloads, request_id, open, bounds).await
}

async fn set_overlay(
    shell: Webview,
    views: &ServiceViews,
    overlay: Overlay,
    request_id: u64,
    open: bool,
    bounds: ContentBounds,
) -> Result<ActivationResult, String> {
    let mut session = views.session.lock().await;
    let bounds = session.update_bounds(bounds)?;
    let result = session
        .activation
        .set_overlay(request_id, overlay, open, |active, target| {
            if let Some(view) = service_view(shell.app_handle(), active) {
                if target.is_some() {
                    view.hide()
                } else {
                    show_view(&view, None, bounds)
                }
                .map_err(|error| format!("Could not change the view. {error}"))?;
            }
            if target.is_some() {
                let _ = focus_if_foreground(&shell);
            }
            set_caption(
                &shell,
                match target {
                    Some(Overlay::Settings) => Some("Settings"),
                    Some(Overlay::Downloads) => Some("Downloads"),
                    None => active.map(|id| id.spec().name),
                },
            );
            Ok(())
        });
    drop(session);
    // Closing a pane shows the service behind it again.
    see_visible(shell.app_handle()).await;
    Ok(result)
}

fn set_caption(shell: &Webview, pane: Option<&str>) {
    let title = crate::brand::caption(crate::brand::name(shell), pane);
    if let Err(error) = shell.window().set_title(&title) {
        eprintln!("Could not update the window title. {error}");
    }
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

fn focus_if_foreground(view: &Webview) -> tauri::Result<()> {
    let view = view.clone();
    let window = view.window();
    // Check on the UI thread when the focus operation runs. The user may have
    // closed to the tray while the service was still opening.
    window.clone().run_on_main_thread(move || {
        if window.is_visible().unwrap_or(false)
            && !window.is_minimized().unwrap_or(true)
            && window.is_focused().unwrap_or(false)
        {
            let _ = view.set_focus();
        }
    })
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
    #[cfg(windows)]
    let popup_requests = crate::links::windows::PopupRequests::default();
    let builder = WebviewBuilder::new(service.label, WebviewUrl::External(url))
        .data_directory(data_directory.clone())
        .focused(false)
        .devtools(cfg!(debug_assertions))
        .initialization_script(crate::focus::SCRIPT)
        .on_page_load(move |view, load| {
            if load.event() == PageLoadEvent::Finished {
                let active = crate::focus::window_active(view.app_handle());
                crate::focus::sync(&view, active);
            }
            if service_id.uses_profile_popups()
                && service_id != Service::Slack
                && ((service_id == Service::Teams
                    && !crate::unread::is_teams_chat_page(load.url()))
                    || (service_id.has_contextual_signals()
                        && load.event() == PageLoadEvent::Started))
            {
                crate::unread::clear(&view, service_id);
            }
        })
        .on_download(crate::downloads::handler(app.clone(), service_id))
        .on_new_window(service_popup_handler(
            app.clone(),
            service_id,
            data_directory,
            service.label.to_owned(),
            #[cfg(windows)]
            popup_requests.clone(),
        ));

    let builder = if service_id.uses_profile_popups() {
        let builder =
            builder.on_navigation(traced_navigation(service.label.to_owned(), work_navigation));
        builder.on_document_title_changed(crate::unread::title_handler(service_id))
    } else if service_id.supports_preferences() {
        builder.on_document_title_changed(crate::unread::title_handler(service_id))
    } else {
        // Classroom and its identity providers run in the same profile, using
        // ordinary HTTPS navigation and the default WebView2 user agent.
        builder
            .on_document_title_changed(crate::unread::title_handler(service_id))
            .on_navigation(traced_navigation(
                service.label.to_owned(),
                classroom_navigation,
            ))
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
    if service_id.supports_preferences() {
        crate::notifications::attach(&webview, service_id);
    }
    restrict_remote(&webview, service_id.uses_profile_popups(), false);
    #[cfg(windows)]
    crate::links::windows::attach(&webview, service_id, popup_requests, None);
    #[cfg(windows)]
    if service_id.has_contextual_signals() {
        crate::unread::clear_on_source_change(&webview, service_id);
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

/// Popups may also open the service's own blob: files, such as a document
/// WhatsApp decrypted in the page. Main views keep their stricter rules.
fn popup_navigation_allows(service: Service, url: &Url) -> bool {
    work_navigation(url) || crate::links::service_blob(service, url)
}

/// Wraps a navigation rule so each decision appears in the link trace.
fn traced_navigation(
    label: String,
    allow: impl Fn(&Url) -> bool + Send + 'static,
) -> impl Fn(&Url) -> bool + Send + 'static {
    move |url| {
        let allowed = allow(url);
        link_trace!(
            "{label} navigate {} -> {}",
            crate::trace::shown(url.as_str()),
            if allowed { "allow" } else { "block" }
        );
        allowed
    }
}

/// Runs an action on the main thread after the current WebView2 callback has
/// returned. Closing a window from inside its own event handler is unsafe.
pub(crate) fn after_callback(app: &AppHandle, action: impl FnOnce(&AppHandle) + Send + 'static) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || action(&handle));
    });
}

/// How long a hidden popup may wait for a document or a download. WhatsApp
/// fetches and decrypts a file before it gives the window a URL, which can
/// take well over ten seconds for a large file.
const POPUP_TIMEOUT: Duration = Duration::from_secs(60);

/// How a new service popup starts.
enum PopupStart {
    /// Shown at once.
    Visible,
    /// Hidden until its first destination is known (see links::windows).
    #[cfg(windows)]
    Pending(crate::links::PendingPopup),
    /// A window opened to a file. Hidden until it shows a document, and
    /// closed by the download handler if it turns into a download instead.
    #[cfg(windows)]
    File,
}

fn service_popup_handler(
    app: AppHandle,
    service: Service,
    profile: PathBuf,
    source_label: String,
    #[cfg(windows)] requests: crate::links::windows::PopupRequests,
) -> impl Fn(Url, NewWindowFeatures) -> NewWindowResponse<tauri::Wry> + Send + 'static {
    move |url, features| {
        let source_view = app.get_webview(&source_label);
        #[cfg(windows)]
        let request = requests.take(&url);
        #[cfg(windows)]
        let source = request
            .as_ref()
            .and_then(|data| data.source.clone())
            .or_else(|| source_view.as_ref().and_then(|view| view.url().ok()));
        #[cfg(windows)]
        let user = request.as_ref().is_some_and(|data| data.user);
        #[cfg(not(windows))]
        let (source, user): (Option<Url>, bool) = (None, false);
        let source_text = crate::trace::shown_opt(source.as_ref());
        let decide = |decision: &str, branch: &str| {
            link_trace!(
                "{source_label} new-window url={} source={source_text} user={user} -> {decision} ({branch})",
                crate::trace::shown(url.as_str())
            );
        };
        #[cfg(windows)]
        let (start, user_popup) = {
            use crate::links::{authentication_page, can_open_outside, BrowserLink, PendingPopup};

            let raw = request
                .as_ref()
                .map_or(url.as_str(), |data| data.raw.as_str());
            if let Some(link) = BrowserLink::from_activation(service, source.as_ref(), raw, user) {
                decide("browser launch", "BrowserLink");
                crate::links::windows::launch(&app, service, link);
                return NewWindowResponse::Deny;
            }

            // Attachment links and the service's own blob: files open a window
            // first. Every service gets one for a deliberate click.
            if user
                && source
                    .as_ref()
                    .is_some_and(|source| crate::links::file_destination(service, source, &url))
            {
                return create_popup(
                    &app,
                    service,
                    &profile,
                    features,
                    PopupStart::File,
                    &decide,
                    "file window",
                );
            }

            if url.as_str() == "about:blank" {
                let Some(source) = source.filter(|source| {
                    (user && can_open_outside(service, source))
                        || (service.uses_profile_popups() && authentication_page(service, source))
                }) else {
                    decide("Deny", "about:blank without trusted source");
                    return NewWindowResponse::Deny;
                };
                (
                    PopupStart::Pending(PendingPopup {
                        source,
                        initiated_by_user: user,
                    }),
                    user,
                )
            } else {
                if source
                    .as_ref()
                    .is_some_and(|source| can_open_outside(service, source))
                    && !crate::links::internal_destination(service, &url)
                {
                    decide("Deny", "not internal and not a browser link");
                    return NewWindowResponse::Deny;
                }
                (PopupStart::Visible, user)
            }
        };
        #[cfg(not(windows))]
        let (start, user_popup) = (PopupStart::Visible, false);

        let deferred = !matches!(start, PopupStart::Visible);
        if !service.uses_profile_popups() && !deferred {
            let within_service = user_popup && crate::links::service_document(service, &url);
            if classroom_navigation(&url) && (within_service || service == Service::Classroom) {
                decide(
                    "Deny + navigate opener",
                    "non-profile service, same-service page",
                );
                if let Some(view) = source_view {
                    let _ = view.navigate(url);
                }
            } else {
                decide("Deny", "non-profile service");
            }
            return NewWindowResponse::Deny;
        }
        if !work_navigation(&url) {
            decide("Deny", "work_navigation rejected");
            return NewWindowResponse::Deny;
        }
        let branch = if deferred {
            "hidden pending popup"
        } else {
            "profile popup"
        };
        create_popup(&app, service, &profile, features, start, &decide, branch)
    }
}

fn create_popup(
    app: &AppHandle,
    service: Service,
    profile: &Path,
    features: NewWindowFeatures,
    start: PopupStart,
    decide: &dyn Fn(&str, &str),
    branch: &str,
) -> NewWindowResponse<tauri::Wry> {
    match open_service_popup(app, service, profile, features, start) {
        Ok(Some(window)) => {
            decide(&format!("Create {}", window.label()), branch);
            NewWindowResponse::Create { window }
        }
        Ok(None) => {
            decide("Deny", "shell hidden or minimized");
            NewWindowResponse::Deny
        }
        Err(_) => {
            decide("Deny", "popup build failed");
            eprintln!("Could not open the {} web popup.", service.spec().name);
            NewWindowResponse::Deny
        }
    }
}

fn open_service_popup(
    app: &AppHandle,
    service: Service,
    profile: &Path,
    features: NewWindowFeatures,
    start: PopupStart,
) -> tauri::Result<Option<tauri::WebviewWindow>> {
    // The shell already contains child webviews when a service requests a popup.
    // Tauri's single-webview window lookup therefore cannot resolve its owner.
    let Some(owner) = app.get_window("shell") else {
        return Ok(None);
    };
    if !owner.is_visible()? || owner.is_minimized()? {
        return Ok(None);
    }

    let spec = service.spec();
    let sequence = NEXT_POPUP.fetch_add(1, Ordering::Relaxed);
    let label = format!("{}-popup-{sequence}", spec.label);
    #[cfg(windows)]
    let requests = crate::links::windows::PopupRequests::default();
    let visible = matches!(start, PopupStart::Visible);
    let builder = tauri::WebviewWindowBuilder::new(
        app,
        &label,
        WebviewUrl::External(Url::parse("about:blank").expect("valid empty popup URL")),
    )
    .title(spec.name)
    .inner_size(850.0, 680.0)
    .visible(visible)
    .focused(visible);
    #[cfg(windows)]
    let builder = builder.owner_raw(owner.hwnd()?);
    #[cfg(not(windows))]
    let builder = if let Some(owner) = app.get_webview_window("shell") {
        builder.parent(&owner)?
    } else {
        builder
    };
    // On Windows this carries the opener's WebView2 environment into the popup.
    let window = builder
        .window_features(features)
        .data_directory(profile.to_path_buf())
        .devtools(cfg!(debug_assertions))
        .on_navigation(traced_navigation(label.clone(), move |url: &Url| {
            popup_navigation_allows(service, url)
        }))
        .on_page_load(|window, load| {
            let finished = load.event() == PageLoadEvent::Finished;
            link_trace!(
                "{} page {} {}",
                window.label(),
                if finished { "finished" } else { "started" },
                crate::trace::shown(load.url().as_str())
            );
            // A hidden popup is shown once it displays a document. One that
            // turned into a download stays blank, and the download handler
            // closes it when the file is saved.
            if finished && load.url().as_str() != "about:blank" {
                let label = window.label().to_owned();
                after_callback(window.app_handle(), move |app| {
                    let Some(window) = app.get_webview_window(&label) else {
                        return;
                    };
                    if !window.is_visible().unwrap_or(true)
                        && !crate::downloads::popup_busy(app, &label)
                    {
                        link_trace!("{label} shows a document -> show popup");
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                });
            }
        })
        .on_download(crate::downloads::handler(app.clone(), service))
        .on_new_window(service_popup_handler(
            app.clone(),
            service,
            profile.to_path_buf(),
            label.clone(),
            #[cfg(windows)]
            requests.clone(),
        ))
        .build()?;

    restrict_remote(window.as_ref(), true, true);
    #[cfg(windows)]
    crate::links::windows::attach(
        window.as_ref(),
        service,
        requests,
        match start {
            PopupStart::Pending(intent) => Some(intent),
            _ => None,
        },
    );
    if !visible {
        close_when_unused(app, label);
    }
    Ok(Some(window))
}

/// Closes a hidden popup that neither showed a document nor started a
/// download in time. A popup that is still saving a file is left alone.
fn close_when_unused(app: &AppHandle, label: String) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(POPUP_TIMEOUT);
        after_callback(&app, move |app| {
            let Some(window) = app.get_webview_window(&label) else {
                return;
            };
            if !window.is_visible().unwrap_or(false) && !crate::downloads::popup_busy(app, &label) {
                link_trace!("{label} hidden popup unused after {POPUP_TIMEOUT:?} -> close");
                let _ = window.close();
            }
        });
    });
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
                        // A window opened only to fetch a file asks to close as
                        // soon as its download starts. Closing it then destroys
                        // the WebView2 that reports the download's completion,
                        // so the download handler closes it once the file is saved.
                        if crate::downloads::popup_busy(&app, &label) {
                            link_trace!("{label} close requested while saving -> keep");
                            return Ok(());
                        }
                        link_trace!("{label} close requested -> close");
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

fn show_view(webview: &Webview, previous: Option<&Webview>, bounds: Rect) -> tauri::Result<()> {
    webview.set_bounds(bounds)?;
    if let Some(previous) = previous {
        previous.hide()?;
    }
    if let Err(error) = webview.show().and_then(|()| focus_if_foreground(webview)) {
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
    let bounds = session.update_bounds(bounds)?;
    if let Some(webview) = service_view(&app, session.activation.active)
        .filter(|_| session.activation.overlay.is_none())
    {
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
    fn profile_popup_navigation_keeps_web_sign_in_and_blocks_external_app_launches() {
        for address in [
            "https://app.slack.com/client",
            "https://slack.com/signin",
            "https://teams.microsoft.com/",
            "https://teams.cloud.microsoft/v2/",
            "https://login.microsoftonline.com/organizations/oauth2/v2.0/authorize",
            "https://www.facebook.com/messages/",
            "https://www.facebook.com/login/",
            "https://www.facebook.com/checkpoint/",
            "https://mail.google.com/",
            "https://accounts.google.com/AccountChooser",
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

    #[test]
    fn popups_may_open_their_services_blob_files_and_nothing_riskier() {
        let allows =
            |service, raw: &str| popup_navigation_allows(service, &Url::parse(raw).unwrap());
        assert!(allows(
            Service::WhatsApp,
            "blob:https://web.whatsapp.com/1b2c3d4e-0000-4000-8000-000000000000"
        ));
        assert!(allows(
            Service::Discord,
            "https://cdn.discordapp.com/attachments/1/2/a.pdf"
        ));
        assert!(allows(Service::WhatsApp, "about:blank"));
        for (service, raw) in [
            (Service::Discord, "blob:https://web.whatsapp.com/1b2c3d4e"),
            (Service::WhatsApp, "blob:https://example.com/1b2c3d4e"),
            (Service::WhatsApp, "blob:null/1b2c3d4e"),
            (Service::WhatsApp, "http://localhost:1420/"),
            (Service::WhatsApp, "https://tauri.localhost/"),
            (Service::WhatsApp, "https://user:pass@web.whatsapp.com/"),
            (Service::WhatsApp, "whatsapp://send?phone=1"),
            (Service::WhatsApp, "file:///C:/Users/"),
            (Service::WhatsApp, "data:text/html,hi"),
        ] {
            assert!(!allows(service, raw), "{service:?} {raw}");
        }
    }
}
