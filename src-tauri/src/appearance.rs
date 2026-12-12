// Theme and sidebar position persistence, and native caption colours, for the local shell.
// Service webviews keep their own appearance: nothing here touches them.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{window::Color, AppHandle, Manager, State};

const FILE: &str = "appearance.json";

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    /// The app icon's colours: warm charcoal and soft ivory.
    #[default]
    Oriole,
    Graphite,
    Lamplight,
    Midnight,
    Paper,
    /// Match Windows: Oriole in dark mode, Paper in light mode.
    System,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Theme {
    Oriole,
    Graphite,
    Lamplight,
    Midnight,
    Paper,
}

/// The colours the native window needs. They match the tokens in src/app.css.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Palette {
    pub rail: [u8; 3],
    pub foreground: [u8; 3],
    pub background: [u8; 3],
    pub dark: bool,
}

impl Theme {
    pub fn palette(self) -> Palette {
        match self {
            Self::Oriole => Palette {
                rail: [0x16, 0x14, 0x11],
                foreground: [0xed, 0xe7, 0xde],
                background: [0x1c, 0x19, 0x16],
                dark: true,
            },
            Self::Graphite => Palette {
                rail: [0x17, 0x1b, 0x1a],
                foreground: [0xf0, 0xf3, 0xf0],
                background: [0x18, 0x1d, 0x1a],
                dark: true,
            },
            Self::Lamplight => Palette {
                rail: [0x0e, 0x0d, 0x0c],
                foreground: [0xed, 0xe8, 0xe1],
                background: [0x12, 0x11, 0x10],
                dark: true,
            },
            Self::Midnight => Palette {
                rail: [0x10, 0x1a, 0x28],
                foreground: [0xed, 0xf3, 0xfa],
                background: [0x0f, 0x16, 0x21],
                dark: true,
            },
            Self::Paper => Palette {
                rail: [0xee, 0xe8, 0xde],
                foreground: [0x29, 0x23, 0x1e],
                background: [0xf7, 0xf3, 0xeb],
                dark: false,
            },
        }
    }
}

impl ThemeChoice {
    pub fn resolve(self, windows_dark: bool) -> Theme {
        match self {
            Self::Oriole => Theme::Oriole,
            Self::Graphite => Theme::Graphite,
            Self::Lamplight => Theme::Lamplight,
            Self::Midnight => Theme::Midnight,
            Self::Paper => Theme::Paper,
            Self::System if windows_dark => Theme::Oriole,
            Self::System => Theme::Paper,
        }
    }
}

/// The side of the window the service rail sits on.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RailPosition {
    #[default]
    Left,
    Top,
    Right,
    Bottom,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
pub struct AppearanceSettings {
    #[serde(default)]
    theme: ThemeChoice,
    /// Missing from files saved before the rail could move, which means left.
    #[serde(default, rename = "railPosition")]
    rail_position: RailPosition,
}

#[derive(Default)]
pub struct Appearance(Mutex<AppearanceSettings>);

/// Reads the saved settings and returns the theme. A missing or invalid file
/// means Oriole with the rail on the left.
pub fn load(app: &AppHandle) -> ThemeChoice {
    let settings: AppearanceSettings = crate::settings::path(app, FILE)
        .map(|path| crate::settings::read(&path))
        .unwrap_or_default();
    *app.state::<Appearance>().0.lock().expect("appearance") = settings;
    settings.theme
}

/// Colours the native caption and window background for the saved theme.
pub fn apply(app: &AppHandle, choice: ThemeChoice) {
    let palette = choice.resolve(windows_dark_mode()).palette();
    let Some(window) = app.get_window("shell") else {
        return;
    };
    crate::chrome::style_caption(&window, palette);
    let [r, g, b] = palette.background;
    let _ = window.set_background_color(Some(Color(r, g, b, 255)));
    if let Some(shell) = app.get_webview("shell") {
        let _ = shell.set_background_color(Some(Color(r, g, b, 255)));
    }
}

#[tauri::command]
pub fn appearance_settings(state: State<'_, Appearance>) -> AppearanceSettings {
    *state.0.lock().expect("appearance")
}

/// Saves the choice and recolours the caption. The shell also calls this when
/// Windows switches between light and dark while Match Windows is selected.
#[tauri::command]
pub fn set_theme(
    app: AppHandle,
    state: State<'_, Appearance>,
    theme: ThemeChoice,
) -> Result<(), String> {
    // Hold the lock while writing so the last request is the one saved.
    let mut current = state.0.lock().expect("appearance");
    if current.theme != theme {
        let path = crate::settings::path(&app, FILE)?;
        let next = AppearanceSettings { theme, ..*current };
        crate::settings::write(&path, &next)
            .map_err(|_| "Could not save the theme.".to_owned())?;
        *current = next;
    }
    drop(current);
    apply(&app, theme);
    Ok(())
}

/// Saves the side the service rail sits on. The shell moves the rail itself.
#[tauri::command]
pub fn set_rail_position(
    app: AppHandle,
    state: State<'_, Appearance>,
    position: RailPosition,
) -> Result<(), String> {
    // Hold the lock while writing so the last request is the one saved.
    let mut current = state.0.lock().expect("appearance");
    if current.rail_position != position {
        let path = crate::settings::path(&app, FILE)?;
        let next = AppearanceSettings {
            rail_position: position,
            ..*current
        };
        crate::settings::write(&path, &next)
            .map_err(|_| "Could not save the sidebar position.".to_owned())?;
        *current = next;
    }
    Ok(())
}

#[cfg(windows)]
fn windows_dark_mode() -> bool {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|key| key.get_value::<u32, _>("AppsUseLightTheme"))
        .map_or(true, |light| light == 0)
}

#[cfg(not(windows))]
fn windows_dark_mode() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> ThemeChoice {
        serde_json::from_str::<AppearanceSettings>(json)
            .unwrap_or_default()
            .theme
    }

    #[test]
    fn parses_every_choice_and_falls_back_to_oriole() {
        assert_eq!(parse(r#"{"theme":"oriole"}"#), ThemeChoice::Oriole);
        // People who chose Graphite while it was the default keep it.
        assert_eq!(parse(r#"{"theme":"graphite"}"#), ThemeChoice::Graphite);
        assert_eq!(parse(r#"{"theme":"lamplight"}"#), ThemeChoice::Lamplight);
        assert_eq!(parse(r#"{"theme":"midnight"}"#), ThemeChoice::Midnight);
        assert_eq!(parse(r#"{"theme":"paper"}"#), ThemeChoice::Paper);
        assert_eq!(parse(r#"{"theme":"system"}"#), ThemeChoice::System);
        assert_eq!(parse(r#"{}"#), ThemeChoice::Oriole);
        assert_eq!(parse(r#"{"theme":"quiet-room"}"#), ThemeChoice::Oriole);
        assert_eq!(parse(r#"{"theme":7}"#), ThemeChoice::Oriole);
        assert_eq!(parse("not json"), ThemeChoice::Oriole);
    }

    #[test]
    fn choices_round_trip_through_the_settings_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(FILE);
        assert_eq!(
            crate::settings::read::<AppearanceSettings>(&path).theme,
            ThemeChoice::Oriole
        );
        for theme in [
            ThemeChoice::Oriole,
            ThemeChoice::System,
            ThemeChoice::Paper,
            ThemeChoice::Lamplight,
            ThemeChoice::Midnight,
            ThemeChoice::Graphite,
        ] {
            let settings = AppearanceSettings {
                theme,
                ..Default::default()
            };
            crate::settings::write(&path, &settings).unwrap();
            assert_eq!(
                crate::settings::read::<AppearanceSettings>(&path).theme,
                theme
            );
        }
        let saved = std::fs::read_to_string(&path).unwrap();
        assert_eq!(saved, r#"{"theme":"graphite","railPosition":"left"}"#);
    }

    #[test]
    fn files_without_a_rail_position_mean_left() {
        let old: AppearanceSettings = serde_json::from_str(r#"{"theme":"paper"}"#).unwrap();
        assert_eq!(old.theme, ThemeChoice::Paper);
        assert_eq!(old.rail_position, RailPosition::Left);
    }

    #[test]
    fn rail_positions_round_trip_with_the_theme() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(FILE);
        for (rail_position, name) in [
            (RailPosition::Left, "left"),
            (RailPosition::Top, "top"),
            (RailPosition::Right, "right"),
            (RailPosition::Bottom, "bottom"),
        ] {
            let settings = AppearanceSettings {
                theme: ThemeChoice::Midnight,
                rail_position,
            };
            crate::settings::write(&path, &settings).unwrap();
            let saved = std::fs::read_to_string(&path).unwrap();
            assert_eq!(
                saved,
                format!(r#"{{"theme":"midnight","railPosition":"{name}"}}"#)
            );
            let read: AppearanceSettings = crate::settings::read(&path);
            assert_eq!(read.theme, ThemeChoice::Midnight);
            assert_eq!(read.rail_position, rail_position);
        }
    }

    #[test]
    fn match_windows_follows_light_and_dark_mode() {
        assert_eq!(ThemeChoice::System.resolve(true), Theme::Oriole);
        assert_eq!(ThemeChoice::Oriole.resolve(false), Theme::Oriole);
        assert!(Theme::Oriole.palette().dark);
        assert_eq!(ThemeChoice::System.resolve(false), Theme::Paper);
        assert_eq!(ThemeChoice::Midnight.resolve(false), Theme::Midnight);
        assert!(!Theme::Paper.palette().dark);
        assert!(Theme::Lamplight.palette().dark);
    }
}
