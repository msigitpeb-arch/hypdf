use std::path::{Path, PathBuf};

use pdf_engine::arrange::arrange;
use pdf_engine::monitor::Monitor;
use pdf_engine::output;
use serde::Deserialize;

use crate::jobs::{file_name, message, Job, Pick};
use crate::outcome::{Report, SavedFile};

#[derive(Deserialize)]
pub struct Part {
    /// File name without extension.
    name: String,
    picks: Vec<Pick>,
}

/// Saves each part as its own file. If one fails, the files made so far are removed again.
pub fn run(job: &Job, parts: &[Part], folder: &Path) -> Result<(Report, Vec<PathBuf>), String> {
    let mut report = Report::default();
    let mut saved = Vec::with_capacity(parts.len());
    for (index, part) in parts.iter().enumerate() {
        job.progress("split", index + 1, parts.len());
        if let Err(error) = save_part(job, part, folder, &mut report, &mut saved) {
            for path in &saved {
                if let Err(error) = std::fs::remove_file(path) {
                    eprintln!("{} was not removed: {error}", path.display());
                }
            }
            return Err(error);
        }
    }
    Ok((report, saved))
}

fn save_part(
    job: &Job,
    part: &Part,
    folder: &Path,
    report: &mut Report,
    saved: &mut Vec<PathBuf>,
) -> Result<(), String> {
    job.monitor.check().map_err(message)?;
    let (sources, picks) = job.resolve(&part.picks)?;
    let (pdf, warnings) = arrange(&sources, &picks).map_err(message)?;
    report.add_losses(&warnings);
    report.add_check(&job.check(&sources, &pdf, Some(picks), &Monitor::silent())?);
    let path = free_path(folder, &part.name)?;
    output::save(&path, &pdf, &sources).map_err(message)?;
    report.files.push(SavedFile { name: file_name(&path), size: pdf.len() });
    saved.push(path);
    Ok(())
}

/// Never replaces an existing file: a number is added to the name instead.
fn free_path(folder: &Path, name: &str) -> Result<PathBuf, String> {
    if name.is_empty() || name.contains(['/', '\\', ':']) {
        return Err(format!("\"{name}\" cannot be used as a file name."));
    }
    let candidates = std::iter::once(format!("{name}.pdf"))
        .chain((2..).map(|copy| format!("{name} ({copy}).pdf")));
    candidates
        .map(|file| folder.join(file))
        .find(|path| !path.exists())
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
        assert_eq!(free_path(&folder, "part").unwrap(), folder.join("part (2).pdf"));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn names_cannot_leave_the_folder() {
        for name in ["", "../x", "a\\b", "C:x"] {
            assert!(free_path(Path::new("."), name).is_err());
        }
    }
}
