use std::sync::OnceLock;

use image::imageops::FilterType;
use image::DynamicImage;
use rayon::prelude::*;

use super::jpx;
use super::quality::{Quality, READABLE_SCORE, STRAINED_SCORE};
use super::scans::Scan;
use super::score::Reference;
use crate::Result;

/// Encoder quality in dB.
const LOWEST: u8 = 22;
/// Photos look blotchy below this level.
const READABLE_LEVEL: usize = 6;
/// Below this level thin coloured lines turn grey and dashes run together.
const STRAINED_LEVEL: usize = 4;
const LEVELS: usize = 23;
const PROBES: [usize; 2] = [9, 15];
/// Resampling costs sharpness, so scans just above the wanted resolution keep theirs.
const RESAMPLE_ABOVE: f32 = 1.1;

pub struct Variant {
    pub score: f32,
    pub data: Vec<u8>,
}

/// The logarithms of error and size are close to straight lines over the levels.
struct Trend {
    error: f32,
    error_step: f32,
    size: f32,
    size_step: f32,
}

impl Trend {
    fn through(low: &Variant, high: &Variant) -> Option<Self> {
        let error = |v: &Variant| (1.0 - v.score).max(f32::EPSILON).ln();
        let size = |v: &Variant| (v.data.len() as f32).ln();
        let distance = (PROBES[1] - PROBES[0]) as f32;
        let error_step = (error(high) - error(low)) / distance;
        (error_step < 0.0).then(|| Self {
            error: error(low),
            error_step,
            size: size(low),
            size_step: (size(high) - size(low)) / distance,
        })
    }

    fn position(&self, score: f32) -> f32 {
        let wanted = ((1.0 - score).ln() - self.error) / self.error_step;
        (wanted + PROBES[0] as f32).clamp(lowest_level(score) as f32, (LEVELS - 1) as f32)
    }

    fn level(&self, score: f32) -> usize {
        self.position(score).round() as usize
    }

    fn size(&self, score: f32) -> usize {
        let steps = self.position(score) - PROBES[0] as f32;
        (self.size + steps * self.size_step).exp() as usize
    }
}

/// The encodings of one image at rising quality, made on demand because each is slow.
pub struct Ladder<'a> {
    pub scan: &'a Scan,
    pub size: (u32, u32),
    pixels: DynamicImage,
    reference: Reference,
    levels: [OnceLock<Option<Variant>>; LEVELS],
}

impl<'a> Ladder<'a> {
    /// `None` for images that must stay untouched.
    pub fn new(scan: &'a Scan, quality: Quality) -> Option<Self> {
        let pixels = scan.pixels()?;
        let dpi = printed_dpi(&pixels, scan.printed);
        let pixels = resample(pixels, dpi, quality.dpi);
        Some(Self {
            scan,
            size: (pixels.width(), pixels.height()),
            reference: Reference::new(&pixels, dpi),
            pixels,
            levels: [const { OnceLock::new() }; LEVELS],
        })
    }

    /// The smallest encoding that reaches `score`, or `None` if keeping the original is
    /// smaller or better. Two probes predict the level; its neighbours settle it.
    pub fn reaching(&self, score: f32) -> Option<&Variant> {
        let good = |level: usize| self.level(level).is_some_and(|v| v.score >= score);
        let lowest = lowest_level(score);
        let mut level = self.trend()?.level(score);
        while level < LEVELS && !good(level) {
            level += 1;
        }
        while level > lowest && good(level - 1) {
            level -= 1;
        }
        self.level(level).filter(|v| v.data.len() < self.scan.stored)
    }

    /// Makes the two encodings all predictions rest on; worth doing in parallel.
    pub fn probe(&self) {
        PROBES.into_par_iter().for_each(|level| {
            self.level(level);
        });
    }

    /// Expected size at `score`, without encoding.
    pub fn estimate(&self, score: f32) -> usize {
        self.trend().map_or(self.scan.stored, |t| t.size(score).min(self.scan.stored))
    }

    fn trend(&self) -> Option<Trend> {
        Trend::through(self.level(PROBES[0])?, self.level(PROBES[1])?)
    }

    fn level(&self, level: usize) -> Option<&Variant> {
        self.levels
            .get(level)?
            .get_or_init(|| self.encode(f32::from(LOWEST) + level as f32).ok())
            .as_ref()
    }

    fn encode(&self, quality: f32) -> Result<Variant> {
        let data = jpx::encode(&self.pixels, quality)?;
        let score = self.reference.score(&jpx::decode(&data)?);
        Ok(Variant { score, data })
    }
}

fn lowest_level(score: f32) -> usize {
    if score >= READABLE_SCORE {
        READABLE_LEVEL
    } else if score >= STRAINED_SCORE {
        STRAINED_LEVEL
    } else {
        0
    }
}

fn printed_dpi(pixels: &DynamicImage, printed: (f32, f32)) -> f32 {
    let dpi_x = pixels.width() as f32 / printed.0.max(1.0) * 72.0;
    let dpi_y = pixels.height() as f32 / printed.1.max(1.0) * 72.0;
    dpi_x.min(dpi_y)
}

fn resample(pixels: DynamicImage, dpi: f32, wanted: f32) -> DynamicImage {
    if dpi <= wanted * RESAMPLE_ABOVE {
        return pixels;
    }
    let scaled = |side: u32| ((side as f32 * wanted / dpi).round() as u32).max(1);
    let (width, height) = (scaled(pixels.width()), scaled(pixels.height()));
    pixels.resize_exact(width, height, FilterType::Lanczos3)
}
