mod check;
mod place;

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use mupdf::pdf::{PdfDocument, PdfObject};
use mupdf::{Buffer, Image, Size};

use crate::compress::repack;
use crate::document::{parse, to_bytes};
use crate::monitor::{Monitor, Step};
use crate::{EngineError, Result};

pub use check::check;
use place::{place, Turn};

const JPEG: &[u8] = &[0xff, 0xd8, 0xff];
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

#[derive(Debug, Clone, PartialEq)]
pub struct ImagePick {
    pub path: PathBuf,
    /// Clockwise, in degrees; a multiple of 90.
    pub rotate: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paper {
    /// Pages as large as the image at its own resolution.
    Image,
    A4,
    Letter,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub paper: Paper,
    /// Empty space on each side in points.
    pub margin: f32,
}

/// Whether the file is an image this module can place on a page.
pub fn is_image(path: &Path) -> bool {
    let mut start = Vec::new();
    let read = std::fs::File::open(path)
        .and_then(|file| file.take(PNG.len() as u64).read_to_end(&mut start));
    read.is_ok() && (is_jpeg(&start) || start == PNG)
}

fn is_jpeg(bytes: &[u8]) -> bool {
    bytes.starts_with(JPEG)
}

/// One page per image. JPEG data goes in as it is; PNG pixels are stored without loss.
pub fn to_pdf(images: &[ImagePick], layout: Layout, monitor: &Monitor) -> Result<Vec<u8>> {
    if images.is_empty() {
        return Err(EngineError::Invalid("there are no images".into()));
    }
    let mut doc = PdfDocument::new();
    let mut added = HashMap::new();
    for (done, pick) in images.iter().enumerate() {
        monitor.report(Step::Combine, done, images.len())?;
        let image = match added.get(&pick.path) {
            Some(image) => image,
            None => added.entry(&pick.path).or_insert(add_image(&mut doc, &pick.path)?),
        };
        add_page(&mut doc, image, pick.rotate, layout)?;
    }
    let pdf = to_bytes(&doc, true)?;
    monitor.check()?;
    repack(parse(&pdf)?, monitor)
}

/// A document with only this image, for looking at it.
pub(crate) fn document(path: &Path) -> Result<PdfDocument> {
    let mut doc = PdfDocument::new();
    let image = add_image(&mut doc, path)?;
    add_page(&mut doc, &image, 0, Layout { paper: Paper::Image, margin: 0.0 })?;
    Ok(doc)
}

struct Added {
    object: PdfObject,
    /// Width and height in points at the image's own resolution, before turning.
    size: (f32, f32),
    turn: Turn,
}

fn add_image(doc: &mut PdfDocument, path: &Path) -> Result<Added> {
    let bytes = std::fs::read(path)?;
    let image = Image::from_bytes(&bytes)?;
    let points = |pixels: u32, resolution: i32| pixels as f32 * 72.0 / resolution.max(1) as f32;
    let (across, down) = image.resolution();
    Ok(Added {
        object: doc.add_image(&image)?,
        size: (points(image.width(), across), points(image.height(), down)),
        turn: if is_jpeg(&bytes) { Turn::of_jpeg(&bytes) } else { Turn::default() },
    })
}

fn add_page(doc: &mut PdfDocument, image: &Added, rotate: i32, layout: Layout) -> Result<()> {
    let (page_size, matrix) = place(image.size, image.turn.then(rotate), layout)?;
    let page = doc.new_page(Size::new(page_size.0, page_size.1))?;
    let mut images = doc.new_dict()?;
    images.dict_put("Im0", image.object.clone())?;
    let mut resources = doc.new_dict()?;
    resources.dict_put("XObject", images)?;
    let [a, b, c, d, e, f] = matrix;
    let content = format!("q {a} {b} {c} {d} {e} {f} cm /Im0 Do Q");
    let content = doc.add_stream(&Buffer::from_bytes(content.as_bytes())?, None, false)?;
    let mut page = page.object();
    page.dict_put("Resources", resources)?;
    page.dict_put("Contents", content)?;
    Ok(())
}
