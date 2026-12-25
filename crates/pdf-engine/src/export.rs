use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use image::codecs::jpeg::{JpegEncoder, PixelDensity};
use image::RgbImage;
use rayon::prelude::*;

use crate::monitor::{Monitor, Step};
use crate::preview::Preview;
use crate::{EngineError, Result};

const JPEG_QUALITY: u8 = 92;
/// Larger pages would need too much memory, and few programs could open them.
const MOST_PIXELS: f32 = 100e6;
const LONGEST_SIDE: f32 = 65_000.0;
const POINTS_PER_INCH: f32 = 72.0;
const INCHES_PER_METRE: f32 = 39.37;
/// How far a JPEG may be from the drawn page, on average for each colour of a pixel.
const JPEG_LOSS: u64 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Jpeg,
    Png,
}

#[derive(Debug, Clone, Copy)]
pub struct Picture {
    pub format: Format,
    pub dpi: u16,
}

/// Draws pages as images and hands each to `save` with its place in `pages`.
/// Every image is read again and compared with the drawn page first.
pub fn pages_to_images<T: Send>(
    path: &Path,
    pages: &[usize],
    picture: Picture,
    monitor: &Monitor,
    save: impl Fn(usize, Vec<u8>) -> Result<T> + Sync,
) -> Result<Vec<T>> {
    let done = AtomicUsize::new(0);
    let share = pages.len().div_ceil(rayon::current_num_threads()).max(1);
    let shares: Vec<Vec<T>> = pages
        .par_chunks(share)
        .enumerate()
        .map(|(number, chunk)| {
            let preview = Preview::open(path)?;
            let convert = |(index, page): (usize, &usize)| {
                monitor.report(Step::Draw, done.load(Ordering::Relaxed), pages.len())?;
                let saved = save(number * share + index, image_of(&preview, *page, picture)?)?;
                done.fetch_add(1, Ordering::Relaxed);
                Ok(saved)
            };
            chunk.iter().enumerate().map(convert).collect()
        })
        .collect::<Result<_>>()?;
    Ok(shares.into_iter().flatten().collect())
}

fn image_of(preview: &Preview, page: usize, picture: Picture) -> Result<Vec<u8>> {
    let scale = f32::from(picture.dpi) / POINTS_PER_INCH;
    let (width, height) = preview.page_size(page)?;
    let (width, height) = (width * scale, height * scale);
    if width * height > MOST_PIXELS || width.max(height) > LONGEST_SIDE {
        let text = format!(
            "page {} is too large for {} DPI. Choose a lower sharpness",
            page + 1,
            picture.dpi
        );
        return Err(EngineError::Invalid(text));
    }
    let drawn = preview.draw(page, scale)?;
    let encoded = match picture.format {
        Format::Jpeg => jpeg(&drawn, picture.dpi)?,
        Format::Png => png(&drawn, picture.dpi)?,
    };
    if !shows(&encoded, &drawn, picture.format)? {
        let text = format!("the image of page {} does not match the page", page + 1);
        return Err(EngineError::Invalid(text));
    }
    Ok(encoded)
}

fn jpeg(image: &RgbImage, dpi: u16) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY);
    encoder.set_pixel_density(PixelDensity::dpi(dpi));
    encoder.encode_image(image).map_err(codec)?;
    Ok(out)
}

fn png(image: &RgbImage, dpi: u16) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let per_metre = (f32::from(dpi) * INCHES_PER_METRE).round() as u32;
    let unit = png::Unit::Meter;
    encoder.set_pixel_dims(Some(png::PixelDimensions { xppu: per_metre, yppu: per_metre, unit }));
    let mut writer = encoder.write_header().map_err(codec)?;
    writer.write_image_data(image.as_raw()).map_err(codec)?;
    writer.finish().map_err(codec)?;
    Ok(out)
}

fn shows(encoded: &[u8], drawn: &RgbImage, format: Format) -> Result<bool> {
    let read = image::load_from_memory(encoded).map_err(codec)?.into_rgb8();
    if read.dimensions() != drawn.dimensions() {
        return Ok(false);
    }
    let pairs = read.as_raw().iter().zip(drawn.as_raw());
    let difference: u64 = pairs.map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
    Ok(match format {
        Format::Jpeg => difference <= JPEG_LOSS * drawn.as_raw().len() as u64,
        Format::Png => difference == 0,
    })
}

fn codec(error: impl std::fmt::Display) -> EngineError {
    EngineError::Codec(error.to_string())
}
