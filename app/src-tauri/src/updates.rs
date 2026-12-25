use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use tauri::ipc::Channel;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::jobs::Jobs;

/// Long enough for the whole download on a slow connection.
const TIMEOUT: Duration = Duration::from_secs(600);
/// How many bytes pass between two reports when the total is unknown.
const STEP: u64 = 100_000;
const RELEASES: &str = "https://github.com/msigitpeb-arch/hypdf/releases/tag";

/// A newer version and, once downloaded and checked against our signing key, its installer.
struct Found {
    update: Update,
    installer: Option<Vec<u8>>,
}

#[derive(Default)]
pub struct Updates(Mutex<Option<Found>>);

impl Updates {
    fn lock(&self) -> MutexGuard<'_, Option<Found>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Serialize)]
pub struct NewVersion {
    version: String,
    notes: String,
}

/// Looks for a newer version on GitHub.
#[tauri::command]
pub async fn find_update(
    app: AppHandle,
    updates: State<'_, Updates>,
) -> Result<Option<NewVersion>, String> {
    let updater = app.updater_builder().timeout(TIMEOUT).build().map_err(text)?;
    let Some(update) = updater.check().await.map_err(text)? else {
        return Ok(None);
    };
    let found = NewVersion {
        version: update.version.clone(),
        notes: update.body.clone().unwrap_or_default(),
    };
    *updates.lock() = Some(Found { update, installer: None });
    Ok(Some(found))
}

/// Downloads the version found last and reports the bytes that have arrived and their total.
#[tauri::command]
pub async fn download_update(
    updates: State<'_, Updates>,
    arrived: Channel<(u64, Option<u64>)>,
) -> Result<(), String> {
    let update = updates.lock().as_ref().map(|found| found.update.clone());
    let update = update.ok_or("There is no update to download.")?;
    let (mut done, mut shown) = (0, 0);
    let report = |chunk: usize, total: Option<u64>| {
        done += chunk as u64;
        let step = total.map_or(STEP, |total| total / 100).max(1);
        if (done - shown >= step || Some(done) == total) && arrived.send((done, total)).is_ok() {
            shown = done;
        }
    };
    let installer = update.download(report, || {}).await.map_err(text)?;
    *updates.lock() = Some(Found { update, installer: Some(installer) });
    Ok(())
}

/// Closes the app, replaces it with the downloaded version and opens it again.
/// Async, so that the window can show progress meanwhile.
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    updates: State<'_, Updates>,
    jobs: State<'_, Jobs>,
) -> Result<(), String> {
    if jobs.is_running() {
        return Err("Wait until the current job is done.".into());
    }
    let found = updates.lock();
    let ready = found.as_ref().and_then(|found| Some((&found.update, found.installer.as_ref()?)));
    let (update, installer) = ready.ok_or("There is no update to install.")?;
    // On Windows this ends the app, and the installer starts the new version.
    update.install(installer).map_err(text)?;
    app.restart()
}

/// Opens the page of the new version in the browser.
#[tauri::command]
pub fn show_release_notes(app: AppHandle, updates: State<'_, Updates>) -> Result<(), String> {
    let found = updates.lock();
    let version = &found.as_ref().ok_or("There is no new version.")?.update.version;
    let page = format!("{RELEASES}/v{version}");
    app.opener().open_url(page, None::<&str>).map_err(|error| error.to_string())
}

fn text(error: tauri_plugin_updater::Error) -> String {
    error.to_string()
}
