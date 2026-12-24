use std::collections::BTreeSet;

use image::imageops::{resize, FilterType};
use image::GrayImage;
use mupdf::pdf::{PdfDocument, PdfObject};

use super::jpx;
use super::scans::{self, Scan};
use crate::object::{get, int, name_is};
use crate::Result;

/// Photos are stored at 150 dpi, so twice that keeps their soft edges exact on paper.
const MASK_DPI: f32 = 300.0;
const SHRINK_ABOVE: f32 = 330.0;

/// Reduces transparency masks of photos that hold far more detail than the photo will.
/// Logos and diagrams keep theirs. Returns the pages of the changed ones.
pub fn shrink(doc: &PdfDocument) -> Result<BTreeSet<usize>> {
    let mut pages = BTreeSet::new();
    for scan in scans::collect(doc)? {
        let Some(mut mask) = get(&doc.new_indirect(scan.number, 0)?, "SMask")? else {
            continue;
        };
        if is_plain(&mask)? && scan.pixels().is_some() && shrink_one(&mut mask, &scan)? {
            pages.extend(scan.pages);
        }
    }
    Ok(pages)
}

fn is_plain(mask: &PdfObject) -> Result<bool> {
    Ok(name_is(mask, "Filter", "FlateDecode")?
        && name_is(mask, "ColorSpace", "DeviceGray")?
        && int(mask, "BitsPerComponent")? == Some(8)
        && get(mask, "Matte")?.is_none())
}

fn shrink_one(mask: &mut PdfObject, scan: &Scan) -> Result<bool> {
    let side = |key| Ok::<_, crate::EngineError>(int(mask, key)?.unwrap_or(0).unsigned_abs());
    let (width, height) = (side("Width")?, side("Height")?);
    let dpi = width as f32 / scan.printed.0.max(1.0) * 72.0;
    let Some(pixels) = GrayImage::from_raw(width, height, mask.read_stream()?) else {
        return Ok(false);
    };
    if dpi <= SHRINK_ABOVE {
        return Ok(false);
    }
    let scaled = |side: u32| ((side as f32 * MASK_DPI / dpi).round() as u32).max(1);
    let small = resize(&pixels, scaled(width), scaled(height), FilterType::CatmullRom);
    mask.dict_put("Width", PdfObject::new_int(small.width() as i32)?)?;
    mask.dict_put("Height", PdfObject::new_int(small.height() as i32)?)?;
    jpx::store(mask, &jpx::encode_lossless(&small.into())?)?;
    Ok(true)
}
