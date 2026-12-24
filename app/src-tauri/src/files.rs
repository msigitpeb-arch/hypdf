use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use pdf_engine::images::is_image;
use pdf_engine::preview::{Preview, Summary};
use pdf_engine::EngineError;
use serde::Serialize;
use tauri::{AppHandle, Manager};

/// Files the user added. The window refers to them by number, so it can only reach these.
#[derive(Default)]
pub struct Files(Mutex<Vec<PathBuf>>);

impl Files {
    pub fn path(&self, id: usize) -> Option<PathBuf> {
        self.lock().get(id).cloned()
    }

    fn add(&self, path: PathBuf) -> usize {
        let mut paths = self.lock();
        paths.push(path);
        paths.len() - 1
    }

    fn lock(&self) -> MutexGuard<'_, Vec<PathBuf>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenedFile {
    id: usize,
    name: String,
    size: u64,
    pages: Vec<(f32, f32)>,
    bookmarks: Vec<(String, usize)>,
    signed: bool,
    problem: Option<Problem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Problem {
    Locked,
    Unreadable,
}

#[tauri::command]
pub async fn open_files(
    app: AppHandle,
    paths: Vec<PathBuf>,
    images: bool,
) -> Result<Vec<OpenedFile>, String> {
    let read =
        move || paths.into_iter().map(|path| open_file(&app.state(), path, images)).collect();
    tauri::async_runtime::spawn_blocking(read).await.map_err(|e| e.to_string())
}

fn open_file(files: &Files, path: PathBuf, images: bool) -> OpenedFile {
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let size = path.metadata().map_or(0, |m| m.len());
    let opened = Preview::open(&path).and_then(|preview| preview.summary());
    let (summary, problem) = match opened {
        Ok(summary) if is_image(&path) == images => (summary, None),
        Err(EngineError::PasswordRequired(_)) => (nothing(), Some(Problem::Locked)),
        _ => (nothing(), Some(Problem::Unreadable)),
    };
    let Summary { pages, bookmarks, signed } = summary;
    OpenedFile { id: files.add(path), name, size, pages, bookmarks, signed, problem }
}

fn nothing() -> Summary {
    Summary { pages: Vec::new(), bookmarks: Vec::new(), signed: false }
}
