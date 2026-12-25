use std::path::{Path, PathBuf};

use pdf_engine::arrange::arrange_with_blanks;
use pdf_engine::compress::Container;
use pdf_engine::output;
use pdf_engine::package::Zip;
use pdf_engine::verify::VerifyOptions;
use serde::Deserialize;
use tauri::AppHandle;

use crate::compression::{shrink, Compression};
use crate::jobs::{file_name, message, run, Job, Outcome};
use crate::outcome::{Report, SavedFile};
use crate::picks::{Pick, Resolved};

#[derive(Deserialize)]
pub struct Part {
    /// File name without extension.
    name: String,
    picks: Vec<Pick>,
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    /// One PDF with the name of the path.
    File,
    /// One PDF for each part.
    Folder,
    /// One zip with a PDF for each part.
    Zip,
}

/// Builds PDFs from picked pages, optionally compressed, and saves them once checked.
#[tauri::command]
pub async fn produce(
    app: AppHandle,
    parts: Vec<Part>,
    compression: Option<Compression>,
    target: Target,
    path: PathBuf,
) -> Result<Report, String> {
    run(app, move |job| {
        let maker = Maker { job, compression, single: parts.len() == 1 };
        match (target, &parts[..]) {
            (Target::File, [part]) => maker.save_file(part, path),
            (Target::File, _) | (_, []) => Err("There is nothing to save.".into()),
            (Target::Folder, _) => maker.save_folder(&parts, &path),
            (Target::Zip, _) => maker.save_zip(&parts, path),
        }
    })
    .await
}

struct Maker<'a> {
    job: &'a Job,
    compression: Option<Compression>,
    single: bool,
}

struct Made {
    pdf: Vec<u8>,
    sources: Vec<PathBuf>,
}

impl Maker<'_> {
    fn save_file(&self, part: &Part, path: PathBuf) -> Outcome {
        let mut report = Report::default();
        self.job.start_file(1, 1)?;
        let made = self.make(part, Container::Pdf, &mut report)?;
        output::save(&path, &made.pdf, &made.sources).map_err(message)?;
        report.files.push(SavedFile { name: file_name(&path), size: made.pdf.len() });
        Ok((report, vec![path]))
    }

    /// If one file fails, the files made so far are removed again.
    fn save_folder(&self, parts: &[Part], folder: &Path) -> Outcome {
        let mut report = Report::default();
        let mut saved = Vec::with_capacity(parts.len());
        for (index, part) in parts.iter().enumerate() {
            self.job.start_file(index + 1, parts.len())?;
            if let Err(error) = self.save_into(folder, part, &mut report, &mut saved) {
                remove(&saved);
                return Err(error);
            }
        }
        Ok((report, saved))
    }

    fn save_into(
        &self,
        folder: &Path,
        part: &Part,
        report: &mut Report,
        saved: &mut Vec<PathBuf>,
    ) -> Result<(), String> {
        let made = self.make(part, Container::Pdf, report)?;
        let name = free_name(&part.name, "pdf", |name| !folder.join(name).exists())?;
        let path = folder.join(&name);
        output::save(&path, &made.pdf, &made.sources).map_err(message)?;
        report.name_file(&name);
        report.files.push(SavedFile { name, size: made.pdf.len() });
        saved.push(path);
        Ok(())
    }

    fn save_zip(&self, parts: &[Part], path: PathBuf) -> Outcome {
        let mut report = Report::default();
        let mut zip = Zip::default();
        let mut names: Vec<String> = Vec::with_capacity(parts.len());
        let mut sources = Vec::new();
        // A limit counts for the zip if it holds one file, otherwise for each file in it.
        let container = if self.single { Container::Zip } else { Container::Pdf };
        for (index, part) in parts.iter().enumerate() {
            self.job.start_file(index + 1, parts.len())?;
            let made = self.make(part, container, &mut report)?;
            let is_free = |name: &str| !names.iter().any(|used| used.eq_ignore_ascii_case(name));
            let name = free_name(&part.name, "pdf", is_free)?;
            zip.add(&name, &made.pdf).map_err(message)?;
            report.name_file(&name);
            names.push(name);
            sources.extend(made.sources);
        }
        let zip = zip.finish().map_err(message)?;
        output::save(&path, &zip, &sources).map_err(message)?;
        report.packed = names.len();
        report.files.push(SavedFile { name: file_name(&path), size: zip.len() });
        Ok((report, vec![path]))
    }

    fn make(&self, part: &Part, container: Container, report: &mut Report) -> Result<Made, String> {
        let pages = Resolved::new(self.job, &part.picks)?;
        let (mut pdf, warnings) =
            arrange_with_blanks(&pages.sources, &pages.picks, &pages.blanks).map_err(message)?;
        report.add_losses(&warnings);
        let mut options = VerifyOptions { blanks: pages.blank_places(), ..Default::default() };
        if let Some(compression) = &self.compression {
            pdf = shrink(self.job, pdf, (compression, container), &mut options, report)?;
        }
        options.picks = Some(pages.picks);
        report.add_check(&self.job.check(&pages.sources, &pdf, options)?);
        Ok(Made { pdf, sources: pages.sources })
    }
}

pub fn remove<'a>(saved: impl IntoIterator<Item = &'a PathBuf>) {
    for path in saved {
        if let Err(error) = std::fs::remove_file(path) {
            eprintln!("{} was not removed: {error}", path.display());
        }
    }
}

/// Never repeats a name that is taken: a number is added instead.
pub fn free_name(
    name: &str,
    extension: &str,
    is_free: impl Fn(&str) -> bool,
) -> Result<String, String> {
    if name.is_empty() || name.contains(['/', '\\', ':']) {
        return Err(format!("\"{name}\" cannot be used as a file name."));
    }
    std::iter::once(format!("{name}.{extension}"))
        .chain((2..).map(|copy| format!("{name} ({copy}).{extension}")))
        .find(|name| is_free(name))
        .ok_or_else(|| "No free file name was found.".to_string())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn existing_files_get_a_numbered_sibling() {
        let folder = std::env::temp_dir().join(format!("pdf-tools-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("part.pdf"), b"x").unwrap();
        let is_free = |name: &str| !folder.join(name).exists();
        assert_eq!(free_name("part", "pdf", is_free).unwrap(), "part (2).pdf");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn names_cannot_leave_the_folder() {
        for name in ["", "../x", "a\\b", "C:x"] {
            assert!(free_name(name, "pdf", |_| true).is_err());
        }
    }
}
