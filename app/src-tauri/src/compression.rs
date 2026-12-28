use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pdf_engine::compress::{self, Container, Preset, SizeLimit};
use pdf_engine::preview::Preview;
use pdf_engine::verify::VerifyOptions;
use pdf_engine::{output, package, EngineError};
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::jobs::{file_name, message, run, Job, Jobs};
use crate::outcome::{Report, SavedFile, Worst};

/// A compressed file, kept to show its worst areas.
pub struct Compressed {
    before: Vec<u8>,
    after: Vec<u8>,
    areas: Vec<(usize, OnceLock<Option<Areas>>)>,
}

/// The same part of a page before and after, as JPEG.
type Areas = (Vec<u8>, Vec<u8>);

impl Compressed {
    pub fn area(&self, page: usize) -> Option<&Areas> {
        let (_, areas) = self.areas.iter().find(|(shown, _)| *shown == page)?;
        areas.get_or_init(|| self.draw_area(page).ok()).as_ref()
    }

    fn draw_area(&self, page: usize) -> pdf_engine::Result<Areas> {
        Preview::from_bytes(&self.before)?.worst_area(&Preview::from_bytes(&self.after)?, page)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Compression {
    Lossless,
    Medium,
    Small,
    Hyper,
    /// Largest size in bytes.
    Limit(usize),
}

/// Makes a PDF smaller and notes in `options` what the check has to allow.
pub fn shrink(
    job: &Job,
    pdf: Vec<u8>,
    (compression, container): (&Compression, Container),
    options: &mut VerifyOptions,
    report: &mut Report,
) -> Result<Vec<u8>, String> {
    job.progress("compress", 0, 0);
    let to_preset = |preset| compress::to_preset(&pdf, preset, container, &job.monitor);
    let result = match *compression {
        Compression::Lossless => {
            return compress::lossless_bytes(pdf, &job.monitor).map_err(message)
        }
        Compression::Medium => to_preset(Preset::Medium),
        Compression::Small => to_preset(Preset::Small),
        Compression::Hyper => to_preset(Preset::Hyper),
        Compression::Limit(bytes) => {
            let limit = SizeLimit { bytes, container };
            let result = compress::to_limit(&pdf, limit, &job.monitor);
            result.inspect(|result| report.add_limit(result))
        }
    }
    .map_err(message)?;
    options.changed_pages = result.changed_pages();
    options.blurry = result.is_blurry();
    options.fonts_repacked = true;
    let pages = report.add_compression(&result);
    if !pages.is_empty() {
        let kept = Compressed {
            before: pdf,
            after: result.pdf.clone(),
            areas: pages.iter().map(|page| (*page, OnceLock::new())).collect(),
        };
        let result = job.app.state::<Jobs>().keep(kept);
        report.worst.extend(pages.iter().map(|page| Worst { result, page: *page, file: None }));
    }
    Ok(result.pdf)
}

#[tauri::command]
pub async fn compress(
    app: AppHandle,
    file: usize,
    compression: Compression,
    zip: bool,
    path: PathBuf,
) -> Result<Report, String> {
    run(app, move |job| {
        let source = job.source(file)?;
        let mut report = Report::default();
        let mut options = VerifyOptions::default();
        let original = std::fs::read(&source).map_err(|e| message(e.into()))?;
        let container = if zip { Container::Zip } else { Container::Pdf };
        let wanted = (&compression, container);
        let pdf = shrink(job, original, wanted, &mut options, &mut report)?;
        let sources = [source];
        report.add_check(&job.check(&sources, &pdf, options)?);
        let size = save(&path, &pdf, zip, &sources).map_err(message)?;
        report.files.push(SavedFile { name: file_name(&path), size });
        Ok((report, vec![path]))
    })
    .await
}

fn save(path: &Path, pdf: &[u8], zip: bool, sources: &[PathBuf]) -> Result<usize, EngineError> {
    if !zip {
        output::save(path, pdf, sources)?;
        return Ok(pdf.len());
    }
    let packed = package::zip_bytes(&file_name(&path.with_extension("pdf")), pdf)?;
    output::save(path, &packed, sources)?;
    Ok(packed.len())
}
