use mupdf::pdf::PdfDocument;
use mupdf::Font;

use super::line::Anchor;
use super::marks::{expect_letters, Area};
use super::matrix::Matrix;
use super::page::to_display;
use super::printer::{add_resource, append, Letters, Printer};
use crate::{EngineError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
}

/// One line of text at the edge of a page, such as a page number.
#[derive(Debug, Clone, PartialEq)]
pub struct Running {
    pub text: String,
    /// Of the letters, in points.
    pub size: f32,
    pub edge: Edge,
    pub anchor: Anchor,
    /// From the edges of the displayed page, in points.
    pub distance: f32,
}

impl Running {
    /// Adds the line to the page content and returns the area it covers.
    pub fn print(&self, doc: &mut PdfDocument, page: usize, printer: &mut Printer) -> Result<Area> {
        expect_letters(&self.text)?;
        let (font, stored) = printer.font(doc)?;
        let shown = doc.load_pdf_page(i32::try_from(page).unwrap_or(i32::MAX))?;
        let bounds = shown.bounds()?;
        let letters = Letters::new(font, &self.text)?;
        let (area, baseline) =
            place(self, font, letters.width(), (bounds.width(), bounds.height()))?;
        let to_page = to_display(&shown)?
            .inverse()
            .ok_or_else(|| EngineError::Invalid("the page has no size".into()))?;
        let upright = Matrix([1.0, 0.0, 0.0, -1.0, f64::from(area.left), f64::from(baseline)]);
        let Matrix([a, b, c, d, e, f]) = upright.then(to_page);
        let mut object = shown.object();
        let name = add_resource(doc, &mut object, "Font", stored)?;
        let part = match self.edge {
            Edge::Top => "Header",
            Edge::Bottom => "Footer",
        };
        let text = format!(
            "/Artifact <</Type/Pagination/Subtype/{part}>> BDC q BT /{name} {} Tf 0 g 0 Tr \
             {a:.5} {b:.5} {c:.5} {d:.5} {e:.3} {f:.3} Tm <{}> Tj ET Q EMC\n",
            self.size, letters.glyphs
        );
        append(doc, &mut object, &text)?;
        Ok(area)
    }
}

/// The area of the text and the height of its baseline.
fn place(
    line: &Running,
    font: &Font,
    width: f32,
    (page_width, page_height): (f32, f32),
) -> Result<(Area, f32)> {
    let width = width * line.size;
    let (above, below) = (font.ascender() * line.size, font.descender().abs() * line.size);
    let room = page_width - 2.0 * line.distance;
    if width <= 0.0 || line.distance < 0.0 || above + below + line.distance > page_height {
        return Err(EngineError::Invalid("the text does not fit on the page".into()));
    }
    if width > room {
        return Err(EngineError::Invalid(format!("\"{}\" is wider than the page", line.text)));
    }
    let left = match line.anchor {
        Anchor::Left => line.distance,
        Anchor::Centre => (page_width - width) / 2.0,
        Anchor::Right => page_width - line.distance - width,
    };
    let baseline = match line.edge {
        Edge::Top => line.distance + above,
        Edge::Bottom => page_height - line.distance - below,
    };
    let area = Area { left, top: baseline - above, right: left + width, bottom: baseline + below };
    Ok((area, baseline))
}
