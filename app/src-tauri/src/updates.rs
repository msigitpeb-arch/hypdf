use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::jobs::Jobs;

/// Long enough for the whole download on a slow connection.
const TIMEOUT: Duration = Duration::from_secs(600);
const RELEASES: &str = "https://github.com/msigitpeb-arch/hypdf/releases/tag";

/// A newer version that is downloaded and checked against our signing key.
#[derive(Default)]
pub struct Updates(Mutex<Option<(Update, Vec<u8>)>>);

impl Updates {
    fn lock(&self) -> MutexGuard<'_, Option<(Update, Vec<u8>)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Serialize)]
pub struct NewVersion {
    version: String,
    notes: String,
}

/// Looks for a newer version on GitHub and downloads it.
#[tauri::command]
pub async fn find_update(
    app: AppHandle,
    updates: State<'_, Updates>,
) -> Result<Option<NewVersion>, String> {
    let updater = app.updater_builder().timeout(TIMEOUT).build().map_err(text)?;
    let Some(update) = updater.check().await.map_err(text)? else {
        return Ok(None);
    };
    let installer = update.download(|_, _| {}, || {}).await.map_err(text)?;
    let found = NewVersion {
        version: update.version.clone(),
        notes: update.body.clone().unwrap_or_default(),
    };
    *updates.lock() = Some((update, installer));
    Ok(Some(found))
}

/// Closes the app, replaces it with the downloaded version and opens it again.
#[tauri::command]
pub fn install_update(
    app: AppHandle,
    updates: State<'_, Updates>,
    jobs: State<'_, Jobs>,
) -> Result<(), String> {
    if jobs.is_running() {
        return Err("Wait until the current job is done.".into());
    }
    let ready = updates.lock();
    let (update, installer) = ready.as_ref().ok_or("There is no update to install.")?;
    // On Windows this ends the app, and the installer starts the new version.
    update.install(installer).map_err(text)?;
    app.restart()
}

/// Opens the page of the downloaded version in the browser.
#[tauri::command]
pub fn show_release_notes(app: AppHandle, updates: State<'_, Updates>) -> Result<(), String> {
    let ready = updates.lock();
    let (update, _) = ready.as_ref().ok_or("There is no new version.")?;
    let page = format!("{RELEASES}/v{}", update.version);
    app.opener().open_url(page, None::<&str>).map_err(|error| error.to_string())
}

fn text(error: tauri_plugin_updater::Error) -> String {
    error.to_string()
}
