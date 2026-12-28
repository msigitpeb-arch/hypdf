use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::webview::PageLoadEvent;
use tauri::{window::Color, AppHandle, Manager, Theme, WebviewWindow, WebviewWindowBuilder};

const SETTINGS_FILE: &str = "settings.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Choice {
    Light,
    Dark,
}

impl Choice {
    fn into_tauri(self) -> Theme {
        match self {
            Self::Light => Theme::Light,
            Self::Dark => Theme::Dark,
        }
    }

    fn init_script(choice: Option<Self>) -> &'static str {
        match choice {
            Some(Self::Light) => r#"window.__THEME__ = "light";"#,
            Some(Self::Dark) => r#"window.__THEME__ = "dark";"#,
            None => "window.__THEME__ = null;",
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Settings {
    theme: Choice,
}

fn settings_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|dir| dir.join(SETTINGS_FILE))
}

fn read_choice(path: &Path) -> Option<Choice> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str::<Settings>(&text).ok().map(|s| s.theme)
}

fn write_choice(path: &Path, choice: Choice) -> Result<(), String> {
    let dir = path.parent().ok_or("settings path has no parent")?;
    fs::create_dir_all(dir).map_err(|e| format!("could not create settings folder: {e}"))?;
    let body = serde_json::to_string(&Settings { theme: choice })
        .map_err(|e| format!("could not encode settings: {e}"))?;
    let tmp = dir.join(format!("settings.{}.tmp", std::process::id()));
    fs::write(&tmp, body).map_err(|e| format!("could not write settings: {e}"))?;
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("could not save settings: {err}"));
    }
    Ok(())
}

fn bg_color(theme: Theme) -> Color {
    match theme {
        Theme::Dark => Color(0x0E, 0x0E, 0x0E, 0xFF),
        _ => Color(0xF4, 0xF5, 0xF7, 0xFF),
    }
}

pub fn open_window(app: &mut tauri::App) -> tauri::Result<()> {
    let config = app
        .config()
        .app
        .windows
        .first()
        .cloned()
        .ok_or_else(|| tauri::Error::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "missing window config")))?;
    let choice = settings_path(app.handle()).and_then(|path| read_choice(&path));
    let window = WebviewWindowBuilder::from_config(app, &config)?
        .visible(false)
        .theme(choice.map(Choice::into_tauri))
        .initialization_script(Choice::init_script(choice))
        .on_page_load(|window, payload| {
            if matches!(payload.event(), PageLoadEvent::Finished) {
                let _ = window.show();
            }
        })
        .build()?;
    let resolved = window.theme().unwrap_or(Theme::Light);
    let _ = window.set_background_color(Some(bg_color(resolved)));
    Ok(())
}

#[tauri::command]
pub fn set_theme(window: WebviewWindow, app: AppHandle, theme: Choice) -> Result<(), String> {
    let saved = settings_path(&app)
        .ok_or_else(|| "could not locate app config directory".to_string())
        .and_then(|path| write_choice(&path, theme));
    let tauri_theme = theme.into_tauri();
    let _ = window.set_theme(Some(tauri_theme));
    let _ = window.set_background_color(Some(bg_color(tauri_theme)));
    saved
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        std::env::temp_dir().join(format!("hyperpdf-theme-{name}-{}-{nanos}", std::process::id()))
    }

    #[test]
    fn round_trip_and_overwrite() {
        let dir = test_dir("roundtrip");
        let path = dir.join(SETTINGS_FILE);
        assert!(write_choice(&path, Choice::Dark).is_ok());
        assert_eq!(read_choice(&path), Some(Choice::Dark));
        assert!(write_choice(&path, Choice::Light).is_ok());
        assert_eq!(read_choice(&path), Some(Choice::Light));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_returns_none() {
        let dir = test_dir("missing");
        assert_eq!(read_choice(&dir.join(SETTINGS_FILE)), None);
    }

    #[test]
    fn broken_json_returns_none() {
        let dir = test_dir("broken");
        let path = dir.join(SETTINGS_FILE);
        assert!(fs::create_dir_all(&dir).is_ok());
        assert!(fs::write(&path, "{not valid json").is_ok());
        assert_eq!(read_choice(&path), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_value_returns_none() {
        let dir = test_dir("unknown");
        let path = dir.join(SETTINGS_FILE);
        assert!(fs::create_dir_all(&dir).is_ok());
        assert!(fs::write(&path, r#"{"theme":"sepia"}"#).is_ok());
        assert_eq!(read_choice(&path), None);
        let _ = fs::remove_dir_all(&dir);
    }
}
