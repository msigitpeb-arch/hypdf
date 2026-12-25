use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pdfium_render::prelude::*;

use super::pairs::PagePair;
use super::pixels::{blank, BLEND_ROUNDING};
use super::{Difference, VerifyOptions};
use crate::edit::EditedPage;
use crate::monitor::Monitor;
use crate::{EngineError, Result};

/// PDF points to pixels: 90 dpi.
const SCALE: f32 = 1.25;

/// The library can be loaded only once per process.
static PDFIUM: OnceLock<std::result::Result<Pdfium, String>> = OnceLock::new();

impl From<PdfiumError> for EngineError {
    fn from(e: PdfiumError) -> Self {
        Self::Pdfium(format!("{e:?}"))
    }
}

fn load(library: &Path) -> Result<&'static Pdfium> {
    let bind = || Pdfium::bind_to_library(library).map(Pdfium::new).map_err(|e| format!("{e:?}"));
    PDFIUM.get_or_init(bind).as_ref().map_err(|e| EngineError::Pdfium(e.clone()))
}

pub struct Job<'a> {
    pub sources: &'a [PathBuf],
    pub result: &'a [u8],
    pub pairs: &'a [PagePair],
    pub options: &'a VerifyOptions,
}

/// Rotated and cropped pages are left to the main renderer.
pub fn compare(
    library: &Path,
    job: &Job<'_>,
    monitor: &Monitor,
) -> Result<Vec<Option<Difference>>> {
    let Job { sources, result, pairs, options } = *job;
    let password = options.password.as_deref();
    let pdfium = load(library)?;
    let merged = pdfium.load_pdf_from_byte_slice(result, password)?;
    let mut differences = vec![None; pairs.len()];
    for (file, path) in sources.iter().enumerate() {
        let source = pdfium.load_pdf_from_file(path, password)?;
        let shown = |pair: &PagePair| pair.file == file && pair.edit.is_none();
        for (index, pair) in pairs.iter().enumerate().filter(|(_, pair)| shown(pair)) {
            monitor.check()?;
            let ignored = options.edited.get(&pair.result);
            let before = render(&source, pair.page, ignored)?;
            let after = render(&merged, pair.result, ignored)?;
            differences[index] = Some(match ignored {
                Some(_) => Difference::outside_edits(&before, &after, BLEND_ROUNDING),
                None => Difference::between(&before, &after),
            });
        }
    }
    Ok(differences)
}

fn render(doc: &PdfDocument<'_>, page: usize, ignored: Option<&EditedPage>) -> Result<Vec<u8>> {
    let config = PdfRenderConfig::new().scale_page_by_factor(SCALE);
    let page = doc.pages().get(page as _)?;
    let bitmap = page.render_with_config(&config)?;
    let mut pixels = bitmap.as_raw_bytes();
    if let Some(edited) = ignored {
        blank(&mut pixels, bitmap.width() as usize, bitmap.height() as usize, edited, SCALE);
    }
    Ok(pixels)
}
