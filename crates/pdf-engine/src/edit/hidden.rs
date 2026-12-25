use std::fmt::Write;

use mupdf::pdf::PdfDocument;

use super::matrix::Matrix;
use super::page::to_display;
use super::printer::{add_resource, append, Letters, Printer};
use crate::{EngineError, Result};

/// A word to put invisibly over its picture. Positions are in points from the top left of the
/// displayed page.
#[derive(Debug, Clone, PartialEq)]
pub struct HiddenWord {
    pub text: String,
    /// Where its baseline starts and ends, in reading direction.
    pub start: (f64, f64),
    pub end: (f64, f64),
    pub height: f64,
}

impl HiddenWord {
    fn length(&self) -> f64 {
        (self.end.0 - self.start.0).hypot(self.end.1 - self.start.1)
    }

    /// From the upright word at the origin to the displayed page.
    fn to_display(&self) -> Matrix {
        let length = self.length();
        let (x, y) = ((self.end.0 - self.start.0) / length, (self.end.1 - self.start.1) / length);
        Matrix([x, y, y, -x, self.start.0, self.start.1])
    }

    /// Whether a letter that starts at this point is on the word. A letter can start a little
    /// before its ink, and its baseline can be a little lower.
    pub fn covers(&self, (x, y): (f64, f64)) -> bool {
        let Some(to_word) = self.to_display().inverse() else {
            return false;
        };
        let (along, above) = to_word.apply(x, y);
        let room = self.height / 2.0;
        (-room..=self.length()).contains(&along) && (-room..=self.height).contains(&above)
    }
}

/// Adds words that can be found and copied but not seen.
pub fn print_hidden(
    doc: &mut PdfDocument,
    page: usize,
    words: &[HiddenWord],
    printer: &mut Printer,
) -> Result<()> {
    let (font, stored) = printer.font(doc)?;
    let shown = doc.load_pdf_page(i32::try_from(page).unwrap_or(i32::MAX))?;
    let to_page = to_display(&shown)?
        .inverse()
        .ok_or_else(|| EngineError::Invalid("the page has no size".into()))?;
    let mut object = shown.object();
    let name = add_resource(doc, &mut object, "Font", stored)?;
    let mut text = String::from("q BT 3 Tr\n");
    for word in words {
        let has_letter = |letter: &char| font.encode_character(*letter as i32).is_ok_and(|g| g > 0);
        let known: String = word.text.chars().filter(has_letter).collect();
        let width = f64::from(Letters::new(font, &known)?.width()) * word.height;
        if width <= 0.0 || word.length() <= 0.0 {
            continue;
        }
        // The space keeps words apart for programs that do not look at the gaps.
        let glyphs = Letters::new(font, &format!("{known} "))?.glyphs;
        let stretch = 100.0 * word.length() / width;
        let Matrix([a, b, c, d, e, f]) = word.to_display().then(to_page);
        writeln!(
            text,
            "/{name} {:.2} Tf {stretch:.2} Tz {a:.5} {b:.5} {c:.5} {d:.5} {e:.2} {f:.2} Tm <{glyphs}> Tj",
            word.height
        )
        .map_err(|e| EngineError::Invalid(e.to_string()))?;
    }
    text.push_str("ET Q\n");
    append(doc, &mut object, &text)
}
