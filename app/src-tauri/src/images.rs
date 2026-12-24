use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use pdf_engine::images::{check, to_pdf, ImagePick, Layout, Paper};
use pdf_engine::output;
use serde::Deserialize;
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, State};

use crate::jobs::{self, file_name, message};
use crate::outcome::{Report, SavedFile};

/// Pictures drawn in the window, such as signatures. Changes refer to them by number, so a
/// picture travels only once however often it is used.
#[derive(Default)]
pub struct Pictures(Mutex<Vec<Arc<Vec<u8>>>>);

impl Pictures {
    pub fn get(&self, number: usize) -> Option<Arc<Vec<u8>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).get(number).cloned()
    }
}

#[tauri::command]
pub fn add_picture(pictures: State<'_, Pictures>, request: Request<'_>) -> Result<usize, String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("The picture did not arrive.".into());
    };
    let mut pictures = pictures.0.lock().unwrap_or_else(PoisonError::into_inner);
    pictures.push(Arc::new(bytes.clone()));
    Ok(pictures.len() - 1)
}

#[derive(Deserialize)]
pub struct Picked {
    file: usize,
    rotate: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PaperSize {
    Image,
    A4,
    Letter,
}

#[tauri::command]
pub async fn images_to_pdf(
    app: AppHandle,
    images: Vec<Picked>,
    paper: PaperSize,
    margin: f32,
    path: PathBuf,
) -> Result<Report, String> {
    let paper = match paper {
        PaperSize::Image => Paper::Image,
        PaperSize::A4 => Paper::A4,
        PaperSize::Letter => Paper::Letter,
    };
    jobs::run(app, move |job| {
        let pick =
            |image: &Picked| Ok(ImagePick { path: job.source(image.file)?, rotate: image.rotate });
        let picks = images.iter().map(pick).collect::<Result<Vec<_>, String>>()?;
        let pdf = to_pdf(&picks, Layout { paper, margin }, &job.monitor).map_err(message)?;
        check(&picks, &pdf, &job.monitor).map_err(message)?;
        let sources: Vec<PathBuf> = picks.into_iter().map(|pick| pick.path).collect();
        output::save(&path, &pdf, &sources).map_err(message)?;
        let files = vec![SavedFile { name: file_name(&path), size: pdf.len() }];
        Ok((Report { files, pages: sources.len(), ..Default::default() }, vec![path]))
    })
    .await
}
