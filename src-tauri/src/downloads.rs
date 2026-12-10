// In-app download handling for service webviews and their popup windows.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tauri::{webview::DownloadEvent, AppHandle, Emitter, EventTarget, Manager, State, Webview};
use tauri_plugin_opener::OpenerExt;
use url::Url;

use crate::services::Service;
use crate::trace::link_trace;

const EVENT: &str = "downloads-changed";
const HISTORY_FILE: &str = "downloads.json";
const HISTORY_LIMIT: usize = 200;
const NAME_LIMIT: usize = 180;
const URL_LIMIT: usize = 2048;

/// Files that run code when opened. These are only ever revealed in their folder.
const EXECUTABLE_EXTENSIONS: &[&str] = &[
    "exe",
    "msi",
    "bat",
    "cmd",
    "ps1",
    "vbs",
    "scr",
    "lnk", // requested
    "com",
    "pif",
    "cpl",
    "msc",
    "msp",
    "hta",
    "jar",
    "js",
    "jse",
    "vbe",
    "wsf",
    "wsh",
    "psm1",
    "reg",
    "scf",
    "url",
    "appref-ms",
    "appx",
    "appxbundle",
    "msix",
    "msixbundle",
    "appinstaller",
];

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadState {
    Saving,
    Done,
    Failed,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    id: String,
    service_id: Service,
    file_name: String,
    path: PathBuf,
    url: String,
    state: DownloadState,
    started_at: u64,
    finished_at: Option<u64>,
    /// Set from the file extension. Open reveals these instead of running them.
    #[serde(default)]
    opens_in_folder: bool,
}

#[derive(Default)]
pub struct Downloads {
    history: Mutex<History>,
    /// Blank popups that turned into downloads, with the number still saving.
    popups: Mutex<HashMap<String, usize>>,
}

#[derive(Default)]
struct History {
    /// Oldest first.
    entries: Vec<Download>,
    file: Option<PathBuf>,
}

impl Downloads {
    fn lock(&self) -> MutexGuard<'_, History> {
        self.history
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn popups(&self) -> MutexGuard<'_, HashMap<String, usize>> {
        self.popups
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn popup_started(&self, label: &str) {
        *self.popups().entry(label.to_owned()).or_default() += 1;
    }

    /// Returns true when the popup has no other download still saving.
    fn popup_stopped(&self, label: &str) -> Option<bool> {
        let mut popups = self.popups();
        let count = popups.get_mut(label)?;
        *count = count.saturating_sub(1);
        let idle = *count == 0;
        if idle {
            popups.remove(label);
        }
        Some(idle)
    }
}

/// True while a popup that turned into a download is still saving it.
pub fn popup_busy(app: &AppHandle, label: &str) -> bool {
    app.state::<Downloads>().popups().contains_key(label)
}

/// A popup window that never showed a page: it opened only to fetch a file.
fn blank_popup(webview: &Webview) -> bool {
    webview.label().contains("-popup-")
        && webview.url().is_ok_and(|url| url.as_str() == "about:blank")
}

fn hide_popup(app: &AppHandle, label: &str) {
    let label = label.to_owned();
    crate::webviews::after_callback(app, move |app| {
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.hide();
        }
    });
}

/// Closes the popup once its downloads have finished. Closing it earlier
/// could cancel the download in WebView2.
fn close_popup(app: &AppHandle, label: &str) {
    let label = label.to_owned();
    crate::webviews::after_callback(app, move |app| {
        if let Some(window) = app.get_webview_window(&label) {
            link_trace!("{label} download done -> close blank popup");
            let _ = window.close();
        }
    });
}

impl History {
    fn newest_first(&self) -> Vec<Download> {
        self.entries.iter().rev().cloned().collect()
    }

    fn find(&self, id: &str) -> Result<&Download, String> {
        self.entries
            .iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| "That download is no longer in the list.".into())
    }

    fn reserved(&self, candidate: &Path) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.state == DownloadState::Saving && same_path(&entry.path, candidate))
    }

    fn trim(&mut self) {
        while self.entries.len() > HISTORY_LIMIT {
            let Some(index) = self
                .entries
                .iter()
                .position(|entry| entry.state != DownloadState::Saving)
            else {
                break;
            };
            self.entries.remove(index);
        }
    }

    fn persist(&self) {
        let Some(file) = &self.file else {
            return;
        };
        if let Err(error) = crate::settings::write(file, &self.entries) {
            eprintln!("Could not save the download history. {error}");
        }
    }

    /// Finds the entry a completion belongs to. A failed download has no path,
    /// so fall back to the oldest active download of the same URL.
    fn finishing(&self, service: Service, url: &str, path: Option<&Path>) -> Option<usize> {
        let saving = |entry: &&Download| entry.state == DownloadState::Saving;
        path.and_then(|path| {
            self.entries
                .iter()
                .position(|entry| saving(&entry) && same_path(&entry.path, path))
        })
        .or_else(|| {
            self.entries
                .iter()
                .position(|entry| saving(&entry) && entry.service_id == service && entry.url == url)
        })
        .or_else(|| {
            self.entries
                .iter()
                .position(|entry| saving(&entry) && entry.url == url)
        })
    }
}

/// Loads the saved history. Downloads that were still saving when the app
/// closed are marked done if their file exists and failed otherwise.
pub fn setup(app: &AppHandle) {
    let file = match app.path().app_data_dir() {
        Ok(directory) => directory.join(HISTORY_FILE),
        Err(error) => {
            eprintln!("Could not find the app data folder for download history. {error}");
            return;
        }
    };
    let mut entries: Vec<Download> = crate::settings::read(&file);
    let now = now();
    for entry in &mut entries {
        entry.opens_in_folder = opens_in_folder(&entry.path);
        if entry.state == DownloadState::Saving {
            entry.state = if entry.path.is_file() {
                DownloadState::Done
            } else {
                DownloadState::Failed
            };
            entry.finished_at = Some(now);
        }
    }
    let downloads = app.state::<Downloads>();
    let mut history = downloads.lock();
    history.entries = entries;
    history.file = Some(file);
    history.trim();
}

/// The download hook shared by service webviews and their popup windows.
pub fn handler(
    app: AppHandle,
    service: Service,
) -> impl Fn(Webview, DownloadEvent<'_>) -> bool + Send + Sync + 'static {
    move |webview, event| match event {
        DownloadEvent::Requested { url, destination } => {
            link_trace!(
                "{} download requested url={} suggested={} view_url={}",
                webview.label(),
                stored_url(&url),
                destination.display(),
                crate::trace::shown_opt(webview.url().ok().as_ref())
            );
            // A file window that turned into a download has nothing to show.
            let blank = blank_popup(&webview);
            if blank {
                app.state::<Downloads>().popup_started(webview.label());
                hide_popup(&app, webview.label());
            }
            match requested(&app, service, &url, destination) {
                Ok(()) => {
                    link_trace!(
                        "{} download saving to {}",
                        webview.label(),
                        destination.display()
                    );
                    if blank {
                        watch_for_file(
                            app.clone(),
                            webview.label().to_owned(),
                            destination.clone(),
                        );
                    }
                    true
                }
                Err(error) => {
                    eprintln!(
                        "Could not start a {} download. {error}",
                        service.spec().name
                    );
                    if blank
                        && app.state::<Downloads>().popup_stopped(webview.label()) == Some(true)
                    {
                        close_popup(&app, webview.label());
                    }
                    false
                }
            }
        }
        DownloadEvent::Finished { url, path, success } => {
            link_trace!(
                "{} download finished url={} path={} success={success}",
                webview.label(),
                stored_url(&url),
                path.as_deref()
                    .map_or_else(|| "-".into(), |path| path.display().to_string())
            );
            finished(&app, service, &url, path, success);
            if app.state::<Downloads>().popup_stopped(webview.label()) == Some(true) {
                close_popup(&app, webview.label());
            }
            true
        }
        _ => true,
    }
}

/// How long to watch for a file saved from a blank popup.
const FILE_WATCH_LIMIT: Duration = Duration::from_secs(6 * 60 * 60);

/// Chromium closes a popup that opened only to fetch a file and hands the
/// download to the page that opened it. WebView2 then never reports the
/// download's completion. Chromium writes the file under a temporary name and
/// moves it to its destination when it is complete, and the destination was
/// free when the download started, so its arrival marks the download done.
fn watch_for_file(app: AppHandle, label: String, path: PathBuf) {
    std::thread::spawn(move || {
        let started = Instant::now();
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let arrived = path.is_file();
            if !arrived && started.elapsed() < FILE_WATCH_LIMIT {
                if still_saving(&app, &path) {
                    continue;
                }
                return;
            }
            link_trace!(
                "{label} watched file {} -> {}",
                path.display(),
                if arrived { "arrived" } else { "gave up" }
            );
            settle(&app, &path, arrived);
            if app.state::<Downloads>().popup_stopped(&label) == Some(true) {
                close_popup(&app, &label);
            }
            return;
        }
    });
}

fn still_saving(app: &AppHandle, path: &Path) -> bool {
    app.state::<Downloads>()
        .lock()
        .entries
        .iter()
        .any(|entry| entry.state == DownloadState::Saving && same_path(&entry.path, path))
}

/// Marks the download saving to this path done or failed. Does nothing when
/// WebView2 already reported it.
fn settle(app: &AppHandle, path: &Path, success: bool) {
    let downloads = app.state::<Downloads>();
    let snapshot = {
        let mut history = downloads.lock();
        let Some(entry) = history
            .entries
            .iter_mut()
            .find(|entry| entry.state == DownloadState::Saving && same_path(&entry.path, path))
        else {
            return;
        };
        entry.state = if success {
            DownloadState::Done
        } else {
            DownloadState::Failed
        };
        entry.finished_at = Some(now());
        history.persist();
        history.newest_first()
    };
    publish(app, snapshot);
}

fn requested(
    app: &AppHandle,
    service: Service,
    url: &Url,
    destination: &mut PathBuf,
) -> Result<(), String> {
    let directory = download_directory(app)?;
    let suggested = destination
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.trim().is_empty())
        .or_else(|| name_from_url(url))
        .unwrap_or_default();
    let name = sanitize_file_name(&suggested);
    let name = undo_webview_numbering(&directory, &name);

    let downloads = app.state::<Downloads>();
    let snapshot = {
        let mut history = downloads.lock();
        let path = unique_path(&directory, &name, |candidate| {
            candidate.exists() || history.reserved(candidate)
        });
        *destination = path.clone();
        history.entries.push(Download {
            id: uuid::Uuid::new_v4().to_string(),
            service_id: service,
            file_name: display_name(&path),
            opens_in_folder: opens_in_folder(&path),
            path,
            url: stored_url(url),
            state: DownloadState::Saving,
            started_at: now(),
            finished_at: None,
        });
        history.trim();
        history.persist();
        history.newest_first()
    };
    publish(app, snapshot);
    Ok(())
}

fn finished(app: &AppHandle, service: Service, url: &Url, path: Option<PathBuf>, success: bool) {
    let downloads = app.state::<Downloads>();
    let snapshot = {
        let mut history = downloads.lock();
        let path = path.filter(|path| !path.as_os_str().is_empty());
        let Some(index) = history.finishing(service, &stored_url(url), path.as_deref()) else {
            return;
        };
        let entry = &mut history.entries[index];
        if let Some(path) = path {
            entry.file_name = display_name(&path);
            entry.opens_in_folder = opens_in_folder(&path);
            entry.path = path;
        }
        entry.state = if success {
            DownloadState::Done
        } else {
            DownloadState::Failed
        };
        entry.finished_at = Some(now());
        history.persist();
        history.newest_first()
    };
    publish(app, snapshot);
}

fn publish(app: &AppHandle, downloads: Vec<Download>) {
    if let Err(error) = app.emit_to(EventTarget::webview("shell"), EVENT, downloads) {
        eprintln!("Could not update the downloads list. {error}");
    }
}

fn change(app: &AppHandle, update: impl FnOnce(&mut Vec<Download>)) {
    let downloads = app.state::<Downloads>();
    let snapshot = {
        let mut history = downloads.lock();
        update(&mut history.entries);
        history.persist();
        history.newest_first()
    };
    publish(app, snapshot);
}

fn download_directory(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .download_dir()
        .or_else(|_| app.path().home_dir().map(|home| home.join("Downloads")))
        .map_err(|error| format!("Could not find the Downloads folder. {error}"))?;
    fs::create_dir_all(&directory)
        .map_err(|error| format!("Could not create the Downloads folder. {error}"))?;
    Ok(directory)
}

/// Looks up a finished file by id. The frontend never supplies a path.
fn saved_file(downloads: &Downloads, id: &str) -> Result<(PathBuf, bool), String> {
    let history = downloads.lock();
    let entry = history.find(id)?;
    match entry.state {
        DownloadState::Saving => return Err("This file is still downloading.".into()),
        DownloadState::Failed => return Err("This download failed.".into()),
        DownloadState::Done => {}
    }
    if !entry.path.is_file() {
        return Err(format!("{} was moved or deleted.", entry.file_name));
    }
    Ok((entry.path.clone(), opens_in_folder(&entry.path)))
}

#[tauri::command]
pub fn list_downloads(downloads: State<'_, Downloads>) -> Vec<Download> {
    downloads.lock().newest_first()
}

#[tauri::command]
pub fn open_download(
    app: AppHandle,
    downloads: State<'_, Downloads>,
    id: String,
) -> Result<(), String> {
    let (path, executable) = saved_file(&downloads, &id)?;
    let opener = app.opener();
    if executable {
        opener.reveal_item_in_dir(&path)
    } else {
        opener.open_path(path.to_string_lossy(), None::<&str>)
    }
    .map_err(|error| format!("Could not open the file. {error}"))
}

#[tauri::command]
pub fn reveal_download(
    app: AppHandle,
    downloads: State<'_, Downloads>,
    id: String,
) -> Result<(), String> {
    let (path, _) = saved_file(&downloads, &id)?;
    app.opener()
        .reveal_item_in_dir(&path)
        .map_err(|error| format!("Could not show the file in its folder. {error}"))
}

/// Removes the entry from the list. The file itself stays on disk.
#[tauri::command]
pub fn remove_download(app: AppHandle, id: String) {
    change(&app, |entries| entries.retain(|entry| entry.id != id));
}

#[tauri::command]
pub fn clear_finished_downloads(app: AppHandle) {
    change(&app, |entries| {
        entries.retain(|entry| entry.state == DownloadState::Saving)
    });
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_millis() as u64)
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "download".into())
}

fn same_path(left: &Path, right: &Path) -> bool {
    #[cfg(windows)]
    {
        left.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(&right.as_os_str().to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}

/// data: URLs can be megabytes long. Keep the media type only, and cap other URLs.
pub(crate) fn stored_url(url: &Url) -> String {
    let raw = url.as_str();
    if url.scheme() == "data" {
        let media = raw
            .split_once(',')
            .map_or(raw, |(header, _)| header)
            .chars()
            .take(128)
            .collect::<String>();
        return format!("{media},…");
    }
    raw.chars().take(URL_LIMIT).collect()
}

fn name_from_url(url: &Url) -> Option<String> {
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let segment = url
        .path_segments()?
        .rev()
        .find(|segment| !segment.is_empty())?;
    let decoded = percent_decode(segment);
    (!decoded.trim().is_empty()).then_some(decoded)
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = |offset: usize| (bytes.get(index + offset).copied()? as char).to_digit(16);
        if bytes[index] == b'%' {
            if let (Some(high), Some(low)) = (hex(1), hex(2)) {
                decoded.push((high * 16 + low) as u8);
                index += 3;
                continue;
            }
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn is_bidi_control(ch: char) -> bool {
    matches!(ch, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// Makes a suggested name safe to create in the Downloads folder on Windows.
fn sanitize_file_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if ch.is_control()
                || is_bidi_control(ch)
                || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            {
                '_'
            } else {
                ch
            }
        })
        .collect();
    // Windows drops trailing dots and spaces, which could change the extension.
    let trimmed = cleaned.trim().trim_end_matches(['.', ' ']);
    let mut name = if trimmed.chars().all(|ch| ch == '.' || ch == '_') {
        "download".to_owned()
    } else {
        trimmed.to_owned()
    };

    let device = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    let numbered_device = device.len() == 4
        && (device.starts_with("COM") || device.starts_with("LPT"))
        && matches!(device.as_bytes()[3], b'0'..=b'9');
    if matches!(
        device.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || numbered_device
    {
        name.insert(0, '_');
    }

    if name.chars().count() > NAME_LIMIT {
        let (stem, extension) = split_name(&name);
        let extension = extension
            .filter(|extension| extension.chars().count() <= 16)
            .unwrap_or_default();
        let keep = NAME_LIMIT - extension.chars().count();
        name = stem
            .chars()
            .take(keep)
            .collect::<String>()
            .trim_end()
            .to_owned()
            + extension;
    }
    name
}

/// Splits "report.pdf" into ("report", Some(".pdf")). Leading-dot names keep no extension.
fn split_name(name: &str) -> (&str, Option<&str>) {
    match name.rfind('.') {
        Some(index) if index > 0 => (&name[..index], Some(&name[index..])),
        _ => (name, None),
    }
}

/// WebView2 suggests "report (1).pdf" when report.pdf already exists. Number
/// from the original name instead, so names do not become "report (1) (1).pdf".
fn undo_webview_numbering(directory: &Path, name: &str) -> String {
    let (stem, extension) = split_name(name);
    let Some(base) = stem.strip_suffix(')').and_then(|rest| {
        let (base, number) = rest.rsplit_once(" (")?;
        (!number.is_empty() && number.chars().all(|ch| ch.is_ascii_digit())).then_some(base)
    }) else {
        return name.to_owned();
    };
    let original = format!("{base}{}", extension.unwrap_or_default());
    if !base.is_empty() && directory.join(&original).exists() {
        original
    } else {
        name.to_owned()
    }
}

fn unique_path(directory: &Path, name: &str, taken: impl Fn(&Path) -> bool) -> PathBuf {
    let candidate = directory.join(name);
    if !taken(&candidate) {
        return candidate;
    }
    let (stem, extension) = split_name(name);
    let extension = extension.unwrap_or_default();
    for number in 1..10_000 {
        let candidate = directory.join(format!("{stem} ({number}){extension}"));
        if !taken(&candidate) {
            return candidate;
        }
    }
    directory.join(format!(
        "{stem} ({}){extension}",
        uuid::Uuid::new_v4().simple()
    ))
}

fn opens_in_folder(path: &Path) -> bool {
    path.extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
        .is_some_and(|extension| EXECUTABLE_EXTENSIONS.contains(&extension.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_reserved_characters_devices_and_trailing_dots() {
        assert_eq!(sanitize_file_name("a/b\\c:d*e?.pdf"), "a_b_c_d_e_.pdf");
        assert_eq!(sanitize_file_name("report.pdf. . "), "report.pdf");
        assert_eq!(sanitize_file_name("CON.txt"), "_CON.txt");
        assert_eq!(sanitize_file_name("com1"), "_com1");
        assert_eq!(sanitize_file_name("compact.txt"), "compact.txt");
        assert_eq!(sanitize_file_name(""), "download");
        assert_eq!(sanitize_file_name(" .. "), "download");
        assert_eq!(
            sanitize_file_name("invoice\u{202E}fdp.exe"),
            "invoice_fdp.exe"
        );
        let long = format!("{}.pdf", "a".repeat(300));
        let short = sanitize_file_name(&long);
        assert_eq!(short.chars().count(), NAME_LIMIT);
        assert!(short.ends_with(".pdf"));
    }

    #[test]
    fn numbers_taken_names_before_the_extension() {
        let directory = Path::new("C:/Downloads");
        let taken = [directory.join("file.pdf"), directory.join("file (1).pdf")];
        let path = unique_path(directory, "file.pdf", |candidate| {
            taken.contains(&candidate.to_path_buf())
        });
        assert_eq!(path, directory.join("file (2).pdf"));
        assert_eq!(
            unique_path(directory, ".env", |_| false),
            directory.join(".env")
        );
        let path = unique_path(directory, "notes", |candidate| {
            candidate == directory.join("notes")
        });
        assert_eq!(path, directory.join("notes (1)"));
    }

    #[test]
    fn webview_numbering_is_undone_only_when_the_original_exists() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            undo_webview_numbering(directory.path(), "file (1).pdf"),
            "file (1).pdf"
        );
        fs::write(directory.path().join("file.pdf"), b"").unwrap();
        assert_eq!(
            undo_webview_numbering(directory.path(), "file (1).pdf"),
            "file.pdf"
        );
        assert_eq!(
            undo_webview_numbering(directory.path(), "file (x).pdf"),
            "file (x).pdf"
        );
    }

    #[test]
    fn executables_only_open_in_their_folder() {
        for name in [
            "setup.EXE",
            "a.msi",
            "run.bat",
            "x.cmd",
            "s.ps1",
            "v.vbs",
            "s.scr",
            "l.lnk",
        ] {
            assert!(opens_in_folder(Path::new(name)), "{name}");
        }
        for name in ["report.pdf", "photo.jpg", "archive.zip", "exe"] {
            assert!(!opens_in_folder(Path::new(name)), "{name}");
        }
    }

    #[test]
    fn data_urls_are_stored_without_their_payload_and_names_come_from_urls() {
        let data = Url::parse("data:application/pdf;base64,JVBERi0xLjQK").unwrap();
        assert_eq!(stored_url(&data), "data:application/pdf;base64,…");
        let file = Url::parse("https://files.slack.com/files-pri/T1/Q3%20report.pdf?x=1").unwrap();
        assert_eq!(name_from_url(&file).as_deref(), Some("Q3 report.pdf"));
        let blob = Url::parse("blob:https://web.whatsapp.com/1234-5678").unwrap();
        assert_eq!(name_from_url(&blob), None);
    }

    #[test]
    fn completion_matches_by_path_then_by_url() {
        let entry = |id: &str, path: &str, url: &str| Download {
            id: id.into(),
            service_id: Service::Gmail,
            file_name: display_name(Path::new(path)),
            path: path.into(),
            url: url.into(),
            state: DownloadState::Saving,
            started_at: 0,
            finished_at: None,
            opens_in_folder: false,
        };
        let history = History {
            entries: vec![
                entry("a", "C:/D/file.pdf", "https://x/1"),
                entry("b", "C:/D/file (1).pdf", "https://x/1"),
            ],
            file: None,
        };
        let second = history.finishing(
            Service::Gmail,
            "https://x/1",
            Some(Path::new("C:/D/file (1).pdf")),
        );
        assert_eq!(second, Some(1));
        assert_eq!(
            history.finishing(Service::Gmail, "https://x/1", None),
            Some(0)
        );
        assert_eq!(history.finishing(Service::Slack, "https://x/2", None), None);
    }
}
