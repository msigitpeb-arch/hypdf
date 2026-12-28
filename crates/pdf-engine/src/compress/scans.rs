use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::rc::Rc;

use flate2::read::ZlibDecoder;
use image::{DynamicImage, GenericImageView, GrayImage, ImageFormat, RgbImage};
use mupdf::device::NativeDevice;
use mupdf::pdf::{PdfDocument, PdfObject, PdfPage};
use mupdf::{ColorParams, Device, Image, Matrix};

use crate::object::{get, int, items, name_is};
use crate::Result;

const MIN_BYTES: usize = 12_000;
/// Smaller JPEGs are usually logos, which must stay untouched.
const MIN_JPEG_COVERAGE: f32 = 0.05;
/// Losslessly stored images are usually charts or screenshots; only a full-page scan qualifies.
const MIN_FLATE_COVERAGE: f32 = 0.5;
const SCAN_COLOURS: usize = 2_000;
const MAX_FLAT: f32 = 0.97;
/// A JPEG on part of a page with this share of flat squares is a diagram or screenshot;
/// photos stay below half of it.
const GRAPHIC_FLAT: f32 = 0.25;
const SQUARE: u32 = 16;
const FLAT_RANGE: u8 = 2;

/// A scan or photo that may be re-encoded, still in its stored form.
pub struct Scan {
    pub number: i32,
    pub pages: Vec<usize>,
    pub stored: usize,
    /// Printed size in points, at the largest place it is used.
    pub printed: (f32, f32),
    coverage: f32,
    size: (u32, u32),
    source: Source,
}

enum Source {
    Jpeg(Vec<u8>),
    Samples(Vec<u8>),
}

#[derive(Clone, Copy)]
struct Placement {
    size: (u32, u32),
    printed: (f32, f32),
}

struct Recorder(Rc<RefCell<Vec<Placement>>>);

impl NativeDevice for Recorder {
    fn fill_image(&mut self, img: &Image, ctm: Matrix, _alpha: f32, _cp: ColorParams) {
        self.0.borrow_mut().push(Placement {
            size: (img.width(), img.height()),
            printed: (ctm.a.hypot(ctm.b), ctm.c.hypot(ctm.d)),
        });
    }
}

struct Found {
    pages: Vec<usize>,
    printed: (f32, f32),
    coverage: f32,
}

pub fn collect(doc: &PdfDocument) -> Result<Vec<Scan>> {
    let mut found: HashMap<i32, Found> = HashMap::new();
    for number in 0..doc.page_count()? {
        let page = doc.load_pdf_page(number)?;
        record_page(&page, usize::try_from(number).unwrap_or(0), &mut found)?;
    }
    let mut scans = Vec::new();
    for (number, place) in found {
        if let Some(scan) = eligible(&doc.new_indirect(number, 0)?, number, place)? {
            scans.push(scan);
        }
    }
    scans.sort_by_key(|s| s.number);
    Ok(scans)
}

fn record_page(page: &PdfPage, index: usize, found: &mut HashMap<i32, Found>) -> Result<()> {
    let images = page_images(page)?;
    if images.is_empty() {
        return Ok(());
    }
    let placements = Rc::new(RefCell::new(Vec::new()));
    let device = Device::from_native(Recorder(placements.clone()))?;
    page.run(&device, &Matrix::IDENTITY)?;
    drop(device);
    let bounds = page.bounds()?;
    let page_area = (bounds.x1 - bounds.x0) * (bounds.y1 - bounds.y0);
    for (number, size) in images {
        for place in placements.borrow().iter().filter(|p| p.size == size) {
            let entry = found.entry(number).or_insert_with(|| Found {
                pages: Vec::new(),
                printed: (0.0, 0.0),
                coverage: 0.0,
            });
            if entry.pages.last() != Some(&index) {
                entry.pages.push(index);
            }
            entry.printed.0 = entry.printed.0.max(place.printed.0);
            entry.printed.1 = entry.printed.1.max(place.printed.1);
            let coverage = place.printed.0 * place.printed.1 / page_area.max(1.0);
            entry.coverage = entry.coverage.max(coverage);
        }
    }
    Ok(())
}

/// Object numbers of the images on a page and of their transparency masks.
pub fn images_and_masks(doc: &PdfDocument, page: &PdfPage) -> Result<Vec<i32>> {
    let mut numbers = Vec::new();
    for (number, _) in page_images(page)? {
        numbers.push(number);
        if let Some(mask) = doc.new_indirect(number, 0)?.get_dict("SMask")? {
            if mask.is_indirect()? {
                numbers.push(mask.as_indirect()?);
            }
        }
    }
    Ok(numbers)
}

/// Finds images on a page, including those nested in form objects.
fn page_images(page: &PdfPage) -> Result<Vec<(i32, (u32, u32))>> {
    let mut images = Vec::new();
    if let Some(resources) = page.object().get_dict_inheritable("Resources")? {
        nested_images(&resources, &mut HashSet::new(), &mut images)?;
    }
    Ok(images)
}

fn nested_images(
    resources: &PdfObject,
    seen: &mut HashSet<i32>,
    images: &mut Vec<(i32, (u32, u32))>,
) -> Result<()> {
    let Some(objects) = get(resources, "XObject")? else {
        return Ok(());
    };
    for index in 0..i32::try_from(objects.dict_len()?).unwrap_or(0) {
        let Some(object) = objects.get_dict_val(index)? else {
            continue;
        };
        if !object.is_indirect()? || !seen.insert(object.as_indirect()?) {
            continue;
        }
        if name_is(&object, "Subtype", "Image")? {
            images.push((object.as_indirect()?, dimensions(&object)?));
        } else if let Some(nested) = get(&object, "Resources")? {
            nested_images(&nested, seen, images)?;
        }
    }
    Ok(())
}

fn dimensions(object: &PdfObject) -> Result<(u32, u32)> {
    let side = |key| -> Result<u32> {
        Ok(int(object, key)?.and_then(|v| u32::try_from(v).ok()).unwrap_or(0))
    };
    Ok((side("Width")?, side("Height")?))
}

fn eligible(object: &PdfObject, number: i32, place: Found) -> Result<Option<Scan>> {
    let has_colour_key = get(object, "Mask")?.map(|m| m.is_array()).transpose()?.unwrap_or(false);
    if has_colour_key
        || get(object, "Decode")?.is_some()
        || int(object, "BitsPerComponent")? != Some(8)
    {
        return Ok(None);
    }
    let Some(components) = components(object)? else {
        return Ok(None);
    };
    let raw = object.read_raw_stream()?;
    let size = dimensions(object)?;
    let stored = raw.len();
    if stored < MIN_BYTES {
        return Ok(None);
    }
    let source = match filters(object)?.iter().map(Vec::as_slice).collect::<Vec<_>>()[..] {
        [b"DCTDecode"] if place.coverage >= MIN_JPEG_COVERAGE => Source::Jpeg(raw),
        [b"FlateDecode", b"DCTDecode"] if place.coverage >= MIN_JPEG_COVERAGE => {
            let mut jpeg = Vec::new();
            ZlibDecoder::new(raw.as_slice()).read_to_end(&mut jpeg)?;
            Source::Jpeg(jpeg)
        }
        [b"FlateDecode"] if place.coverage >= MIN_FLATE_COVERAGE => {
            let samples = object.read_stream()?;
            if !looks_scanned(&samples, components) {
                return Ok(None);
            }
            Source::Samples(samples)
        }
        _ => return Ok(None),
    };
    Ok(Some(Scan {
        number,
        pages: place.pages,
        stored,
        printed: place.printed,
        coverage: place.coverage,
        size,
        source,
    }))
}

fn filters(object: &PdfObject) -> Result<Vec<Vec<u8>>> {
    let Some(filter) = get(object, "Filter")? else {
        return Ok(Vec::new());
    };
    if filter.is_name()? {
        return Ok(vec![filter.as_name()?]);
    }
    items(&filter)?.iter().map(|f| Ok(f.as_name()?)).collect()
}

/// Only plain grey and RGB images; CMYK, Lab and palettes are left alone.
pub fn components(object: &PdfObject) -> Result<Option<usize>> {
    let Some(space) = get(object, "ColorSpace")? else {
        return Ok(None);
    };
    let family = if space.is_name()? {
        space.as_name()?
    } else {
        match space.get_array(0)? {
            Some(first) if first.is_name()? => first.as_name()?,
            _ => return Ok(None),
        }
    };
    Ok(match family.as_slice() {
        b"DeviceGray" | b"CalGray" => Some(1),
        b"DeviceRGB" | b"CalRGB" => Some(3),
        b"ICCBased" => match space.get_array(1)?.map(|p| int(&p, "N")).transpose()?.flatten() {
            Some(1) => Some(1),
            Some(3) => Some(3),
            _ => None,
        },
        _ => None,
    })
}

/// Scanner noise gives thousands of shades and few equal neighbours; a chart, screenshot or
/// rendered page has flat areas.
fn looks_scanned(samples: &[u8], components: usize) -> bool {
    let next = samples.chunks_exact(components).skip(1);
    let equal = samples.chunks_exact(components).zip(next).filter(|(a, b)| a == b).count();
    if equal as f32 > samples.len() as f32 / components as f32 * MAX_FLAT {
        return false;
    }
    if components == 1 {
        return samples.iter().collect::<HashSet<_>>().len() > 200;
    }
    let mut colours = HashSet::new();
    samples.chunks_exact(components).any(|pixel| {
        colours.insert(pixel);
        colours.len() > SCAN_COLOURS
    })
}

impl Scan {
    /// `None` when the image must stay as it is: a diagram, a screenshot, or data that does
    /// not match its description.
    pub fn pixels(&self) -> Option<DynamicImage> {
        let (width, height) = self.size;
        let image = match &self.source {
            Source::Jpeg(data) => {
                image::load_from_memory_with_format(data, ImageFormat::Jpeg).ok()?
            }
            Source::Samples(data) => match GrayImage::from_raw(width, height, data.clone()) {
                Some(grey) if data.len() == (width * height) as usize => grey.into(),
                _ => RgbImage::from_raw(width, height, data.clone())?.into(),
            },
        };
        let plain = matches!(image, DynamicImage::ImageLuma8(_) | DynamicImage::ImageRgb8(_));
        let valid = plain && image.width() == width && image.height() == height;
        let graphic = self.coverage < MIN_FLATE_COVERAGE && flat_share(&image) > GRAPHIC_FLAT;
        (valid && !graphic).then_some(image)
    }
}

fn flat_share(image: &DynamicImage) -> f32 {
    let grey = image.to_luma8();
    let (columns, rows) = (grey.width() / SQUARE, grey.height() / SQUARE);
    let is_flat = |column: u32, row: u32| {
        let square = grey.view(column * SQUARE, row * SQUARE, SQUARE, SQUARE);
        let values = square.pixels().map(|(_, _, pixel)| pixel.0[0]);
        let (low, high) = values.fold((u8::MAX, 0), |(l, h), v| (l.min(v), h.max(v)));
        high - low <= FLAT_RANGE
    };
    let flat = (0..rows).flat_map(|r| (0..columns).map(move |c| (c, r)));
    let flat = flat.filter(|(c, r)| is_flat(*c, *r)).count();
    flat as f32 / (columns * rows).max(1) as f32
}
