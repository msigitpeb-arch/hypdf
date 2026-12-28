use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use mupdf::pdf::PdfDocument;
use mupdf::Context;

use super::page::render;
use super::Difference;
use crate::monitor::Monitor;
use crate::{EngineError, Result};

/// A few heavy pages set the pace, and each worker holds both files in memory.
const MAX_WORKERS: usize = 4;

/// How the given pages differ between two versions of a file, as MuPDF draws them.
pub fn compare_drawings(
    before: &[u8],
    after: &[u8],
    pages: &[i32],
    monitor: &Monitor,
) -> Result<Vec<(i32, Difference)>> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(pages.len()));
    let work = || -> Result<()> {
        Context::get().disable_icc();
        while let Some(&page) = pages.get(next.fetch_add(1, Ordering::Relaxed)) {
            monitor.check()?;
            let difference = Difference::between(&draw(before, page)?, &draw(after, page)?);
            done.lock().map_err(|_| crashed())?.push((page, difference));
        }
        Ok(())
    };
    let cores = std::thread::available_parallelism()?.get();
    std::thread::scope(|scope| {
        let workers = cores.min(MAX_WORKERS).min(pages.len());
        let handles: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        handles.into_iter().try_for_each(|handle| handle.join().map_err(|_| crashed())?)
    })?;
    done.into_inner().map_err(|_| crashed())
}

/// Opens the file anew: MuPDF would scale a picture from the size an earlier page left in its
/// cache.
fn draw(pdf: &[u8], page: i32) -> Result<Vec<u8>> {
    render(&PdfDocument::from_bytes(pdf)?.load_pdf_page(page)?, None)
}

fn crashed() -> EngineError {
    EngineError::Invalid("PDF worker crashed".into())
}
