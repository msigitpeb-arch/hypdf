mod bookmarks;
mod page;
mod pairs;
mod pdfium;
mod pixels;
mod redraw;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use mupdf::pdf::PdfDocument;

use crate::arrange::PagePick;
use crate::document::{authenticate, open_with};
use crate::edit::EditedPages;
use crate::monitor::{Monitor, Step};
use crate::{EngineError, Result};

use pairs::{match_pages, PagePair, Places};
use pixels::Allowance;
pub use pixels::Difference;
pub(crate) use redraw::compare_drawings;

const MAX_WORKERS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    PageCount,
    Bookmarks,
    PageSize,
    Text,
    Links,
    Fonts,
    Annotations,
    Appearance(Renderer),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Renderer {
    MuPdf,
    Pdfium,
}

#[derive(Debug, Clone)]
pub struct Issue {
    /// Zero-based page of the result; `None` for the document as a whole.
    pub page: Option<usize>,
    pub check: Check,
}

#[derive(Debug, Default)]
pub struct VerifyOptions {
    /// Pages with re-encoded scans: small pixel differences are expected there.
    pub changed_pages: BTreeSet<usize>,
    /// Scans may be blurry, so larger differences are expected on the changed pages.
    pub blurry: bool,
    /// Unused glyphs were removed: compare font names only, not the embedded data.
    pub fonts_repacked: bool,
    /// How the result was put together, when it is not simply all pages of all sources.
    pub picks: Option<Vec<PagePick>>,
    /// Places of added empty pages; the picks fill the others.
    pub blanks: BTreeSet<usize>,
    /// What was edited: only these parts of a page may differ.
    pub edited: EditedPages,
    /// Opens the sources or the result, whichever is locked.
    pub password: Option<String>,
    /// PDFium library for the second renderer; skipped when absent.
    pub pdfium: Option<PathBuf>,
}

#[derive(Debug, Default)]
pub struct VerifyReport {
    pub pages: usize,
    pub identical_pages: usize,
    /// Whether every page was also compared with PDFium.
    pub pdfium_checked: bool,
    pub issues: Vec<Issue>,
    /// Pages of the result where added text is on top of something.
    pub covered: Vec<usize>,
    /// Largest visual differences first.
    pub differences: Vec<(usize, Difference)>,
}

impl VerifyReport {
    pub fn passed(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Compares every page of `result` with the source page it came from.
pub fn verify(
    sources: &[PathBuf],
    result: &[u8],
    options: &VerifyOptions,
    monitor: &Monitor,
) -> Result<VerifyReport> {
    let mut report = VerifyReport::default();
    let pairs = match_pages(sources, result, options, &mut report)?;
    report.pages = pairs.len();
    if report.issues.iter().any(|i| i.check == Check::PageCount) {
        return Ok(report);
    }
    let (checked, second) = std::thread::scope(|scope| {
        let second = scope.spawn(|| match &options.pdfium {
            Some(library) => {
                let job = pdfium::Job { sources, result, pairs: &pairs, options };
                pdfium::compare(library, &job, monitor).map(Some)
            }
            None => Ok(None),
        });
        let job = Job { sources, result, pairs: &pairs, options, monitor };
        (job.check_pages(), second.join())
    });
    monitor.check()?;
    let second = second.map_err(|_| EngineError::Pdfium("renderer crashed".into()))??;
    report.pdfium_checked = second.as_ref().is_some_and(|all| all.iter().all(Option::is_some));
    let checked = checked?;
    for (place, outcome) in checked.iter().enumerate() {
        let index = pairs[place].result;
        let allowed = options.changed_pages.contains(&index).then_some(if options.blurry {
            Allowance::BLURRY
        } else {
            Allowance::READABLE
        });
        report.issues.extend(outcome.failed.iter().map(|c| Issue { page: Some(index), check: *c }));
        if outcome.covers {
            report.covered.push(index);
        }
        let mut worst = outcome.difference;
        note_appearance(&mut report, index, Renderer::MuPdf, worst, allowed);
        if let Some(other) = second.as_ref().and_then(|s| s[place]) {
            note_appearance(&mut report, index, Renderer::Pdfium, other, allowed);
            worst = worst.max(other);
        }
        if worst.is_identical() {
            report.identical_pages += 1;
        } else {
            report.differences.push((index, worst));
        }
    }
    report.differences.sort_by(|a, b| b.1.rms.total_cmp(&a.1.rms));
    Ok(report)
}

fn note_appearance(
    report: &mut VerifyReport,
    page: usize,
    renderer: Renderer,
    difference: Difference,
    allowed: Option<Allowance>,
) {
    if !(difference.is_identical() || allowed.is_some_and(|most| difference.is_within(most))) {
        report.issues.push(Issue { page: Some(page), check: Check::Appearance(renderer) });
    }
}

struct Job<'a> {
    sources: &'a [PathBuf],
    result: &'a [u8],
    pairs: &'a [PagePair],
    options: &'a VerifyOptions,
    monitor: &'a Monitor,
}

type Outcomes = Mutex<Vec<(usize, page::Outcome)>>;

impl Job<'_> {
    fn check_pages(&self) -> Result<Vec<page::Outcome>> {
        let next = AtomicUsize::new(0);
        let done = Mutex::new(Vec::with_capacity(self.pairs.len()));
        let places = Places::new(self.pairs);
        let cores = std::thread::available_parallelism()?.get();
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..cores.min(MAX_WORKERS).min(self.pairs.len()))
                .map(|_| scope.spawn(|| self.run_worker(&places, &next, &done)))
                .collect();
            for handle in handles {
                handle
                    .join()
                    .map_err(|_| EngineError::Invalid("verify worker crashed".into()))??;
            }
            Ok::<_, EngineError>(())
        })?;
        let mut outcomes = done.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner());
        outcomes.sort_by_key(|(index, _)| *index);
        Ok(outcomes.into_iter().map(|(_, outcome)| outcome).collect())
    }

    fn run_worker(&self, places: &Places, next: &AtomicUsize, done: &Outcomes) -> Result<()> {
        let password = self.options.password.as_deref();
        let mut merged = PdfDocument::from_bytes(self.result)?;
        authenticate(&mut merged, password)?;
        let checker = page::Checker::new(&merged, places, self.options);
        let mut current: Option<(usize, PdfDocument)> = None;
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(pair) = self.pairs.get(index) else {
                return Ok(());
            };
            let source = match current.take() {
                Some((file, doc)) if file == pair.file => doc,
                _ => open_with(&self.sources[pair.file], password)?,
            };
            let mut outcome = checker.compare(&source, *pair)?;
            let may_differ = self.options.changed_pages.contains(&pair.result);
            if !may_differ && !outcome.difference.is_identical() {
                outcome = self.compare_afresh(places, *pair)?;
            }
            current = Some((pair.file, source));
            let mut done = done.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            done.push((index, outcome));
            self.monitor.report(Step::Check, done.len(), self.pairs.len())?;
        }
    }

    /// MuPDF scales a picture from whatever size an earlier page left in its cache, so equal
    /// pages can look different. Newly opened files have nothing cached.
    fn compare_afresh(&self, places: &Places, pair: PagePair) -> Result<page::Outcome> {
        let password = self.options.password.as_deref();
        let mut merged = PdfDocument::from_bytes(self.result)?;
        authenticate(&mut merged, password)?;
        let source = open_with(&self.sources[pair.file], password)?;
        page::Checker::new(&merged, places, self.options).compare(&source, pair)
    }
}
