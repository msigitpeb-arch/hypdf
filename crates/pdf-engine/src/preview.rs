use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::{GenericImageView, RgbImage};
use mupdf::pdf::PdfDocument;
use mupdf::{Colorspace, Matrix};

use crate::document::open;
use crate::edit::{self, Change, Corners, Point};
use crate::images::{self, is_image};
use crate::merge::is_signed;
use crate::{EngineError, Result};

const JPEG_QUALITY: u8 = 90;
const COMPARE_SCALE: f32 = 150.0 / 72.0;
/// Size of a compared area in pixels, and the step between candidates.
const AREA: (u32, u32) = (440, 220);
const AREA_STEP: usize = 55;
/// Only every third pixel in both directions is compared to find the area.
const SAMPLING: usize = 3;

pub struct Summary {
    /// Displayed width and height of each page in points.
    pub pages: Vec<(f32, f32)>,
    /// Title and zero-based page of the top-level bookmarks.
    pub bookmarks: Vec<(String, usize)>,
    pub signed: bool,
}

/// An opened file for looking at pages. It stays on the thread that opened it.
pub struct Preview {
    doc: PdfDocument,
}

impl Preview {
    /// Opens a PDF, or an image as a document of one page.
    pub fn open(path: &Path) -> Result<Self> {
        let doc = if is_image(path) { images::document(path)? } else { open(path)? };
        Ok(Self { doc })
    }

    pub fn from_bytes(pdf: &[u8]) -> Result<Self> {
        Ok(Self { doc: PdfDocument::from_bytes(pdf)? })
    }

    /// The file as it would look with changes, without saving it.
    pub fn with_changes(pdf: &[u8], changes: &[(usize, Change)]) -> Result<Self> {
        let mut doc = PdfDocument::from_bytes(pdf)?;
        edit::apply(pdf, &mut doc, changes)?;
        Ok(Self { doc })
    }

    /// The letters between two points of a page, one area per line.
    pub fn select_text(&self, page: usize, from: Point, to: Point) -> Result<Vec<Corners>> {
        edit::select_text(&self.doc, page, from, to)
    }

    pub fn summary(&self) -> Result<Summary> {
        let mut pages = Vec::new();
        for number in 0..self.doc.page_count()? {
            let bounds = self.doc.load_pdf_page(number)?.bounds()?;
            pages.push((bounds.width(), bounds.height()));
        }
        let outlines = self.doc.outlines()?;
        let bookmarks = outlines
            .into_iter()
            .filter_map(|item| Some((item.title, item.dest?.loc.page_number as usize)))
            .filter(|(_, page)| *page < pages.len())
            .collect();
        Ok(Summary { pages, bookmarks, signed: is_signed(&self.doc.catalog()?)? })
    }

    /// The page as a JPEG that fits a square of `side` pixels.
    pub fn page_image(&self, page: usize, side: u32) -> Result<Vec<u8>> {
        let (width, height) = self.page_size(page)?;
        let longest = width.max(height).max(1.0);
        encode(&self.draw(page, side as f32 / longest)?)
    }

    /// The part of a page that differs most from the same page in `other`, from both files.
    pub fn worst_area(&self, other: &Self, page: usize) -> Result<(Vec<u8>, Vec<u8>)> {
        let before = self.draw(page, COMPARE_SCALE)?;
        let after = other.draw(page, COMPARE_SCALE)?;
        let (width, height) = before.dimensions();
        if after.dimensions() != (width, height) {
            return Err(EngineError::Invalid("the pages differ in size".into()));
        }
        let size = (AREA.0.min(width), AREA.1.min(height));
        let (x, y) = most_different(&before, &after, size);
        let cut = |image: &RgbImage| encode(&image.view(x, y, size.0, size.1).to_image());
        Ok((cut(&before)?, cut(&after)?))
    }

    fn load(&self, page: usize) -> Result<mupdf::pdf::PdfPage> {
        let number = i32::try_from(page).unwrap_or(i32::MAX);
        Ok(self.doc.load_pdf_page(number)?)
    }

    pub(crate) fn page_size(&self, page: usize) -> Result<(f32, f32)> {
        let bounds = self.load(page)?.bounds()?;
        Ok((bounds.width(), bounds.height()))
    }

    pub(crate) fn draw(&self, page: usize, scale: f32) -> Result<RgbImage> {
        let matrix = Matrix::new_scale(scale, scale);
        let pixmap = self.load(page)?.to_pixmap(&matrix, &Colorspace::device_rgb(), false, true)?;
        RgbImage::from_raw(pixmap.width(), pixmap.height(), pixmap.samples().to_vec())
            .ok_or_else(|| EngineError::Codec("unexpected page image layout".into()))
    }
}

fn most_different(before: &RgbImage, after: &RgbImage, size: (u32, u32)) -> (u32, u32) {
    let error = |x: u32, y: u32| -> u64 {
        let green = |image: &RgbImage, x, y| image.get_pixel(x, y).0[1];
        let places = (y..y + size.1)
            .step_by(SAMPLING)
            .flat_map(|y| (x..x + size.0).step_by(SAMPLING).map(move |x| (x, y)));
        places
            .map(|(x, y)| u64::from(green(before, x, y).abs_diff(green(after, x, y))).pow(2))
            .sum()
    };
    let columns = (0..=before.width() - size.0).step_by(AREA_STEP);
    let places = columns
        .flat_map(|x| (0..=before.height() - size.1).step_by(AREA_STEP).map(move |y| (x, y)));
    places.max_by_key(|(x, y)| error(*x, *y)).unwrap_or((0, 0))
}

fn encode(image: &RgbImage) -> Result<Vec<u8>> {
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY)
        .encode_image(image)
        .map_err(|e| EngineError::Codec(e.to_string()))?;
    Ok(jpeg)
}
