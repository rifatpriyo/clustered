// The unread dot on the taskbar icon and the tray icon.
//
// Windows draws a taskbar overlay from an image, so the dot is drawn here
// rather than by the shell. It says only that something is unread: counts stay
// on the rail.

use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    OnceLock,
};

use tauri::{image::Image, AppHandle, Manager};

use crate::desktop;

/// A warm orange that stands out on light and dark taskbars.
const UNREAD_DOT: [u8; 3] = [0xf5, 0xa5, 0x24];
/// The icon's charcoal, which separates the dot from whatever is behind it.
const DOT_OUTLINE: [u8; 3] = [0x1c, 0x19, 0x16];
/// Windows scales the overlay to its small icon size, so this stays crisp up to 200 %.
const OVERLAY_SIZE: u32 = 32;

#[derive(Default)]
pub struct Taskbar {
    /// How many services have something unread.
    unread: AtomicUsize,
    /// Whether the dot is on screen.
    dot: AtomicBool,
}

/// Records how many services have something unread. Runs on the main thread.
pub fn set_unread(app: &AppHandle, services: usize) {
    let before = app
        .state::<Taskbar>()
        .unread
        .swap(services, Ordering::AcqRel);
    if before != services {
        desktop::set_tray_tooltip(app, services);
        refresh(app);
    }
}

/// Shows or clears the dot, but only when that changes.
pub fn refresh(app: &AppHandle) {
    let state = app.state::<Taskbar>();
    let show = state.unread.load(Ordering::Acquire) > 0 && desktop::taskbar_dot(app);
    if state.dot.swap(show, Ordering::AcqRel) != show {
        set_overlay(app, show);
        desktop::set_tray_dot(app, show);
    }
}

/// Puts the dot back after Windows made a new taskbar button, which starts
/// without one.
pub fn reapply(app: &AppHandle) {
    if app.state::<Taskbar>().dot.load(Ordering::Acquire) {
        set_overlay(app, true);
    }
}

fn set_overlay(app: &AppHandle, show: bool) {
    #[cfg(windows)]
    if let Some(window) = app.get_window("shell") {
        let icon = show.then(|| Image::new(overlay_rgba(), OVERLAY_SIZE, OVERLAY_SIZE));
        if let Err(error) = window.set_overlay_icon(icon) {
            crate::trace::link_trace!("taskbar dot show={show} failed: {error}");
        }
    }
    #[cfg(not(windows))]
    let _ = (app, show);
}

fn overlay_rgba() -> &'static [u8] {
    static RGBA: OnceLock<Vec<u8>> = OnceLock::new();
    RGBA.get_or_init(|| {
        let mut rgba = vec![0; (OVERLAY_SIZE * OVERLAY_SIZE * 4) as usize];
        let centre = OVERLAY_SIZE as f32 / 2.0;
        // A 13 px fill inside a 2 px outline.
        draw_dot(&mut rgba, OVERLAY_SIZE, (centre, centre), 15.0, 2.0);
        rgba
    })
}

/// The same dot in the bottom-right corner of another icon.
pub fn with_dot(icon: &Image<'_>) -> Image<'static> {
    let (width, height) = (icon.width(), icon.height());
    let mut rgba = icon.rgba().to_vec();
    let radius = width.min(height) as f32 * 0.28;
    draw_dot(
        &mut rgba,
        width,
        (width as f32 - radius, height as f32 - radius),
        radius,
        (radius / 5.0).max(0.75),
    );
    Image::new_owned(rgba, width, height)
}

/// Draws an outlined circle over straight-alpha RGBA pixels. Each pixel's
/// coverage comes from its distance to the centre, which smooths the edges.
fn draw_dot(rgba: &mut [u8], width: u32, centre: (f32, f32), radius: f32, outline: f32) {
    for (index, pixel) in rgba.chunks_exact_mut(4).enumerate() {
        let x = (index as u32 % width) as f32 + 0.5;
        let y = (index as u32 / width) as f32 + 0.5;
        let distance = (x - centre.0).hypot(y - centre.1);
        let coverage = (radius + 0.5 - distance).clamp(0.0, 1.0);
        if coverage == 0.0 {
            continue;
        }
        let fill = (radius - outline + 0.5 - distance).clamp(0.0, 1.0);
        let behind = f32::from(pixel[3]) / 255.0 * (1.0 - coverage);
        let alpha = coverage + behind;
        for channel in 0..3 {
            let dot = f32::from(UNREAD_DOT[channel]) * fill
                + f32::from(DOT_OUTLINE[channel]) * (1.0 - fill);
            let mixed = (dot * coverage + f32::from(pixel[channel]) * behind) / alpha;
            pixel[channel] = mixed.round() as u8;
        }
        pixel[3] = (alpha * 255.0).round() as u8;
    }
}

/// Follows the message Windows sends each time it makes a taskbar button for
/// the shell: when the window is first shown, when it comes back from the
/// tray, and after Explorer restarts. Call it on the window's own thread.
#[cfg(windows)]
pub fn watch(app: &AppHandle) {
    use windows_sys::{
        w,
        Win32::{
            Foundation::{HWND, LPARAM, LRESULT, WPARAM},
            UI::{
                Shell::{DefSubclassProc, SetWindowSubclass},
                WindowsAndMessaging::RegisterWindowMessageW,
            },
        },
    };

    static WATCH: OnceLock<(AppHandle, u32)> = OnceLock::new();

    unsafe extern "system" fn follow(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        if let Some((app, _)) = WATCH.get().filter(|(_, created)| *created == message) {
            // After this message: Explorer may still be waiting for it.
            crate::webviews::after_callback(app, reapply);
        }
        DefSubclassProc(window, message, wparam, lparam)
    }

    let Some(hwnd) = app.get_window("shell").and_then(|shell| shell.hwnd().ok()) else {
        return;
    };
    let created = unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) };
    if created == 0 || WATCH.set((app.clone(), created)).is_err() {
        return;
    }
    if unsafe { SetWindowSubclass(hwnd.0, Some(follow), 1, 0) } == 0 {
        eprintln!("Could not follow the taskbar button for the unread dot.");
    }
}

#[cfg(not(windows))]
pub fn watch(_app: &AppHandle) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(rgba: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
        let start = ((y * width + x) * 4) as usize;
        rgba[start..start + 4].try_into().unwrap()
    }

    #[test]
    fn the_overlay_is_an_outlined_circle_on_a_clear_background() {
        let rgba = overlay_rgba();
        assert_eq!(rgba.len(), 32 * 32 * 4);
        let [r, g, b] = UNREAD_DOT;
        assert_eq!(pixel(rgba, 32, 16, 16), [r, g, b, 255]);
        // Just inside the left edge: outline only.
        let [r, g, b] = DOT_OUTLINE;
        assert_eq!(pixel(rgba, 32, 2, 16), [r, g, b, 255]);
        for (x, y) in [(0, 0), (31, 0), (0, 31), (31, 31)] {
            assert_eq!(pixel(rgba, 32, x, y)[3], 0);
        }
    }

    #[test]
    fn the_tray_dot_covers_only_the_bottom_right_corner() {
        let icon = Image::new_owned([10, 20, 30, 255].repeat(16 * 16), 16, 16);
        let marked = with_dot(&icon);
        assert_eq!((marked.width(), marked.height()), (16, 16));
        assert_eq!(pixel(marked.rgba(), 16, 0, 0), [10, 20, 30, 255]);
        let [r, g, b] = UNREAD_DOT;
        assert_eq!(pixel(marked.rgba(), 16, 11, 11), [r, g, b, 255]);
    }
}
