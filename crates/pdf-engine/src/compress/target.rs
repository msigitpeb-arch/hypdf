use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use mupdf::pdf::{PdfDocument, PdfObject};
use rayon::prelude::*;

use super::ladder::{Ladder, Variant};
use super::quality::{Quality, READABLE_SCORE, STRAINED_SCORE};
use super::{jpx, lossless, masks, scans, shapes, Compressed, Container, SizeLimit};
use crate::document::to_bytes;
use crate::monitor::{Monitor, Step};
use crate::native;
use crate::package::zip_bytes;
use crate::{EngineError, Result};

/// A limit missed by more than this is worth blurrier scans.
const ACCEPTED_EXCESS: f32 = 1.15;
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
    /// Even blurrier scans would not reach the limit; the result is as close as is sensible.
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
        return Ok(Compressed::unchanged(packed, bytes));
    }
    let (doc, mut redrawn_pages) = tidy(&packed, limit.container)?;
    let doc = lossless::images_to_jpx(doc, &BTreeSet::new(), monitor)?;
    let mut tidied = write(&doc, limit.container)?;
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

fn tidy(packed: &[u8], container: Container) -> Result<(PdfDocument, BTreeSet<usize>)> {
    let mut doc = PdfDocument::from_bytes(&native::subset_fonts(packed)?)?;
    let mut redrawn = shapes::share(&mut doc, container)?;
    redrawn.extend(masks::shrink(&doc)?);
    Ok((doc, redrawn))
}

/// Stores everything at a fixed quality, whatever size that gives.
pub fn at_quality(
    packed: Vec<u8>,
    quality: Quality,
    container: Container,
    monitor: &Monitor,
) -> Result<Compressed> {
    let before = measure(&packed, container)?;
    let (doc, redrawn_pages) = tidy(&packed, container)?;
    let reencoded = scans::collect(&doc)?;
    let reencoded = reencoded.iter().filter(|s| s.pixels().is_some()).map(|s| s.number).collect();
    let tidied = write(&lossless::images_to_jpx(doc, &reencoded, monitor)?, container)?;
    let scans = scans::collect(&PdfDocument::from_bytes(&tidied)?)?;
    let ladders: Vec<_> = scans.par_iter().filter_map(|s| Ladder::new(s, quality)).collect();
    probe(&ladders, monitor)?;
    monitor.report(Step::Fit, 1, 1)?;
    let choice = at_least(&ladders, quality.score);
    let pdf = build(&tidied, &choice, container)?;
    let bytes = measure(&pdf, container)?;
    if bytes >= before {
        return Ok(Compressed::unchanged(packed, before));
    }
    let images = qualities(&choice);
    Ok(Compressed { pdf, outcome: Outcome::Reached { bytes }, images, redrawn_pages })
}

type Fit = (Vec<u8>, Outcome, Vec<ImageQuality>);

/// Keeps scans readable. Only if that misses the limit by far, they get blurrier, and no
/// more than it takes to come close.
fn fit_scans(packed: &[u8], total: usize, limit: SizeLimit, monitor: &Monitor) -> Result<Fit> {
    let scans = scans::collect(&PdfDocument::from_bytes(packed)?)?;
    let ladder = |scan| Ladder::new(scan, Quality::READABLE);
    let ladders: Vec<_> = scans.par_iter().filter_map(ladder).collect();
    probe(&ladders, monitor)?;
    let fitter = Fitter { packed, total, ladders: &ladders, container: limit.container, monitor };
    let mut best = fitter.fit(limit.bytes, READABLE_SCORE)?;
    let accepted = (limit.bytes as f32 * ACCEPTED_EXCESS) as usize;
    if best.bytes > accepted {
        best = fitter.fit(accepted, STRAINED_SCORE)?;
    }
    let Fitted { pdf, bytes, images } = best;
    let reached = bytes <= limit.bytes;
    let outcome = if reached { Outcome::Reached { bytes } } else { Outcome::TooLarge { bytes } };
    Ok((pdf, outcome, images))
}

struct Fitter<'a> {
    packed: &'a [u8],
    total: usize,
    ladders: &'a [Ladder<'a>],
    container: Container,
    monitor: &'a Monitor,
}

impl Fitter<'_> {
    /// The best quality from `floor` up that fits, or the smallest result if none does.
    fn fit(&self, limit: usize, floor: f32) -> Result<Fitted> {
        let mut budget = limit;
        let mut ceiling = MAX_SCORE;
        let mut step = FIRST_STEP;
        let mut best: Option<Fitted> = None;
        for attempt in 1..=MAX_BUILDS {
            self.monitor.report(Step::Fit, attempt, MAX_BUILDS)?;
            let score = self.highest_score(budget, floor).min(ceiling);
            let choice = at_least(self.ladders, score);
            let pdf = build(self.packed, &choice, self.container)?;
            let bytes = measure(&pdf, self.container)?;
            let fits = bytes <= limit;
            if best.as_ref().is_none_or(|b| b.is_worse_than(bytes, limit)) {
                best = Some(Fitted { pdf, bytes, images: qualities(&choice) });
            }
            let close = fits && bytes as f32 >= limit as f32 * CLOSE_ENOUGH;
            if close || (fits && score >= ceiling - 0.001) || (!fits && score <= floor) {
                break;
            }
            if !fits {
                // Quality moves in whole levels, so a tiny correction may change nothing.
                ceiling = (score - step).max(floor);
                step *= 2.0;
            }
            budget = (budget + limit).saturating_sub(bytes + limit / 1000);
        }
        best.ok_or_else(|| EngineError::Invalid("no result was built".into()))
    }

    /// The highest common quality whose expected size still fits the budget.
    fn highest_score(&self, budget: usize, floor: f32) -> f32 {
        let original: usize = self.ladders.iter().map(|l| l.scan.stored).sum();
        let expected = |score: f32| {
            self.total.saturating_sub(original)
                + self.ladders.iter().map(|l| l.estimate(score)).sum::<usize>()
        };
        let (mut low, mut high) = (floor, MAX_SCORE);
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
