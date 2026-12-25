use std::path::PathBuf;

use pdf_engine::merge::Warning;
use pdf_engine::verify::VerifyOptions;
use pdf_engine::{ocr, output};
use tauri::AppHandle;

use crate::jobs::{file_name, message, run};
use crate::outcome::{Report, SavedFile};

/// Saves a copy in which the text of scans can be found and copied.
#[tauri::command]
pub async fn recognise(
    app: AppHandle,
    file: usize,
    pages: Vec<usize>,
    path: PathBuf,
) -> Result<Report, String> {
    run(app, move |job| {
        let source = job.source(file)?;
        job.start_file(1, 1)?;
        let original = std::fs::read(&source).map_err(|e| message(e.into()))?;
        let result = ocr::recognise(&original, &pages, &job.monitor).map_err(message)?;
        if result.pages.is_empty() {
            return Err(if result.unclear.is_empty() {
                "These pages have no scans to read. Text that is already there can be found and \
                 copied as it is."
            } else {
                "No text could be read on these pages, so nothing was saved."
            }
            .into());
        }
        let mut report = Report {
            read_pages: result.pages.len(),
            had_text: result.skipped.len(),
            unclear: result.unclear,
            ..Default::default()
        };
        if result.was_signed {
            report.add_losses(&[Warning::SignatureInvalidated(source.clone())]);
        }
        let sources = [source];
        let options = VerifyOptions { edited: result.pages, ..Default::default() };
        report.add_check(&job.check(&sources, &result.pdf, options)?);
        output::save(&path, &result.pdf, &sources).map_err(message)?;
        report.files.push(SavedFile { name: file_name(&path), size: result.pdf.len() });
        Ok((report, vec![path]))
    })
    .await
}
