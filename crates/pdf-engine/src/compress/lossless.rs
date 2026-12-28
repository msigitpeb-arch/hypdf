use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use flate2::read::ZlibDecoder;
use image::{DynamicImage, GrayImage, RgbImage};
use mupdf::pdf::{PdfDocument, PdfObject};
use mupdf::Buffer;
use rayon::prelude::*;

use super::png_filter::{self, Layout};
use super::{jpx, scans};
use crate::document::{parse, to_bytes};
use crate::flate::deflate;
use crate::native;
use crate::object::{get, int, items, name_is};
use crate::verify::draws_alike;
use crate::{EngineError, Result};

const MIN_STREAM: usize = 128;
const MIN_JPX: usize = 2_000;

struct Stream {
    number: i32,
    raw: Vec<u8>,
    /// Set for plain 8-bit images that have no PNG predictor yet.
    layout: Option<Layout>,
}

struct Packed {
    number: i32,
    data: Vec<u8>,
    predictor: Option<Layout>,
}

pub fn repack(mut doc: PdfDocument) -> Result<Vec<u8>> {
    let streams = collect(&doc)?;
    let packed: Vec<Packed> = streams.par_iter().filter_map(shrink).collect();
    for item in packed {
        apply(&mut doc, item)?;
    }
    native::pack_objects(&to_bytes(&doc, true)?, true)
}

fn collect(doc: &PdfDocument) -> Result<Vec<Stream>> {
    let mut streams = Vec::new();
    for number in 1..i32::try_from(doc.xref_len()?).unwrap_or(0) {
        let object = doc.new_indirect(number, 0)?;
        if !object.is_stream()? || !starts_with_flate(&object)? {
            continue;
        }
        let raw = object.read_raw_stream()?;
        if raw.len() >= MIN_STREAM {
            let layout = image_layout(&object)?;
            streams.push(Stream { number, raw, layout });
        }
    }
    Ok(streams)
}

fn starts_with_flate(object: &PdfObject) -> Result<bool> {
    if name_is(object, "Filter", "FlateDecode")? {
        return Ok(true);
    }
    let Some(filters) = get(object, "Filter")? else {
        return Ok(false);
    };
    match items(&filters)?.first() {
        Some(first) if first.is_name()? => Ok(first.as_name()? == b"FlateDecode"),
        _ => Ok(false),
    }
}

fn image_layout(object: &PdfObject) -> Result<Option<Layout>> {
    let plain = name_is(object, "Subtype", "Image")?
        && name_is(object, "Filter", "FlateDecode")?
        && get(object, "DecodeParms")?.is_none()
        && int(object, "BitsPerComponent")? == Some(8);
    if !plain {
        return Ok(None);
    }
    let (Some(width), Some(height)) = (int(object, "Width")?, int(object, "Height")?) else {
        return Ok(None);
    };
    Ok(Layout::new(width, height))
}

fn shrink(stream: &Stream) -> Option<Packed> {
    let mut plain = Vec::new();
    ZlibDecoder::new(stream.raw.as_slice()).read_to_end(&mut plain).ok()?;
    let mut best = Packed { number: stream.number, data: deflate(&plain)?, predictor: None };
    if let Some(layout) = stream.layout.and_then(|l| l.with_components_for(plain.len())) {
        let filtered = deflate(&png_filter::encode(&plain, layout))?;
        if filtered.len() < best.data.len() {
            best = Packed { data: filtered, predictor: Some(layout), ..best };
        }
    }
    (best.data.len() < stream.raw.len()).then_some(best)
}

fn apply(doc: &mut PdfDocument, packed: Packed) -> Result<()> {
    let mut object = doc.new_indirect(packed.number, 0)?;
    let before = packed.predictor.map(|_| object.read_stream()).transpose()?;
    object.write_raw_stream_buffer(&Buffer::from_bytes(&packed.data)?)?;
    if let Some(layout) = packed.predictor {
        object.dict_put("DecodeParms", doc.new_object_from_str(&layout.decode_parms())?)?;
        if before != Some(object.read_stream()?) {
            return Err(EngineError::Codec("lossless repack changed an image".into()));
        }
    }
    Ok(())
}

/// Stores losslessly kept images as reversible JPEG 2000 where that is smaller and no page
/// looks different. MuPDF scales the two formats differently, even though the samples are equal.
pub fn images_to_jpx(doc: PdfDocument) -> Result<PdfDocument> {
    let images = plain_images(&doc)?;
    let smaller: BTreeMap<i32, Vec<u8>> = images
        .par_iter()
        .filter_map(|image| {
            let data = jpx::encode_lossless(&image.pixels).ok()?;
            let same = jpx::decode(&data).ok()?.as_bytes() == image.pixels.as_bytes();
            (same && data.len() < image.stored).then_some((image.number, data))
        })
        .collect();
    if !smaller.is_empty() {
        let alike = drawn_alike(&doc, &smaller)?;
        store(&doc, smaller.iter().filter(|(number, _)| alike.contains(number)))?;
    }
    Ok(doc)
}

fn store<'a>(
    doc: &PdfDocument,
    images: impl Iterator<Item = (&'a i32, &'a Vec<u8>)>,
) -> Result<()> {
    for (number, data) in images {
        jpx::store(&mut doc.new_indirect(*number, 0)?, data)?;
    }
    Ok(())
}

/// The images that can be replaced without changing a pixel on any page.
fn drawn_alike(doc: &PdfDocument, replaced: &BTreeMap<i32, Vec<u8>>) -> Result<BTreeSet<i32>> {
    let bytes = to_bytes(doc, false)?;
    let (before, after) = (parse(&bytes)?, parse(&bytes)?);
    store(&after, replaced.iter())?;
    let (mut alike, mut different) = (BTreeSet::new(), BTreeSet::new());
    for page in 0..before.page_count()? {
        let mut images = scans::images_and_masks(&before, &before.load_pdf_page(page)?)?;
        images.retain(|number| replaced.contains_key(number));
        if images.is_empty() {
            continue;
        }
        let group = if draws_alike(&before, &after, page)? { &mut alike } else { &mut different };
        group.extend(images);
    }
    Ok(&alike - &different)
}

struct PlainImage {
    number: i32,
    stored: usize,
    pixels: DynamicImage,
}

fn plain_images(doc: &PdfDocument) -> Result<Vec<PlainImage>> {
    let mut images = Vec::new();
    for number in 1..i32::try_from(doc.xref_len()?).unwrap_or(0) {
        let object = doc.new_indirect(number, 0)?;
        let candidate = object.is_stream()?
            && name_is(&object, "Subtype", "Image")?
            && name_is(&object, "Filter", "FlateDecode")?
            && int(&object, "BitsPerComponent")? == Some(8)
            && get(&object, "Decode")?.is_none();
        let stored = if candidate { object.read_raw_stream()?.len() } else { 0 };
        if stored < MIN_JPX {
            continue;
        }
        let side = |key| Ok::<_, EngineError>(int(&object, key)?.unwrap_or(0).unsigned_abs());
        let (width, height) = (side("Width")?, side("Height")?);
        let samples = object.read_stream()?;
        let pixels = match scans::components(&object)? {
            Some(1) => GrayImage::from_raw(width, height, samples).map(DynamicImage::from),
            Some(3) => RgbImage::from_raw(width, height, samples).map(DynamicImage::from),
            _ => None,
        };
        images.extend(pixels.map(|pixels| PlainImage { number, stored, pixels }));
    }
    Ok(images)
}
