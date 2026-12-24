use std::path::{Path, PathBuf};

use pdfium_render::prelude::*;

use super::pairs::PagePair;
use super::Difference;
use crate::{EngineError, Result};

/// PDF points to pixels: 90 dpi.
const SCALE: f32 = 1.25;

impl From<PdfiumError> for EngineError {
    fn from(e: PdfiumError) -> Self {
        Self::Pdfium(format!("{e:?}"))
    }
}

/// Rotated and cropped pages are left to the main renderer.
pub fn compare(
    library: &Path,
    sources: &[PathBuf],
    result: &[u8],
    pairs: &[PagePair],
) -> Result<Vec<Option<Difference>>> {
    let pdfium = Pdfium::new(Pdfium::bind_to_library(library)?);
    let merged = pdfium.load_pdf_from_byte_slice(result, None)?;
    let mut differences = vec![None; pairs.len()];
    for (file, path) in sources.iter().enumerate() {
        let source = pdfium.load_pdf_from_file(path, None)?;
        for pair in pairs.iter().filter(|p| p.file == file && p.edit.is_none()) {
            let before = render(&source, pair.page)?;
            let after = render(&merged, pair.result)?;
            differences[pair.result] = Some(Difference::between(&before, &after));
        }
    }
    Ok(differences)
}

fn render(doc: &PdfDocument<'_>, page: usize) -> Result<Vec<u8>> {
    let config = PdfRenderConfig::new().scale_page_by_factor(SCALE);
    let page = doc.pages().get(page as _)?;
    let bitmap = page.render_with_config(&config)?;
    Ok(bitmap.as_raw_bytes())
}
