use mupdf::pdf::PdfDocument;
use mupdf::Font;

use super::marks::{expect_letters, Area};
use super::matrix::Matrix;
use super::page::to_display;
use super::printer::{add_resource, append, Letters, Printer};
use crate::{EngineError, Result};

/// Room around a letter for parts outside its box, relative to the text size.
const OVERHANG: f64 = 0.1;

/// See-through text over the middle of a page.
#[derive(Debug, Clone, PartialEq)]
pub struct Watermark {
    pub text: String,
    /// Along the diagonal of the page, rising to the right.
    pub diagonal: bool,
    /// Relative to the largest size that fits on the page, up to 1.
    pub size: f32,
    /// 1 hides what is below it.
    pub opacity: f32,
    pub colour: [f32; 3],
}

impl Watermark {
    /// Adds the text to the page content and returns the areas its letters cover.
    pub fn print(
        &self,
        doc: &mut PdfDocument,
        page: usize,
        printer: &mut Printer,
    ) -> Result<Vec<Area>> {
        expect_letters(&self.text)?;
        let within = |value: f32| value > 0.0 && value <= 1.0;
        if !within(self.size) || !within(self.opacity) {
            return Err(EngineError::Invalid("a watermark needs a size and strength".into()));
        }
        let (font, stored) = printer.font(doc)?;
        let shown = doc.load_pdf_page(i32::try_from(page).unwrap_or(i32::MAX))?;
        let bounds = shown.bounds()?;
        let letters = Letters::new(font, &self.text)?;
        let page_size = (f64::from(bounds.width()), f64::from(bounds.height()));
        let (size, to_display_page) = self.place(font, letters.width(), page_size)?;
        let to_page = to_display(&shown)?
            .inverse()
            .ok_or_else(|| EngineError::Invalid("the page has no size".into()))?;
        let Matrix([a, b, c, d, e, f]) = to_display_page.then(to_page);
        let mut object = shown.object();
        let font_name = add_resource(doc, &mut object, "Font", stored)?;
        let mut state = doc.new_dict()?;
        state.dict_put("ca", doc.new_real(self.opacity)?)?;
        let state_name = add_resource(doc, &mut object, "ExtGState", &state)?;
        let [red, green, blue] = self.colour;
        let text = format!(
            "/Artifact <</Type/Pagination/Subtype/Watermark>> BDC q /{state_name} gs \
             {red:.3} {green:.3} {blue:.3} rg BT /{font_name} {size:.3} Tf 0 Tr \
             {a:.5} {b:.5} {c:.5} {d:.5} {e:.3} {f:.3} Tm <{}> Tj ET Q EMC\n",
            letters.glyphs
        );
        append(doc, &mut object, &text)?;
        Ok(letter_areas(&letters.advances, font, size, to_display_page))
    }

    /// The text size, and where text drawn from the origin goes on the displayed page.
    fn place(&self, font: &Font, width: f32, (across, down): (f64, f64)) -> Result<(f64, Matrix)> {
        let (above, below) = heights(font);
        let (width, height) = (f64::from(width), above + below);
        if width <= 0.0 {
            return Err(EngineError::Invalid("the watermark has no text".into()));
        }
        let angle = if self.diagonal { down.atan2(across) } else { 0.0 };
        let (sin, cos) = angle.sin_cos();
        let largest =
            (across / (width * cos + height * sin)).min(down / (width * sin + height * cos));
        let size = largest * f64::from(self.size);
        let turned = Matrix([cos, -sin, -sin, -cos, across / 2.0, down / 2.0]);
        let centred = Matrix::moved(-width * size / 2.0, (below - above) * size / 2.0);
        Ok((size, centred.then(turned)))
    }
}

/// Above and below the baseline, relative to the text size.
fn heights(font: &Font) -> (f64, f64) {
    (f64::from(font.ascender()), f64::from(font.descender().abs()))
}

fn letter_areas(advances: &[f32], font: &Font, size: f64, to_display: Matrix) -> Vec<Area> {
    let (above, below) = heights(font);
    let mut left = 0.0;
    let area = |advance: &f32| {
        let right = left + f64::from(*advance);
        let across = [left - OVERHANG, right + OVERHANG];
        left = right;
        let corners = across.map(|x| {
            [-below - OVERHANG, above + OVERHANG].map(|y| to_display.apply(x * size, y * size))
        });
        super::bounds(corners.concat())
    };
    advances.iter().map(area).collect()
}
