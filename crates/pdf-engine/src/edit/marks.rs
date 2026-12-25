use mupdf::color::AnnotationColor;
use mupdf::pdf::{PdfAnnotation, PdfDocument, PdfObject, PdfPage};
use mupdf::{Font, Point, Quad, Rect};

use super::select::Corners;
use crate::{EngineError, Result};

const HIGHLIGHT_OPACITY: f32 = 0.5;
const FONT: &str = "Helv";
pub const FONT_FILE: &str = "Helvetica";

/// Something drawn on top of a page. Positions are in points from the top left of the
/// displayed page.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub shape: Shape,
    /// Red, green and blue from 0 to 1.
    pub colour: [f32; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Highlight(Vec<Corners>),
    Underline(Vec<Corners>),
    StrikeOut(Vec<Corners>),
    Rectangle { area: Area, width: f32 },
    Pen { strokes: Vec<Vec<(f32, f32)>>, width: f32 },
    Text { area: Area, text: String, size: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl From<Area> for Rect {
    fn from(a: Area) -> Self {
        Self { x0: a.left, y0: a.top, x1: a.right, y1: a.bottom }
    }
}

/// Adds the mark as a standard annotation and returns the area it covers.
pub fn draw(doc: &PdfDocument, page: usize, mark: &Mark) -> Result<Area> {
    if !mark.is_drawable() {
        return Err(EngineError::Invalid("the mark is empty".into()));
    }
    if let Shape::Text { text, .. } = &mark.shape {
        expect_letters(text)?;
    }
    let mut page = doc.load_pdf_page(i32::try_from(page).unwrap_or(i32::MAX))?;
    let mut annotation = mark.add_to(&mut page)?;
    annotation.update()?;
    let bounds = annotation.bounds()?;
    page.update()?;
    Ok(Area { left: bounds.x0, top: bounds.y0, right: bounds.x1, bottom: bounds.y1 })
}

/// MuPDF leaves out letters its standard font lacks without saying so.
pub fn expect_letters(text: &str) -> Result<()> {
    let font = Font::new(FONT_FILE)?;
    let mut missing = String::new();
    for letter in text.chars().filter(|l| !l.is_whitespace()) {
        if font.encode_character(letter as i32)? == 0 && !missing.contains(letter) {
            missing.push(letter);
        }
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(EngineError::MissingLetters(missing))
    }
}

impl Mark {
    fn is_drawable(&self) -> bool {
        match &self.shape {
            Shape::Highlight(areas) | Shape::Underline(areas) | Shape::StrikeOut(areas) => {
                !areas.is_empty()
            }
            Shape::Rectangle { area, width } => area.has_size() && *width > 0.0,
            Shape::Pen { strokes, width } => {
                !strokes.is_empty() && strokes.iter().all(|s| s.len() > 1) && *width > 0.0
            }
            Shape::Text { area, text, size } => {
                area.has_size() && !text.trim().is_empty() && *size > 0.0
            }
        }
    }

    fn add_to(&self, page: &mut PdfPage) -> Result<PdfAnnotation> {
        let [red, green, blue] = self.colour;
        let colour = AnnotationColor::Rgb { red, green, blue };
        let mut annotation = match &self.shape {
            Shape::Highlight(areas) => page.add_highlight_annotation(quads(areas))?,
            Shape::Underline(areas) => page.add_underline_annotation(quads(areas))?,
            Shape::StrikeOut(areas) => page.add_strikeout_annotation(quads(areas))?,
            Shape::Rectangle { area, .. } => page.add_rect_annotation((*area).into())?,
            Shape::Pen { strokes, .. } => {
                let points = |s: &Vec<(f32, f32)>| s.iter().map(|p| Point::new(p.0, p.1)).collect();
                page.add_ink_annotation(strokes.iter().map(points).collect::<Vec<Vec<_>>>())?
            }
            Shape::Text { area, text, .. } => {
                page.add_free_text_annotation((*area).into(), text)?
            }
        };
        match &self.shape {
            Shape::Text { size, .. } => {
                annotation.set_default_appearance(FONT, *size, Some(colour))?;
                annotation.set_border_width(0.0)?;
                let turned = get_rotation(page)?;
                annotation.object().dict_put("Rotate", PdfObject::new_int(turned)?)?;
            }
            Shape::Rectangle { width, .. } | Shape::Pen { width, .. } => {
                annotation.set_color(colour)?;
                annotation.set_border_width(*width)?;
            }
            Shape::Highlight(_) => {
                annotation.set_color(colour)?;
                annotation.set_opacity(HIGHLIGHT_OPACITY)?;
            }
            Shape::Underline(_) | Shape::StrikeOut(_) => annotation.set_color(colour)?,
        }
        Ok(annotation)
    }
}

impl Area {
    pub fn has_size(&self) -> bool {
        self.right > self.left && self.bottom > self.top
    }
}

pub fn get_rotation(page: &PdfPage) -> Result<i32> {
    Ok(match page.object().get_dict_inheritable("Rotate")? {
        Some(value) if value.is_number()? => value.as_int()?.rem_euclid(360),
        _ => 0,
    })
}

fn quads(areas: &[Corners]) -> Vec<Quad> {
    let quad = |c: &Corners| {
        let [ul, ur, ll, lr] = c.map(|(x, y)| Point::new(x, y));
        Quad::new(ul, ur, ll, lr)
    };
    areas.iter().map(quad).collect()
}
