use serde::Deserialize;
use tauri::Window;

#[derive(Deserialize)]
pub struct Tooltip {
    text: String,
    x: f64,
    y: f64,
}

#[tauri::command]
pub fn set_rail_tooltip(window: Window, tooltip: Option<Tooltip>) {
    if window.label() != "shell" {
        return;
    }
    if let Some(tooltip) = tooltip.filter(|tip| {
        !tip.text.is_empty() && tip.text.len() <= 64 && tip.x.is_finite() && tip.y.is_finite()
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
        Foundation::{HWND, POINT},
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
                TTF_ABSOLUTE, TTF_TRACK, TTM_ADDTOOLW, TTM_TRACKACTIVATE, TTM_TRACKPOSITION,
                TTM_UPDATETIPTEXTW, TTS_NOANIMATE, TTS_NOFADE, TTS_NOPREFIX, TTTOOLINFOW,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DestroyWindow, GetForegroundWindow, IsIconic, IsWindowVisible,
                SendMessageW, SystemParametersInfoW, SPI_GETHIGHCONTRAST, WS_EX_NOACTIVATE,
                WS_EX_TOOLWINDOW, WS_POPUP,
            },
        },
    };

    use super::Tooltip;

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
        let mut position = POINT {
            x: (tooltip.x * scale).round() as i32,
            y: (tooltip.y * scale).round() as i32,
        };
        let mut text: Vec<u16> = tooltip.text.encode_utf16().chain([0]).collect();
        let mut tool = tool(owner);
        tool.lpszText = text.as_mut_ptr();
        let tool_info = &tool as *const TTTOOLINFOW as isize;

        unsafe {
            if GetForegroundWindow() != owner
                || IsWindowVisible(owner) == 0
                || IsIconic(owner) != 0
                || ClientToScreen(owner, &mut position) == 0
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
            // TTM_TRACKPOSITION expects two signed screen coordinates packed into LPARAM.
            let screen_point = u32::from(position.x as u16) | (u32::from(position.y as u16) << 16);
            SendMessageW(popup, TTM_TRACKPOSITION, 0, screen_point as isize);
            SendMessageW(popup, TTM_TRACKACTIVATE, 1, tool_info);
        }
    }
}
