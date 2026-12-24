mod bookmarks;
mod page;
mod pdfium;
mod pixels;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use mupdf::pdf::PdfDocument;

use crate::document::open;
use crate::{EngineError, Result};

pub use pixels::Difference;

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
    /// Unused glyphs were removed: compare font names only, not the embedded data.
    pub fonts_repacked: bool,
    /// PDFium library for the second renderer; skipped when absent.
    pub pdfium: Option<PathBuf>,
}

#[derive(Debug, Default)]
pub struct VerifyReport {
    pub pages: usize,
    pub identical_pages: usize,
    pub pdfium_checked: bool,
    pub issues: Vec<Issue>,
    /// Largest visual differences first.
    pub differences: Vec<(usize, Difference)>,
}

impl VerifyReport {
    pub fn passed(&self) -> bool {
        self.issues.is_empty()
    }
}

#[derive(Debug, Clone, Copy)]
struct PagePair {
    file: usize,
    page: usize,
    result: usize,
}

/// Compares every page of `result` with the source page it came from.
pub fn verify(sources: &[PathBuf], result: &[u8], options: &VerifyOptions) -> Result<VerifyReport> {
    let mut report = VerifyReport::default();
    let pairs = match_pages(sources, result, &mut report)?;
    report.pages = pairs.len();
    if report.issues.iter().any(|i| i.check == Check::PageCount) {
        return Ok(report);
    }
    let (checked, second) = std::thread::scope(|scope| {
        let second = scope.spawn(|| match &options.pdfium {
            Some(library) => pdfium::compare(library, sources, result, &pairs).map(Some),
            None => Ok(None),
        });
        (check_pages(sources, result, &pairs, options.fonts_repacked), second.join())
    });
    let second = second.map_err(|_| EngineError::Pdfium("renderer crashed".into()))??;
    report.pdfium_checked = second.is_some();
    let checked = checked?;
    for (index, outcome) in checked.iter().enumerate() {
        let allowed = options.changed_pages.contains(&index);
        report.issues.extend(outcome.failed.iter().map(|c| Issue { page: Some(index), check: *c }));
        let mut worst = outcome.difference;
        note_appearance(&mut report, index, Renderer::MuPdf, worst, allowed);
        if let Some(other) = second.as_ref().map(|s| s[index]) {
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
    allowed: bool,
) {
    if !(difference.is_identical() || allowed && difference.is_small()) {
        report.issues.push(Issue { page: Some(page), check: Check::Appearance(renderer) });
    }
}

fn match_pages(
    sources: &[PathBuf],
    result: &[u8],
    report: &mut VerifyReport,
) -> Result<Vec<PagePair>> {
    let merged = PdfDocument::from_bytes(result)?;
    let mut pairs = Vec::new();
    let mut starts = Vec::with_capacity(sources.len());
    for (file, path) in sources.iter().enumerate() {
        starts.push(pairs.len());
        let count = usize::try_from(open(path)?.page_count()?).unwrap_or(0);
        for page in 0..count {
            pairs.push(PagePair { file, page, result: pairs.len() });
        }
    }
    if usize::try_from(merged.page_count()?).unwrap_or(0) != pairs.len() {
        report.issues.push(Issue { page: None, check: Check::PageCount });
    } else if !bookmarks::preserved(sources, &starts, &merged)? {
        report.issues.push(Issue { page: None, check: Check::Bookmarks });
    }
    Ok(pairs)
}

fn check_pages(
    sources: &[PathBuf],
    result: &[u8],
    pairs: &[PagePair],
    fonts_repacked: bool,
) -> Result<Vec<page::Outcome>> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(pairs.len()));
    let workers = std::thread::available_parallelism()?.get().min(MAX_WORKERS).min(pairs.len());
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let merged = PdfDocument::from_bytes(result)?;
                    let checker = page::Checker::new(&merged, fonts_repacked);
                    run_worker(sources, checker, pairs, &next, &done)
                })
            })
            .collect();
        for handle in handles {
            handle.join().map_err(|_| EngineError::Invalid("verify worker crashed".into()))??;
        }
        Ok::<_, EngineError>(())
    })?;
    let mut outcomes = done.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner());
    outcomes.sort_by_key(|(index, _)| *index);
    Ok(outcomes.into_iter().map(|(_, outcome)| outcome).collect())
}

fn run_worker(
    sources: &[PathBuf],
    checker: page::Checker<'_>,
    pairs: &[PagePair],
    next: &AtomicUsize,
    done: &Mutex<Vec<(usize, page::Outcome)>>,
) -> Result<()> {
    let mut current: Option<(usize, PdfDocument)> = None;
    loop {
        let index = next.fetch_add(1, Ordering::Relaxed);
        let Some(pair) = pairs.get(index) else {
            return Ok(());
        };
        let source = match current.take() {
            Some((file, doc)) if file == pair.file => doc,
            _ => open(Path::new(&sources[pair.file]))?,
        };
        let outcome = checker.compare(&source, *pair)?;
        current = Some((pair.file, source));
        done.lock().unwrap_or_else(|p| p.into_inner()).push((index, outcome));
    }
}
