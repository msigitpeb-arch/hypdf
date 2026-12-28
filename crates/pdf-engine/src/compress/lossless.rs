use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use flate2::read::ZlibDecoder;
use image::{DynamicImage, GrayImage, RgbImage};
use mupdf::pdf::{PdfDocument, PdfObject};
use mupdf::Buffer;
use rayon::prelude::*;

use super::png_filter::{self, Layout};
use super::{jpx, scans, twins};
use crate::document::{parse, to_bytes};
use crate::flate::deflate;
use crate::monitor::Monitor;
use crate::native;
use crate::object::{get, int, items, name_is};
use crate::verify::compare_drawings;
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

pub fn repack(doc: PdfDocument, monitor: &Monitor) -> Result<Vec<u8>> {
    monitor.check()?;
    let mut doc = twins::merge(doc)?;
    let streams = collect(&doc)?;
    for item in largest_first(&streams, |stream| stream.raw.len(), monitor, shrink)? {
        apply(&mut doc, item)?;
    }
    native::pack_objects(&to_bytes(&doc, true)?, true)
}

/// Spreads work over all cores without a large item starting last, and stops between items
/// once the job is cancelled.
fn largest_first<T: Sync, R: Send>(
    items: &[T],
    size: impl Fn(&T) -> usize,
    monitor: &Monitor,
    work: impl Fn(&T) -> Option<R> + Sync,
) -> Result<Vec<R>> {
    let mut sorted: Vec<&T> = items.iter().collect();
    sorted.sort_by_key(|item| Reverse(size(item)));
    let done: Result<Vec<Option<R>>> = sorted
        .into_iter()
        .par_bridge()
        .map(|item| {
            monitor.check()?;
            Ok(work(item))
        })
        .collect();
    Ok(done?.into_iter().flatten().collect())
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
/// Leaves out the images in `skipped`.
pub fn images_to_jpx(
    doc: PdfDocument,
    skipped: &BTreeSet<i32>,
    monitor: &Monitor,
) -> Result<PdfDocument> {
    let mut images = plain_images(&doc)?;
    images.retain(|image| !skipped.contains(&image.number));
    let encode = |image: &PlainImage| {
        let data = jpx::encode_lossless(&image.pixels).ok()?;
        let is_same = || Some(jpx::decode(&data).ok()?.as_bytes() == image.pixels.as_bytes());
        (data.len() < image.stored && is_same()?).then_some((image.number, data))
    };
    let smaller = largest_first(&images, |image| image.stored, monitor, encode)?;
    let smaller: BTreeMap<i32, Vec<u8>> = smaller.into_iter().collect();
    if !smaller.is_empty() {
        let alike = drawn_alike(&doc, &smaller, monitor)?;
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
fn drawn_alike(
    doc: &PdfDocument,
    replaced: &BTreeMap<i32, Vec<u8>>,
    monitor: &Monitor,
) -> Result<BTreeSet<i32>> {
    let before = to_bytes(doc, false)?;
    let changed = parse(&before)?;
    let mut shown = BTreeMap::new();
    for page in 0..changed.page_count()? {
        let mut images = scans::images_and_masks(&changed, &changed.load_pdf_page(page)?)?;
        images.retain(|number| replaced.contains_key(number));
        if !images.is_empty() {
            shown.insert(page, images);
        }
    }
    store(&changed, replaced.iter())?;
    let after = to_bytes(&changed, false)?;
    drop(changed);
    let pages: Vec<i32> = shown.keys().copied().collect();
    let (mut alike, mut different) = (BTreeSet::new(), BTreeSet::new());
    for (page, difference) in compare_drawings(&before, &after, &pages, monitor)? {
        let group = if difference.is_identical() { &mut alike } else { &mut different };
        group.extend(shown.remove(&page).unwrap_or_default());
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
