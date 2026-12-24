use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use mupdf::pdf::{PdfDocument, PdfObject};
use rayon::prelude::*;

use super::ladder::{Ladder, Variant};
use super::{jpx, lossless, masks, scans, shapes, Compressed, Container, SizeLimit};
use crate::document::to_bytes;
use crate::monitor::{Monitor, Step};
use crate::native;
use crate::package::zip_bytes;
use crate::{EngineError, Result};

/// Above the weakest pages of a package that was checked by eye and accepted. Look at the
/// worst areas before lowering it: verification alone does not notice blurred small text.
const MIN_SCORE: f32 = 0.85;
const MAX_SCORE: f32 = 0.998;
const SEARCH_STEPS: usize = 12;
/// Stop once the result fills this share of the limit.
const CLOSE_ENOUGH: f32 = 0.997;
const MAX_BUILDS: usize = 6;
const FIRST_STEP: f32 = 0.001;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The limit was met without touching any pixel.
    Lossless {
        bytes: usize,
    },
    Reached {
        bytes: usize,
    },
    /// The limit would need visible blur; the result is the smallest acceptable one.
    TooLarge {
        bytes: usize,
    },
}

#[derive(Debug, Clone)]
pub struct ImageQuality {
    pub pages: Vec<usize>,
    pub score: f32,
    pub bytes: usize,
}

type Choice<'a> = Vec<(&'a Ladder<'a>, &'a Variant)>;

pub fn fit(packed: Vec<u8>, limit: SizeLimit, monitor: &Monitor) -> Result<Compressed> {
    let bytes = measure(&packed, limit.container)?;
    if bytes <= limit.bytes {
        return Ok(Compressed {
            pdf: packed,
            outcome: Outcome::Lossless { bytes },
            images: Vec::new(),
            redrawn_pages: BTreeSet::new(),
        });
    }
    let (mut tidied, mut redrawn_pages) = tidy(&packed, limit.container)?;
    let mut size = measure(&tidied, limit.container)?;
    if size >= bytes {
        (tidied, redrawn_pages, size) = (packed, BTreeSet::new(), bytes);
    }
    let bytes = size;
    let (pdf, outcome, images) = if bytes <= limit.bytes {
        (tidied, Outcome::Reached { bytes }, Vec::new())
    } else {
        fit_scans(&tidied, bytes, limit, monitor)?
    };
    Ok(Compressed { pdf, outcome, images, redrawn_pages })
}

fn tidy(packed: &[u8], container: Container) -> Result<(Vec<u8>, BTreeSet<usize>)> {
    let mut doc = PdfDocument::from_bytes(&native::subset_fonts(packed)?)?;
    let mut redrawn = shapes::share(&mut doc)?;
    redrawn.extend(masks::shrink(&doc)?);
    let doc = lossless::images_to_jpx(doc)?;
    Ok((write(&doc, container)?, redrawn))
}

fn fit_scans(
    packed: &[u8],
    total: usize,
    limit: SizeLimit,
    monitor: &Monitor,
) -> Result<(Vec<u8>, Outcome, Vec<ImageQuality>)> {
    let scans = scans::collect(&PdfDocument::from_bytes(packed)?)?;
    let ladders: Vec<Ladder<'_>> = scans.par_iter().filter_map(Ladder::new).collect();
    probe(&ladders, monitor)?;
    let mut budget = limit.bytes;
    let mut ceiling = MAX_SCORE;
    let mut step = FIRST_STEP;
    let mut best: Option<Fitted> = None;
    for attempt in 1..=MAX_BUILDS {
        monitor.report(Step::Fit, attempt, MAX_BUILDS)?;
        let score = highest_score(&ladders, total, budget).min(ceiling);
        let choice = at_least(&ladders, score);
        let pdf = build(packed, &choice, limit.container)?;
        let bytes = measure(&pdf, limit.container)?;
        let fits = bytes <= limit.bytes;
        if best.as_ref().is_none_or(|b| b.is_worse_than(bytes, limit.bytes)) {
            best = Some(Fitted { pdf, bytes, images: qualities(&choice) });
        }
        let close = fits && bytes as f32 >= limit.bytes as f32 * CLOSE_ENOUGH;
        if close || (fits && score >= ceiling - 0.001) || (!fits && score <= MIN_SCORE) {
            break;
        }
        if !fits {
            // Quality moves in whole levels, so a tiny correction may change nothing.
            ceiling = (score - step).max(MIN_SCORE);
            step *= 2.0;
        }
        budget = (budget + limit.bytes).saturating_sub(bytes + limit.bytes / 1000);
    }
    let Fitted { pdf, bytes, images } =
        best.ok_or_else(|| EngineError::Invalid("no result was built".into()))?;
    let reached = bytes <= limit.bytes;
    let outcome = if reached { Outcome::Reached { bytes } } else { Outcome::TooLarge { bytes } };
    Ok((pdf, outcome, images))
}

fn probe(ladders: &[Ladder<'_>], monitor: &Monitor) -> Result<()> {
    let done = AtomicUsize::new(0);
    ladders.par_iter().try_for_each(|ladder| {
        monitor.check()?;
        ladder.probe();
        let done = done.fetch_add(1, Ordering::Relaxed) + 1;
        monitor.report(Step::Compress, done, ladders.len())
    })
}

struct Fitted {
    pdf: Vec<u8>,
    bytes: usize,
    images: Vec<ImageQuality>,
}

impl Fitted {
    /// Within the limit a larger file has better quality; above it a smaller one is closer.
    fn is_worse_than(&self, bytes: usize, limit: usize) -> bool {
        match (self.bytes <= limit, bytes <= limit) {
            (true, fits) => fits && bytes > self.bytes,
            (false, fits) => fits || bytes < self.bytes,
        }
    }
}

/// Inside a zip, small streams pack better when the zip compresses them together.
fn write(doc: &PdfDocument, container: Container) -> Result<Vec<u8>> {
    let compress = container == Container::Pdf;
    native::pack_objects(&to_bytes(doc, compress)?, compress)
}

fn measure(pdf: &[u8], container: Container) -> Result<usize> {
    Ok(match container {
        Container::Pdf => pdf.len(),
        Container::Zip => zip_bytes("document.pdf", pdf)?.len(),
    })
}

/// The highest common quality whose expected size still fits the budget.
fn highest_score(ladders: &[Ladder<'_>], total: usize, budget: usize) -> f32 {
    let original: usize = ladders.iter().map(|l| l.scan.stored).sum();
    let expected = |score: f32| {
        total.saturating_sub(original) + ladders.iter().map(|l| l.estimate(score)).sum::<usize>()
    };
    let (mut low, mut high) = (MIN_SCORE, MAX_SCORE);
    for _ in 0..SEARCH_STEPS {
        let middle = (low + high) / 2.0;
        if expected(middle) <= budget {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

fn at_least<'a>(ladders: &'a [Ladder<'a>], score: f32) -> Choice<'a> {
    ladders.par_iter().filter_map(|l| Some((l, l.reaching(score)?))).collect()
}

fn build(packed: &[u8], choice: &Choice<'_>, container: Container) -> Result<Vec<u8>> {
    let doc = PdfDocument::from_bytes(packed)?;
    for (ladder, variant) in choice {
        let mut object = doc.new_indirect(ladder.scan.number, 0)?;
        jpx::store(&mut object, &variant.data)?;
        object.dict_put("Width", PdfObject::new_int(ladder.size.0 as i32)?)?;
        object.dict_put("Height", PdfObject::new_int(ladder.size.1 as i32)?)?;
    }
    write(&doc, container)
}

fn qualities(choice: &Choice<'_>) -> Vec<ImageQuality> {
    let mut images: Vec<_> = choice
        .iter()
        .map(|(ladder, variant)| ImageQuality {
            pages: ladder.scan.pages.clone(),
            score: variant.score,
            bytes: variant.data.len(),
        })
        .collect();
    images.sort_by(|a, b| a.score.total_cmp(&b.score));
    images
}
