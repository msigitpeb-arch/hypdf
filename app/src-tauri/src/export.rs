use std::path::PathBuf;

use pdf_engine::export::{pages_to_images, Format, Picture};
use pdf_engine::output;
use serde::Deserialize;
use tauri::AppHandle;

use crate::jobs::{file_name, message, run, Job, Outcome};
use crate::outcome::{Report, SavedFile};
use crate::produce::{free_name, remove};

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum ImageFormat {
    Jpg,
    Png,
}

#[derive(Deserialize)]
pub struct Images {
    file: usize,
    pages: Vec<usize>,
    /// File name of each image without extension. Without names, `path` is the only image.
    names: Vec<String>,
    format: ImageFormat,
    dpi: u16,
}

/// Saves pages as images: several into the folder `path`, or one as the file `path`.
#[tauri::command]
pub async fn export_images(
    app: AppHandle,
    images: Images,
    path: PathBuf,
) -> Result<Report, String> {
    run(app, move |job| {
        if images.names.is_empty() {
            return convert(job, &images, vec![path]);
        }
        let extension = match images.format {
            ImageFormat::Jpg => "jpg",
            ImageFormat::Png => "png",
        };
        let place = |name: &String| {
            Ok(path.join(free_name(name, extension, |name| !path.join(name).exists())?))
        };
        let paths = images.names.iter().map(place).collect::<Result<Vec<_>, String>>()?;
        convert(job, &images, paths.clone()).inspect_err(|_| {
            // The names were free before, so these can only be images of this job.
            remove(paths.iter().filter(|path| path.exists()));
        })
    })
    .await
}

fn convert(job: &Job, images: &Images, paths: Vec<PathBuf>) -> Outcome {
    if images.pages.is_empty() || images.pages.len() != paths.len() {
        return Err("There is nothing to save.".into());
    }
    let format = match images.format {
        ImageFormat::Jpg => Format::Jpeg,
        ImageFormat::Png => Format::Png,
    };
    let picture = Picture { format, dpi: images.dpi };
    let source = job.source(images.file)?;
    job.start_file(1, 1)?;
    let save = |index: usize, image: Vec<u8>| {
        output::save(&paths[index], &image, std::slice::from_ref(&source))?;
        Ok(SavedFile { name: file_name(&paths[index]), size: image.len() })
    };
    let files = pages_to_images(&source, &images.pages, picture, &job.monitor, save);
    let files = files.map_err(message)?;
    Ok((Report { images: files.len(), files, ..Default::default() }, paths))
}
