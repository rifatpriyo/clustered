use serde::Deserialize;
use tauri::Window;

/// The side of its tile a tooltip opens on, always toward the content.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Placement {
    Right,
    Left,
    Below,
    Above,
}

/// A tooltip and the edges of the tile it names, in logical pixels.
#[derive(Deserialize)]
pub struct Tooltip {
    text: String,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    placement: Placement,
}

#[tauri::command]
pub fn set_rail_tooltip(window: Window, tooltip: Option<Tooltip>) {
    if window.label() != "shell" {
        return;
    }
    if let Some(tooltip) = tooltip.filter(|tip| {
        !tip.text.is_empty()
            && tip.text.len() <= 64
            && [tip.left, tip.top, tip.right, tip.bottom]
                .into_iter()
                .all(f64::is_finite)
    }) {
        #[cfg(windows)]
        windows::show_tooltip(&window, tooltip);
        #[cfg(not(windows))]
        let _ = tooltip;
    } else {
        dismiss_tooltip(&window);
    }
}

pub fn dismiss_tooltip(_window: &Window) {
    #[cfg(windows)]
    windows::dismiss_tooltip(_window);
}

pub fn style_caption(_window: &Window, _palette: crate::appearance::Palette) {
    #[cfg(windows)]
    windows::style_caption(_window, _palette);
}

#[cfg(windows)]
mod windows {
    use std::{cell::Cell, ffi::c_void, mem::size_of, ptr::null_mut};

    use tauri::Window;
    use windows_sys::Win32::{
        Foundation::{HWND, POINT, RECT},
        Graphics::{
            Dwm::{
                DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
            },
            Gdi::ClientToScreen,
        },
        UI::{
            Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
            Controls::{
                InitCommonControlsEx, ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, TOOLTIPS_CLASSW,
                TTF_ABSOLUTE, TTF_TRACK, TTM_ADDTOOLW, TTM_GETBUBBLESIZE, TTM_TRACKACTIVATE,
                TTM_TRACKPOSITION, TTM_UPDATETIPTEXTW, TTS_NOANIMATE, TTS_NOFADE, TTS_NOPREFIX,
                TTTOOLINFOW,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DestroyWindow, GetClientRect, GetForegroundWindow, IsIconic,
                IsWindowVisible, SendMessageW, SystemParametersInfoW, SPI_GETHIGHCONTRAST,
                WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
            },
        },
    };

    use super::{Placement, Tooltip};

    /// Logical pixels between a tile and its tooltip.
    const GAP: f64 = 12.0;

    thread_local! {
        // Windows owns the popup and destroys it with the shell window.
        static RAIL_TOOLTIP: Cell<HWND> = const { Cell::new(null_mut()) };
    }

    /// COLORREF stores red in the low byte.
    fn colorref([r, g, b]: [u8; 3]) -> u32 {
        u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16)
    }

    pub(super) fn style_caption(window: &Window, palette: crate::appearance::Palette) {
        let Ok(handle) = window.hwnd() else { return };
        let mut contrast = HIGHCONTRASTW {
            cbSize: size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        unsafe {
            if SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                contrast.cbSize,
                (&mut contrast as *mut HIGHCONTRASTW).cast(),
                0,
            ) == 0
                || contrast.dwFlags & HCF_HIGHCONTRASTON != 0
            {
                return;
            }
            // Color the Windows caption without changing the provider WebView2 theme.
            // The dark-mode attribute only affects this frame's caption buttons.
            for (attribute, color) in [
                (DWMWA_USE_IMMERSIVE_DARK_MODE, u32::from(palette.dark)),
                (DWMWA_CAPTION_COLOR, colorref(palette.rail)),
                (DWMWA_TEXT_COLOR, colorref(palette.foreground)),
            ] {
                DwmSetWindowAttribute(
                    handle.0,
                    attribute as u32,
                    (&color as *const u32).cast(),
                    size_of::<u32>() as u32,
                );
            }
        }
    }

    fn tool(owner: HWND) -> TTTOOLINFOW {
        TTTOOLINFOW {
            cbSize: size_of::<TTTOOLINFOW>() as u32,
            uFlags: TTF_TRACK | TTF_ABSOLUTE,
            hwnd: owner,
            uId: 1,
            ..Default::default()
        }
    }

    /// Where the tooltip's top-left corner goes, in the window's physical
    /// pixels. `size` is the tooltip's own width and height.
    fn tooltip_origin(
        tooltip: &Tooltip,
        (width, height): (i32, i32),
        window_width: i32,
        scale: f64,
    ) -> POINT {
        let physical = |value: f64| (value * scale).round() as i32;
        let beside_y = physical(tooltip.top + GAP);
        // Centred on the tile, and kept inside the window at the rail's ends.
        let margin = physical(4.0);
        let centred_x = (physical((tooltip.left + tooltip.right) / 2.0) - width / 2)
            .min(window_width - width - margin)
            .max(margin);
        let (x, y) = match tooltip.placement {
            Placement::Right => (physical(tooltip.right + GAP), beside_y),
            Placement::Left => (physical(tooltip.left - GAP) - width, beside_y),
            Placement::Below => (centred_x, physical(tooltip.bottom + GAP)),
            Placement::Above => (centred_x, physical(tooltip.top - GAP) - height),
        };
        POINT { x, y }
    }

    pub(super) fn dismiss_tooltip(window: &Window) {
        let Ok(owner) = window.hwnd() else { return };
        let popup = RAIL_TOOLTIP.get();
        if !popup.is_null() {
            unsafe {
                SendMessageW(
                    popup,
                    TTM_TRACKACTIVATE,
                    0,
                    &tool(owner.0) as *const _ as isize,
                );
            }
        }
    }

    pub(super) fn show_tooltip(window: &Window, tooltip: Tooltip) {
        let Ok(owner) = window.hwnd() else { return };
        let Ok(scale) = window.scale_factor() else {
            return;
        };
        let owner = owner.0;
        let mut text: Vec<u16> = tooltip.text.encode_utf16().chain([0]).collect();
        let mut tool = tool(owner);
        tool.lpszText = text.as_mut_ptr();
        let tool_info = &tool as *const TTTOOLINFOW as isize;

        unsafe {
            if GetForegroundWindow() != owner
                || IsWindowVisible(owner) == 0
                || IsIconic(owner) != 0
            {
                return;
            }
            let mut popup = RAIL_TOOLTIP.get();
            if popup.is_null() {
                InitCommonControlsEx(&INITCOMMONCONTROLSEX {
                    dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                    dwICC: ICC_WIN95_CLASSES,
                });
                popup = CreateWindowExW(
                    WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                    TOOLTIPS_CLASSW,
                    std::ptr::null(),
                    WS_POPUP | TTS_NOPREFIX | TTS_NOANIMATE | TTS_NOFADE,
                    0,
                    0,
                    0,
                    0,
                    owner,
                    null_mut(),
                    null_mut(),
                    std::ptr::null::<c_void>(),
                );
                if popup.is_null() {
                    return;
                }
                if SendMessageW(popup, TTM_ADDTOOLW, 0, tool_info) == 0 {
                    DestroyWindow(popup);
                    return;
                }
                RAIL_TOOLTIP.set(popup);
            } else {
                SendMessageW(popup, TTM_UPDATETIPTEXTW, 0, tool_info);
            }
            // The size depends on the text, so it is read after the text is set:
            // width in the low word, height in the high word.
            let size = SendMessageW(popup, TTM_GETBUBBLESIZE, 0, tool_info) as u32;
            let size = ((size & 0xffff) as i32, (size >> 16) as i32);
            let mut client = RECT::default();
            if GetClientRect(owner, &mut client) == 0 {
                return;
            }
            let mut position = tooltip_origin(&tooltip, size, client.right, scale);
            if ClientToScreen(owner, &mut position) == 0 {
                return;
            }
            // TTM_TRACKPOSITION expects two signed screen coordinates packed into LPARAM.
            let screen_point = u32::from(position.x as u16) | (u32::from(position.y as u16) << 16);
            SendMessageW(popup, TTM_TRACKPOSITION, 0, screen_point as isize);
            SendMessageW(popup, TTM_TRACKACTIVATE, 1, tool_info);
        }
    }
}
