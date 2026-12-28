mod jpx;
mod ladder;
mod lossless;
mod masks;
mod png_filter;
mod quality;
mod scans;
mod score;
mod shapes;
mod target;
mod twins;

use std::collections::BTreeSet;
use std::path::Path;

use crate::document::{open, parse, with_large_stack};
use crate::monitor::Monitor;
use crate::{EngineError, Result};

pub(crate) use lossless::repack;
pub use quality::Preset;
pub use target::{ImageQuality, Outcome};

/// What the size limit applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    Pdf,
    Zip,
}

#[derive(Debug, Clone, Copy)]
pub struct SizeLimit {
    pub bytes: usize,
    pub container: Container,
}

#[derive(Debug)]
pub struct Compressed {
    pub pdf: Vec<u8>,
    pub outcome: Outcome,
    /// Worst first.
    pub images: Vec<ImageQuality>,
    /// Zero-based pages whose outlines were shared or photo masks reduced.
    pub redrawn_pages: BTreeSet<usize>,
}

impl Compressed {
    fn unchanged(pdf: Vec<u8>, bytes: usize) -> Self {
        let outcome = Outcome::Lossless { bytes };
        Self { pdf, outcome, images: Vec::new(), redrawn_pages: BTreeSet::new() }
    }

    /// Zero-based pages that may differ slightly from the source.
    pub fn changed_pages(&self) -> BTreeSet<usize> {
        let scans = self.images.iter().flat_map(|i| i.pages.iter().copied());
        scans.chain(self.redrawn_pages.iter().copied()).collect()
    }

    /// Whether scans went below the quality at which small text surely stays readable.
    pub fn is_blurry(&self) -> bool {
        self.images.first().is_some_and(|image| image.score < quality::READABLE_SCORE)
    }

    /// Bytes of everything but re-encoded scans and photos.
    pub fn kept_bytes(&self) -> usize {
        let (Outcome::Lossless { bytes }
        | Outcome::Reached { bytes }
        | Outcome::TooLarge { bytes }) = self.outcome;
        bytes.saturating_sub(self.images.iter().map(|image| image.bytes).sum())
    }
}

/// Every decoded stream stays byte-identical; only its packing changes.
pub fn lossless(path: &Path) -> Result<Vec<u8>> {
    let source = std::fs::read(path)?;
    let packed = with_large_stack(|| lossless::repack(open(path)?, &Monitor::silent()))?;
    Ok(smaller(packed, source))
}

/// The same for a PDF that is not saved yet.
pub fn lossless_bytes(pdf: Vec<u8>, monitor: &Monitor) -> Result<Vec<u8>> {
    let packed = with_large_stack(|| lossless::repack(parse(&pdf)?, monitor))?;
    Ok(smaller(packed, pdf))
}

fn smaller(packed: Vec<u8>, source: Vec<u8>) -> Vec<u8> {
    if packed.len() < source.len() {
        packed
    } else {
        source
    }
}

/// Goes only as far as the limit requires: repack without loss, then drop unused font data
/// and share repeated outlines, and only then re-encode scans and photos.
pub fn to_limit(pdf: &[u8], limit: SizeLimit, monitor: &Monitor) -> Result<Compressed> {
    with_large_stack(|| target::fit(repack_open(pdf, monitor)?, limit, monitor))
}

/// Drops unused font data, and stores scans and photos at the quality of `preset`.
pub fn to_preset(
    pdf: &[u8],
    preset: Preset,
    container: Container,
    monitor: &Monitor,
) -> Result<Compressed> {
    with_large_stack(|| {
        target::at_quality(repack_open(pdf, monitor)?, preset.quality(), container, monitor)
    })
}

fn repack_open(pdf: &[u8], monitor: &Monitor) -> Result<Vec<u8>> {
    let doc = parse(pdf)?;
    if doc.needs_password()? || doc.page_count()? == 0 {
        return Err(EngineError::Invalid("the PDF is locked or has no pages".into()));
    }
    lossless::repack(doc, monitor)
}
