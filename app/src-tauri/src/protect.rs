use std::path::PathBuf;

use pdf_engine::merge::Warning;
use pdf_engine::output;
use pdf_engine::protect::{self, Copy};
use pdf_engine::verify::VerifyOptions;
use tauri::{AppHandle, Manager};

use crate::files::Files;
use crate::jobs::{file_name, message, run, Job, Outcome};
use crate::outcome::{Report, SavedFile};

/// Saves a copy that opens only with the password.
#[tauri::command]
pub async fn protect(
    app: AppHandle,
    file: usize,
    password: String,
    path: PathBuf,
) -> Result<Report, String> {
    run(app, move |job| {
        let source = job.source(file)?;
        job.start_file(1, 1)?;
        let copy = protect::lock(&source, &password).map_err(message)?;
        save(job, source, &copy, password, path)
    })
    .await
}

/// Saves a copy without the password, which has to be the right one.
#[tauri::command]
pub async fn unlock(
    app: AppHandle,
    file: usize,
    password: String,
    path: PathBuf,
) -> Result<Report, String> {
    run(app, move |job| {
        let source = job.source(file)?;
        job.start_file(1, 1)?;
        let copy = protect::unlock(&source, &password).map_err(message)?;
        save(job, source, &copy, password, path)
    })
    .await
}

/// Fails with an explanation, so a wrong password shows before asking where to save.
#[tauri::command]
pub async fn check_password(app: AppHandle, file: usize, password: String) -> Result<(), String> {
    let path = app.state::<Files>().path(file).ok_or("The file is not open.")?;
    let check = move || protect::check(&path, &password).map_err(message);
    tauri::async_runtime::spawn_blocking(check).await.map_err(|e| e.to_string())?
}

fn save(job: &Job, source: PathBuf, copy: &Copy, password: String, path: PathBuf) -> Outcome {
    let mut report = Report::default();
    if copy.was_signed {
        report.add_losses(&[Warning::SignatureInvalidated(source.clone())]);
    }
    let sources = [source];
    let options = VerifyOptions { password: Some(password), ..Default::default() };
    report.add_check(&job.check(&sources, &copy.pdf, options)?);
    output::save(&path, &copy.pdf, &sources).map_err(message)?;
    report.files.push(SavedFile { name: file_name(&path), size: copy.pdf.len() });
    Ok((report, vec![path]))
}
