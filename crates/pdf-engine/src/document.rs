use std::path::Path;

use mupdf::pdf::{PdfDocument, PdfWriteOptions};

use crate::{EngineError, Result};

/// MuPDF recurses along long object chains (outlines, linked annotations); the default
/// thread stack overflows on large documents.
const WORKER_STACK: usize = 256 * 1024 * 1024;

pub fn open(path: &Path) -> Result<PdfDocument> {
    let doc = parse(&std::fs::read(path)?)?;
    if doc.needs_password()? {
        return Err(EngineError::PasswordRequired(path.to_path_buf()));
    }
    if doc.page_count()? == 0 {
        return Err(EngineError::Invalid(format!("no pages in {}", path.display())));
    }
    Ok(doc)
}

/// Reads every object once. MuPDF repairs a damaged file when it meets the damage and drops
/// all edits made until then, so that must happen before the first edit.
pub fn parse(bytes: &[u8]) -> Result<PdfDocument> {
    let doc = PdfDocument::from_bytes(bytes)?;
    for number in 1..i32::try_from(doc.xref_len()?).unwrap_or(i32::MAX) {
        if doc.new_indirect(number, 0)?.resolve().is_err() {
            break;
        }
    }
    Ok(doc)
}

/// Merging equal objects compares each with all others, so it happens once, on merging.
const MERGE_DUPLICATES: i32 = 3;
const DROP_UNUSED: i32 = 1;

pub fn to_bytes_merging_duplicates(doc: &PdfDocument) -> Result<Vec<u8>> {
    write(doc, MERGE_DUPLICATES, true)
}

/// Without `compress`, streams that have no filter stay as they are.
pub fn to_bytes(doc: &PdfDocument, compress: bool) -> Result<Vec<u8>> {
    write(doc, DROP_UNUSED, compress)
}

fn write(doc: &PdfDocument, garbage: i32, compress: bool) -> Result<Vec<u8>> {
    let mut options = PdfWriteOptions::default();
    options
        .set_garbage_level(garbage)
        .set_compress(compress)
        .set_compress_images(compress)
        .set_compress_fonts(compress);
    let mut bytes = Vec::new();
    doc.write_to_with_options(&mut bytes, options)?;
    Ok(bytes)
}

pub fn with_large_stack<T: Send>(job: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(WORKER_STACK)
            .spawn_scoped(scope, job)?
            .join()
            .map_err(|_| EngineError::Invalid("PDF worker crashed".into()))?
    })
}
