use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};

use pdf_engine::preview::Preview;
use tauri::http::{header, Request, Response, StatusCode};
use tauri::{Manager, Runtime, UriSchemeContext, UriSchemeResponder};

use crate::compression::Compressed;
use crate::files::Files;
use crate::jobs::Jobs;

pub const SCHEME: &str = "page";
const THREADS: usize = 3;
/// Opened files each thread keeps ready.
const KEPT_OPEN: usize = 3;
const MAX_SIDE: u32 = 2400;

/// Draws pages on its own threads, because an opened PDF cannot move between threads.
pub struct Pages(Mutex<Sender<Task>>);

struct Task {
    image: Image,
    responder: UriSchemeResponder,
}

enum Image {
    Page { file: usize, path: PathBuf, page: usize, side: u32 },
    Area { result: Arc<Compressed>, page: usize, after: bool },
}

impl Pages {
    pub fn start() -> Self {
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        for _ in 0..THREADS {
            let receiver = Arc::clone(&receiver);
            std::thread::spawn(move || draw_all(&receiver));
        }
        Self(Mutex::new(sender))
    }
}

pub fn serve<R: Runtime>(
    context: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let app = context.app_handle();
    let Some(image) = parse(request.uri().path(), &app.state(), &app.state()) else {
        return responder.respond(failure(StatusCode::NOT_FOUND));
    };
    let pages = app.state::<Pages>();
    let sender = pages.0.lock().unwrap_or_else(PoisonError::into_inner);
    if let Err(unsent) = sender.send(Task { image, responder }) {
        unsent.0.responder.respond(failure(StatusCode::SERVICE_UNAVAILABLE));
    }
}

/// `page-<file>-<page>-<side>` or `before-<result>-<page>` or `after-<result>-<page>`.
fn parse(path: &str, files: &Files, jobs: &Jobs) -> Option<Image> {
    let mut parts = path.trim_start_matches('/').split('-');
    let kind = parts.next()?;
    let numbers: Vec<usize> = parts.map(|p| p.parse().ok()).collect::<Option<_>>()?;
    match (kind, numbers[..].as_ref()) {
        ("page", &[file, page, side]) => {
            let side = u32::try_from(side).ok()?.clamp(1, MAX_SIDE);
            Some(Image::Page { file, path: files.path(file)?, page, side })
        }
        ("before" | "after", &[number, page]) => {
            let result = jobs.compressed(number)?;
            Some(Image::Area { result, page, after: kind == "after" })
        }
        _ => None,
    }
}

fn draw_all(receiver: &Mutex<Receiver<Task>>) {
    let mut opened: Vec<(usize, Preview)> = Vec::new();
    loop {
        let task = receiver.lock().unwrap_or_else(PoisonError::into_inner).recv();
        let Ok(Task { image, responder }) = task else {
            return;
        };
        let drawn = match image {
            Image::Page { file, path, page, side } => page_of(&mut opened, file, path)
                .and_then(|preview| preview.page_image(page, side))
                .ok(),
            Image::Area { result, page, after } => {
                result.area(page).map(|areas| if after { &areas.1 } else { &areas.0 }).cloned()
            }
        };
        let response = drawn.map_or_else(|| failure(StatusCode::UNPROCESSABLE_ENTITY), success);
        responder.respond(response);
    }
}

fn page_of(
    opened: &mut Vec<(usize, Preview)>,
    file: usize,
    path: PathBuf,
) -> pdf_engine::Result<&Preview> {
    let entry = match opened.iter().position(|(id, _)| *id == file) {
        Some(index) => opened.remove(index),
        None => (file, Preview::open(&path)?),
    };
    opened.insert(0, entry);
    opened.truncate(KEPT_OPEN);
    Ok(&opened[0].1)
}

fn success(jpeg: Vec<u8>) -> Response<Vec<u8>> {
    let mut response = Response::new(jpeg);
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, header::HeaderValue::from_static("image/jpeg"));
    headers.insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store"));
    response
}

fn failure(status: StatusCode) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = status;
    response
}
