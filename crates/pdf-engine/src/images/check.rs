use std::path::PathBuf;

use mupdf::pdf::{PdfDocument, PdfObject};
use mupdf::Image;

use super::{is_jpeg, ImagePick};
use crate::document::parse;
use crate::monitor::{Monitor, Step};
use crate::{EngineError, Result};

/// Storing colour apart from transparency rounds the colour of see-through pixels.
const ROUNDING: i32 = 2;

/// Reads the finished file again and compares every image in it with its source.
pub fn check(images: &[ImagePick], pdf: &[u8], monitor: &Monitor) -> Result<()> {
    let doc = parse(pdf)?;
    let mut checked: Vec<(&PathBuf, i32)> = Vec::new();
    if doc.page_count()? as usize != images.len() {
        return Err(EngineError::Invalid("the number of pages is wrong".into()));
    }
    for (page, pick) in images.iter().enumerate() {
        monitor.report(Step::Check, page, images.len())?;
        let stored = stored_image(&doc, page)?;
        let known = (&pick.path, stored.as_indirect()?);
        if checked.contains(&known) {
            continue;
        }
        if !is_same(&std::fs::read(&pick.path)?, &stored)? {
            let name = pick.path.file_name().unwrap_or_default().to_string_lossy();
            return Err(EngineError::Invalid(format!("{name} changed on page {}", page + 1)));
        }
        checked.push(known);
    }
    Ok(())
}

fn stored_image(doc: &PdfDocument, page: usize) -> Result<PdfObject> {
    let mut found = doc.find_page(i32::try_from(page).unwrap_or(i32::MAX))?;
    for key in ["Resources", "XObject", "Im0"] {
        let missing = || EngineError::Invalid(format!("page {} has no image", page + 1));
        found = found.get_dict(key)?.ok_or_else(missing)?;
    }
    Ok(found)
}

fn is_same(source: &[u8], stored: &PdfObject) -> Result<bool> {
    if is_jpeg(source) {
        return Ok(stored.read_raw_stream()? == source);
    }
    let pixels = Image::from_bytes(source)?.to_pixmap()?;
    let (width, height) = (pixels.width() as usize, pixels.height() as usize);
    let (all, transparent) = (pixels.n() as usize, pixels.alpha());
    let colours = all - usize::from(transparent);
    let colour = samples(stored, width * colours, height)?;
    let opacity = match stored.get_dict("SMask")? {
        Some(mask) => samples(&mask, width, height)?,
        None => vec![u8::MAX; width * height],
    };
    if colour.len() != width * height * colours || opacity.len() != width * height {
        return Ok(false);
    }
    let same = |(index, pixel): (usize, &[u8])| {
        let alpha = i32::from(opacity[index]);
        let stored = &colour[index * colours..][..colours];
        let is_close = |(a, b): (&u8, &u8)| {
            (i32::from(*a) - i32::from(*b) * alpha / 255).abs()
                <= if alpha == 255 { 0 } else { ROUNDING }
        };
        (!transparent || i32::from(pixel[colours]) == alpha)
            && pixel.iter().zip(stored).all(is_close)
    };
    Ok(pixels.samples().chunks_exact(all).enumerate().all(same))
}

/// The samples of an image, one byte each; black and white images store eight in a byte.
fn samples(image: &PdfObject, per_row: usize, rows: usize) -> Result<Vec<u8>> {
    let data = image.read_stream()?;
    let bits = image.get_dict("BitsPerComponent")?.map_or(Ok(8), |bits| bits.as_int())?;
    if bits != 1 {
        return Ok(data);
    }
    let bytes = per_row.div_ceil(8);
    if data.len() != bytes * rows {
        return Ok(Vec::new());
    }
    let is_set = |row: &[u8], x: usize| row[x / 8] >> (7 - x % 8) & 1 == 1;
    let unpack = |row| (0..per_row).map(move |x| if is_set(row, x) { u8::MAX } else { 0 });
    Ok(data.chunks_exact(bytes).flat_map(unpack).collect())
}
