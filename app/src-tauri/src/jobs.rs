use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pdf_engine::monitor::{Monitor, Step};
use pdf_engine::verify::{verify, VerifyOptions, VerifyReport};
use pdf_engine::EngineError;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::compression::Compressed;
use crate::files::Files;
use crate::entries::Made;
use crate::outcome::{refusal, Report};

const PROGRESS: &str = "progress";
#[cfg(windows)]
const PDFIUM: &str = "pdfium.dll";
#[cfg(target_os = "macos")]
const PDFIUM: &str = "libpdfium.dylib";
#[cfg(all(unix, not(target_os = "macos")))]
const PDFIUM: &str = "libpdfium.so";

#[derive(Default)]
struct JobState {
    running: Option<Arc<Monitor>>,
    saved: Vec<PathBuf>,
    last: Option<Made>,
    /// Compressed files of the last job, kept to show their worst areas.
    compressed: Vec<(usize, Arc<Compressed>)>,
    next_result: usize,
}

#[derive(Default)]
pub struct Jobs(Mutex<JobState>);

impl Jobs {
    fn lock(&self) -> MutexGuard<'_, JobState> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn compressed(&self, number: usize) -> Option<Arc<Compressed>> {
        let state = self.lock();
        let (_, result) = state.compressed.iter().find(|(kept, _)| *kept == number)?;
        Some(Arc::clone(result))
    }

    /// Returns the number under which the window can ask for it.
    pub fn keep(&self, compressed: Compressed) -> usize {
        let mut state = self.lock();
        let number = state.next_result;
        state.next_result += 1;
        state.compressed.push((number, Arc::new(compressed)));
        number
    }

    pub fn take_last(&self) -> Option<Made> {
        self.lock().last.take()
    }
}

#[derive(Clone, Serialize)]
pub struct Progress {
    pub step: &'static str,
    pub done: usize,
    pub total: usize,
    /// Which of several files is being made, counted from 1.
    pub file: usize,
    pub files: usize,
}

/// Everything a running job needs from the app.
pub struct Job {
    pub app: AppHandle,
    pub monitor: Arc<Monitor>,
    pdfium: Option<PathBuf>,
    place: Arc<Place>,
    sources: Mutex<Vec<PathBuf>>,
}

/// The file that is being made and how many there will be.
#[derive(Default)]
struct Place {
    file: AtomicUsize,
    files: AtomicUsize,
}

impl Jobs {
    pub fn is_running(&self) -> bool {
        self.lock().running.is_some()
    }
}

pub type Outcome = Result<(Report, Vec<PathBuf>), String>;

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
    let place = Arc::new(Place::default());
    let shown = Arc::clone(&place);
    let monitor = Arc::new(Monitor::new(move |step, done, total| {
        let step = match step {
            Step::Combine => "combine",
            Step::Compress => "compress",
            Step::Fit => "fit",
            Step::Check => "check",
            Step::Draw => "draw",
            Step::Read => "read",
        };
        emit(&window, &shown, (step, done, total));
    }));
    {
        let jobs = app.state::<Jobs>();
        let mut state = jobs.lock();
        if state.running.is_some() {
            return Err("Another job is still running.".into());
        }
        state.running = Some(Arc::clone(&monitor));
        state.compressed.clear();
        state.last = None;
    }
    let job = Job {
        pdfium: find_pdfium(&app),
        app: app.clone(),
        monitor,
        place,
        sources: Mutex::new(Vec::new()),
    };
    let finished = tauri::async_runtime::spawn_blocking(move || {
        let (report, saved) = work(&job)?;
        let sources = job.take_sources();
        let made = Made::from_job(&saved, &report, &sources);
        Ok::<_, String>((report, saved, made))
    })
    .await;
    let jobs = app.state::<Jobs>();
    let mut state = jobs.lock();
    state.running = None;
    let (report, saved, made) = finished.map_err(|_| "The job stopped unexpectedly.".to_string())??;
    state.last = made;
    state.saved = saved;
    Ok(report)
}

fn find_pdfium(app: &AppHandle) -> Option<PathBuf> {
    let path = app.path().resource_dir().ok()?.join(PDFIUM);
    path.is_file().then_some(path)
}

fn emit(app: &AppHandle, place: &Place, (step, done, total): (&'static str, usize, usize)) {
    let file = place.file.load(Ordering::Relaxed);
    let progress = Progress { step, done, total, file, files: place.files.load(Ordering::Relaxed) };
    if let Err(error) = app.emit(PROGRESS, progress) {
        eprintln!("progress was not delivered: {error}");
    }
}

impl Job {
    pub fn progress(&self, step: &'static str, done: usize, total: usize) {
        emit(&self.app, &self.place, (step, done, total));
    }

    pub fn start_file(&self, file: usize, files: usize) -> Result<(), String> {
        self.monitor.check().map_err(message)?;
        self.place.file.store(file, Ordering::Relaxed);
        self.place.files.store(files, Ordering::Relaxed);
        self.progress("combine", 0, 0);
        Ok(())
    }

    pub fn source(&self, file: usize) -> Result<PathBuf, String> {
        let path =
            self.app.state::<Files>().path(file).ok_or_else(|| "The file is not open.".to_string())?;
        let mut sources = self.sources.lock().unwrap_or_else(PoisonError::into_inner);
        if !sources.contains(&path) {
            sources.push(path.clone());
        }
        Ok(path)
    }

    fn take_sources(&self) -> Vec<PathBuf> {
        std::mem::take(&mut self.sources.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Fails with an explanation if the result does not match its sources.
    pub fn check(
        &self,
        sources: &[PathBuf],
        pdf: &[u8],
        mut options: VerifyOptions,
    ) -> Result<VerifyReport, String> {
        options.pdfium.clone_from(&self.pdfium);
        let check = verify(sources, pdf, &options, &self.monitor).map_err(message)?;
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
            format!(
                "{} is locked. Remove its password with Unlock PDF, then add it again.",
                file_name(&path)
            )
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
