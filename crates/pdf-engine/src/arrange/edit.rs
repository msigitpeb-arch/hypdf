use mupdf::pdf::PdfObject;

use crate::object::{get, items};
use crate::{EngineError, Result};

const QUARTER: i32 = 90;
/// Smallest page side a crop may leave, in points.
const MIN_SIDE: f32 = 1.0;

/// Space to cut from each side of the page as it is displayed, in points.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Margins {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// Changes to how a page is shown. Its content stays untouched, also outside a crop.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PageEdit {
    /// Clockwise degrees added to the page's own rotation; a multiple of 90.
    pub rotate: i32,
    /// Measured on the page after rotation.
    pub crop: Option<Margins>,
}

impl PageEdit {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    pub(crate) fn apply(&self, page: &mut PdfObject) -> Result<()> {
        if self.rotate % QUARTER != 0 {
            return Err(EngineError::Invalid("pages turn in steps of 90 degrees".into()));
        }
        let own = match page.get_dict_inheritable("Rotate")? {
            Some(value) if value.is_number()? => value.as_int()?,
            _ => 0,
        };
        let rotation = (own + self.rotate).rem_euclid(4 * QUARTER);
        if self.rotate != 0 {
            page.dict_put("Rotate", PdfObject::new_int(rotation)?)?;
        }
        match self.crop {
            Some(margins) => crop(page, margins, rotation),
            None => Ok(()),
        }
    }
}

fn crop(page: &mut PdfObject, margins: Margins, rotation: i32) -> Result<()> {
    let displayed = [margins.top, margins.right, margins.bottom, margins.left];
    if displayed.iter().any(|m| !m.is_finite() || *m < 0.0) {
        return Err(EngineError::Invalid("margins must be zero or more".into()));
    }
    let unit = match get(page, "UserUnit")? {
        Some(value) if value.is_number()? => value.as_float()?,
        _ => 1.0,
    };
    // Turning the page clockwise moves each side one place on: the left side to the top.
    let turns = (rotation / QUARTER) as usize;
    let cut = |side: usize| displayed[(side + turns) % 4] / unit;
    let [x0, y0, x1, y1] = visible_box(page)?;
    let cropped = [x0 + cut(3), y0 + cut(2), x1 - cut(1), y1 - cut(0)];
    if cropped[2] - cropped[0] < MIN_SIDE || cropped[3] - cropped[1] < MIN_SIDE {
        return Err(EngineError::Invalid("the margins leave nothing of a page".into()));
    }
    let mut corners = page
        .document()
        .ok_or_else(|| EngineError::Invalid("page without a document".into()))?
        .new_array()?;
    for value in cropped {
        corners.array_push(PdfObject::new_real(value)?)?;
    }
    page.dict_put("CropBox", corners)?;
    Ok(())
}

/// The part of the media box that viewers show.
fn visible_box(page: &PdfObject) -> Result<[f32; 4]> {
    let media = page_box(page, "MediaBox")?
        .ok_or_else(|| EngineError::Invalid("a page has no size".into()))?;
    let Some(crop) = page_box(page, "CropBox")? else {
        return Ok(media);
    };
    Ok([crop[0].max(media[0]), crop[1].max(media[1]), crop[2].min(media[2]), crop[3].min(media[3])])
}

fn page_box(page: &PdfObject, key: &str) -> Result<Option<[f32; 4]>> {
    let Some(value) = page.get_dict_inheritable(key)? else {
        return Ok(None);
    };
    let corners = items(&value)?.iter().map(|v| Ok(v.as_float()?)).collect::<Result<Vec<_>>>()?;
    Ok(match corners[..] {
        [a, b, c, d] => Some([a.min(c), b.min(d), a.max(c), b.max(d)]),
        _ => None,
    })
}
