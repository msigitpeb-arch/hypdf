use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::entries::{
    is_allowed_extension, is_known_tool, next_id, read_entries, relink_entry, write_entries,
    Entries, Entry, ALLOWED_EXTS, HISTORY_FILE, NOT_IN_LIST_ERROR,
};
use crate::jobs::Jobs;

const MISSING_ERROR: &str = "This file was moved or deleted.";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentFile {
    #[serde(flatten)]
    pub entry: Entry,
    pub missing: bool,
    pub name: String,
}

impl RecentFile {
    fn from_entry(entry: Entry) -> Self {
        let name = entry.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let missing = !entry.path.is_file();
        Self { entry, missing, name }
    }
}

#[derive(Default)]
pub struct History(Mutex<Entries>);

impl History {
    fn lock(&self) -> MutexGuard<'_, Entries> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn with_entries<R>(
        &self,
        path: &Path,
        f: impl FnOnce(&mut Entries) -> Result<R, String>,
    ) -> Result<R, String> {
        let mut state = self.lock();
        if !state.loaded {
            let loaded = read_entries(path)?;
            state.next_id = state.next_id.max(next_id(&loaded));
            state.entries = loaded;
            state.loaded = true;
        }
        f(&mut state)
    }
}

fn history_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|dir| dir.join(HISTORY_FILE))
        .map_err(|e| format!("could not locate app data directory: {e}"))
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[tauri::command]
pub fn remember(
    app: AppHandle,
    jobs: State<'_, Jobs>,
    history: State<'_, History>,
    tool: String,
) -> Result<(), String> {
    if !is_known_tool(&tool) {
        return Err(format!("Unknown tool: {tool}"));
    }
    let Some(made) = jobs.take_last() else {
        return Ok(());
    };
    let path = history_path(&app)?;
    let time = now_ms();
    history.with_entries(&path, |state| {
        state.add(made, tool, time);
        write_entries(&path, &state.entries)
    })
}

#[tauri::command]
pub async fn recent_files(app: AppHandle) -> Result<Vec<RecentFile>, String> {
    let path = history_path(&app)?;
    let entries = app.state::<History>().with_entries(&path, |state| Ok(state.entries.clone()))?;
    tauri::async_runtime::spawn_blocking(move || {
        entries.into_iter().map(RecentFile::from_entry).collect()
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_recent(app: AppHandle, id: u64, in_folder: bool) -> Result<(), String> {
    let path = history_path(&app)?;
    let found = app.state::<History>().with_entries(&path, |state| {
        Ok(state
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| (entry.path.clone(), entry.files)))
    })?;
    let (file_path, files) = found.ok_or_else(|| NOT_IN_LIST_ERROR.to_string())?;
    if !is_allowed_extension(&file_path) {
        return Err("Unsupported file type.".into());
    }
    let check_path = file_path.clone();
    let exists = tauri::async_runtime::spawn_blocking(move || check_path.is_file())
        .await
        .map_err(|e| e.to_string())?;
    if !exists {
        return Err(MISSING_ERROR.into());
    }
    let opener = app.opener();
    if in_folder || files > 1 {
        return opener.reveal_item_in_dir(file_path).map_err(|e| e.to_string());
    }
    opener.open_path(file_path.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn find_recent(app: AppHandle, id: u64) -> Result<bool, String> {
    let picker = app.clone();
    let chosen = tauri::async_runtime::spawn_blocking(move || {
        picker.dialog().file().add_filter("Supported files", ALLOWED_EXTS).blocking_pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(file_path) = chosen else {
        return Ok(false);
    };
    let chosen_path = file_path.into_path().map_err(|e| e.to_string())?;
    if !is_allowed_extension(&chosen_path) {
        return Err("Unsupported file type.".into());
    }
    let store_path = history_path(&app)?;
    app.state::<History>().with_entries(&store_path, |state| {
        relink_entry(&mut state.entries, id, chosen_path)?;
        write_entries(&store_path, &state.entries)?;
        Ok(true)
    })
}

#[tauri::command]
pub fn forget_recent(app: AppHandle, history: State<'_, History>, id: u64) -> Result<(), String> {
    let path = history_path(&app)?;
    history.with_entries(&path, |state| {
        state.entries.retain(|entry| entry.id != id);
        write_entries(&path, &state.entries)
    })
}

#[tauri::command]
pub fn clear_recent(app: AppHandle, history: State<'_, History>) -> Result<(), String> {
    let path = history_path(&app)?;
    history.with_entries(&path, |state| {
        state.entries.clear();
        write_entries(&path, &state.entries)
    })
}
