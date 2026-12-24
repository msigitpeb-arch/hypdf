use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use pdf_engine::arrange::{Margins, PageEdit, PagePick};
use pdf_engine::compress::{self, Container, SizeLimit};
use pdf_engine::monitor::{Monitor, Step};
use pdf_engine::preview::Preview;
use pdf_engine::verify::{verify, VerifyOptions, VerifyReport};
use pdf_engine::{arrange as engine_arrange, output, package, EngineError};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::files::Files;
use crate::outcome::{refusal, Report, SavedFile};
use crate::split::{self, Part};

const PROGRESS: &str = "progress";
#[cfg(windows)]
const PDFIUM: &str = "pdfium.dll";
#[cfg(target_os = "macos")]
const PDFIUM: &str = "libpdfium.dylib";
#[cfg(all(unix, not(target_os = "macos")))]
const PDFIUM: &str = "libpdfium.so";

/// The last compressed file, kept to show its worst areas.
pub struct Compressed {
    source: PathBuf,
    pdf: Vec<u8>,
    areas: Vec<(usize, OnceLock<Option<Areas>>)>,
}

/// The same part of a page before and after, as JPEG.
type Areas = (Vec<u8>, Vec<u8>);

impl Compressed {
    fn new(source: PathBuf, pdf: Vec<u8>, pages: &[usize]) -> Self {
        Self { source, pdf, areas: pages.iter().map(|page| (*page, OnceLock::new())).collect() }
    }

    pub fn area(&self, page: usize) -> Option<&Areas> {
        let (_, areas) = self.areas.iter().find(|(shown, _)| *shown == page)?;
        areas.get_or_init(|| self.draw_area(page).ok()).as_ref()
    }

    fn draw_area(&self, page: usize) -> pdf_engine::Result<Areas> {
        Preview::open(&self.source)?.worst_area(&Preview::from_bytes(&self.pdf)?, page)
    }
}

#[derive(Default)]
struct JobState {
    running: Option<Arc<Monitor>>,
    saved: Vec<PathBuf>,
    compressed: Option<(usize, Arc<Compressed>)>,
}

#[derive(Default)]
pub struct Jobs(Mutex<JobState>);

impl Jobs {
    fn lock(&self) -> MutexGuard<'_, JobState> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn compressed(&self, number: usize) -> Option<Arc<Compressed>> {
        let state = self.lock();
        let (kept, result) = state.compressed.as_ref()?;
        (*kept == number).then(|| Arc::clone(result))
    }

    fn keep(&self, compressed: Compressed) -> usize {
        let mut state = self.lock();
        let number = state.compressed.as_ref().map_or(0, |(number, _)| number + 1);
        state.compressed = Some((number, Arc::new(compressed)));
        number
    }
}

#[derive(Clone, Serialize)]
pub struct Progress {
    pub step: &'static str,
    pub done: usize,
    pub total: usize,
}

#[derive(Deserialize)]
pub struct Pick {
    file: usize,
    page: usize,
    rotate: i32,
    crop: Option<CropMargins>,
}

#[derive(Deserialize)]
struct CropMargins {
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
}

/// Everything a running job needs from the app.
pub struct Job {
    pub app: AppHandle,
    pub monitor: Arc<Monitor>,
    pdfium: Option<PathBuf>,
}

type Outcome = Result<(Report, Vec<PathBuf>), String>;

#[tauri::command]
pub async fn arrange(app: AppHandle, picks: Vec<Pick>, path: PathBuf) -> Result<Report, String> {
    run(app, move |job| {
        job.progress("combine", 0, 0);
        let (sources, picks) = job.resolve(&picks)?;
        let (pdf, warnings) = engine_arrange::arrange(&sources, &picks).map_err(message)?;
        let mut report = Report::default();
        report.add_losses(&warnings);
        report.add_check(&job.check(&sources, &pdf, Some(picks), &job.monitor)?);
        output::save(&path, &pdf, &sources).map_err(message)?;
        report.files.push(SavedFile { name: file_name(&path), size: pdf.len() });
        Ok((report, vec![path]))
    })
    .await
}

#[tauri::command]
pub async fn split(app: AppHandle, parts: Vec<Part>, folder: PathBuf) -> Result<Report, String> {
    run(app, move |job| split::run(job, &parts, &folder)).await
}

#[tauri::command]
pub async fn compress(
    app: AppHandle,
    file: usize,
    limit: Option<usize>,
    zip: bool,
    path: PathBuf,
) -> Result<Report, String> {
    run(app, move |job| {
        job.progress("compress", 0, 0);
        let source = job.source(file)?;
        let mut report = Report::default();
        let mut options = VerifyOptions::default();
        let pdf = match limit {
            None => compress::lossless(&source).map_err(message)?,
            Some(bytes) => {
                let container = if zip { Container::Zip } else { Container::Pdf };
                let original = std::fs::read(&source).map_err(|e| message(e.into()))?;
                let limit = SizeLimit { bytes, container };
                let result = compress::to_limit(&original, limit, &job.monitor).map_err(message)?;
                report.add_compression(&result);
                options.changed_pages = result.changed_pages();
                options.fonts_repacked = true;
                result.pdf
            }
        };
        let sources = [source.clone()];
        report.add_check(&job.check_with(&sources, &pdf, options, &job.monitor)?);
        let size = save_compressed(&path, &pdf, zip, &sources).map_err(message)?;
        report.files.push(SavedFile { name: file_name(&path), size });
        if !report.worst.is_empty() {
            report.result =
                Some(job.app.state::<Jobs>().keep(Compressed::new(source, pdf, &report.worst)));
        }
        Ok((report, vec![path]))
    })
    .await
}

fn save_compressed(
    path: &Path,
    pdf: &[u8],
    zip: bool,
    sources: &[PathBuf],
) -> Result<usize, EngineError> {
    if !zip {
        output::save(path, pdf, sources)?;
        return Ok(pdf.len());
    }
    let packed = package::zip_bytes(&file_name(&path.with_extension("pdf")), pdf)?;
    output::save(path, &packed, sources)?;
    Ok(packed.len())
}

#[tauri::command]
pub fn cancel(jobs: State<'_, Jobs>) {
    if let Some(monitor) = &jobs.lock().running {
        monitor.cancel();
    }
}

/// Opens the file saved last, or shows it in its folder.
#[tauri::command]
pub fn show_result(app: AppHandle, jobs: State<'_, Jobs>, in_folder: bool) -> Result<(), String> {
    let saved = jobs.lock().saved.first().cloned();
    let path = saved.ok_or("There is no saved file yet.")?;
    let opener = app.opener();
    if in_folder {
        return opener.reveal_item_in_dir(path).map_err(|e| e.to_string());
    }
    opener.open_path(path.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

/// Runs one job at a time, away from the window's thread.
pub async fn run(
    app: AppHandle,
    work: impl FnOnce(&Job) -> Outcome + Send + 'static,
) -> Result<Report, String> {
    let window = app.clone();
    let monitor = Arc::new(Monitor::new(move |step, done, total| {
        let step = match step {
            Step::Combine => "combine",
            Step::Compress => "compress",
            Step::Fit => "fit",
            Step::Check => "check",
        };
        emit(&window, Progress { step, done, total });
    }));
    {
        let jobs = app.state::<Jobs>();
        let mut state = jobs.lock();
        if state.running.is_some() {
            return Err("Another job is still running.".into());
        }
        state.running = Some(Arc::clone(&monitor));
    }
    let job = Job { pdfium: find_pdfium(&app), app: app.clone(), monitor };
    let finished = tauri::async_runtime::spawn_blocking(move || work(&job)).await;
    let jobs = app.state::<Jobs>();
    let mut state = jobs.lock();
    state.running = None;
    let (report, saved) = finished.map_err(|_| "The job stopped unexpectedly.".to_string())??;
    state.saved = saved;
    Ok(report)
}

fn find_pdfium(app: &AppHandle) -> Option<PathBuf> {
    let path = app.path().resource_dir().ok()?.join(PDFIUM);
    path.is_file().then_some(path)
}

fn emit(app: &AppHandle, progress: Progress) {
    if let Err(error) = app.emit(PROGRESS, progress) {
        eprintln!("progress was not delivered: {error}");
    }
}

impl Job {
    pub fn progress(&self, step: &'static str, done: usize, total: usize) {
        emit(&self.app, Progress { step, done, total });
    }

    pub fn source(&self, file: usize) -> Result<PathBuf, String> {
        self.app.state::<Files>().path(file).ok_or_else(|| "The file is not open.".to_string())
    }

    /// Lists each file once, in the order the pages first use it.
    pub fn resolve(&self, picks: &[Pick]) -> Result<(Vec<PathBuf>, Vec<PagePick>), String> {
        let mut used: Vec<usize> = Vec::new();
        let mut resolved = Vec::with_capacity(picks.len());
        for pick in picks {
            let file = used.iter().position(|id| *id == pick.file).unwrap_or_else(|| {
                used.push(pick.file);
                used.len() - 1
            });
            let crop = pick.crop.as_ref().map(|m| Margins {
                top: m.top,
                right: m.right,
                bottom: m.bottom,
                left: m.left,
            });
            let edit = PageEdit { rotate: pick.rotate, crop };
            resolved.push(PagePick { file, page: pick.page, edit });
        }
        let sources = used.iter().map(|id| self.source(*id)).collect::<Result<_, _>>()?;
        Ok((sources, resolved))
    }

    pub fn check(
        &self,
        sources: &[PathBuf],
        pdf: &[u8],
        picks: Option<Vec<PagePick>>,
        monitor: &Monitor,
    ) -> Result<VerifyReport, String> {
        self.check_with(sources, pdf, VerifyOptions { picks, ..Default::default() }, monitor)
    }

    /// Fails with an explanation if the result does not match its sources.
    pub fn check_with(
        &self,
        sources: &[PathBuf],
        pdf: &[u8],
        mut options: VerifyOptions,
        monitor: &Monitor,
    ) -> Result<VerifyReport, String> {
        options.pdfium.clone_from(&self.pdfium);
        let check = verify(sources, pdf, &options, monitor).map_err(message)?;
        if check.passed() {
            Ok(check)
        } else {
            Err(refusal(&check))
        }
    }
}

pub fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

pub fn message(error: EngineError) -> String {
    match error {
        EngineError::Cancelled => "cancelled".into(),
        EngineError::PasswordRequired(path) => {
            format!("{} is locked. Remove its password, then add it again.", file_name(&path))
        }
        EngineError::Io(error) => format!("The file could not be read or saved: {error}"),
        other => {
            let text = other.to_string();
            let mut letters = text.chars();
            let first = letters.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
            format!("{first}{}.", letters.as_str())
        }
    }
}
