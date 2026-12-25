use std::fmt::Write;

use mupdf::pdf::{PdfDocument, PdfObject};
use mupdf::{Buffer, Font};

use super::content::operations;
use super::line::Anchor;
use super::marks::{expect_letters, Area, FONT_FILE};
use super::matrix::Matrix;
use super::page::{page_content, to_display};
use crate::object::{get, items};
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

/// Prints lines as part of the page content. The font is stored once for all pages.
#[derive(Default)]
pub struct Printer(Option<(Font, PdfObject)>);

impl Printer {
    /// Returns the area the text covers.
    pub fn add(&mut self, doc: &mut PdfDocument, page: usize, line: &Running) -> Result<Area> {
        expect_letters(&line.text)?;
        let (font, stored) = self.font(doc)?;
        let shown = doc.load_pdf_page(i32::try_from(page).unwrap_or(i32::MAX))?;
        let bounds = shown.bounds()?;
        let (glyphs, width) = lay_out(font, &line.text)?;
        let (area, baseline) = place(line, font, width, (bounds.width(), bounds.height()))?;
        let to_page = to_display(&shown)?
            .inverse()
            .ok_or_else(|| EngineError::Invalid("the page has no size".into()))?;
        let upright = Matrix([1.0, 0.0, 0.0, -1.0, f64::from(area.left), f64::from(baseline)]);
        let Matrix([a, b, c, d, e, f]) = upright.then(to_page);
        let mut object = shown.object();
        let name = add_font(doc, &mut object, stored)?;
        let part = match line.edge {
            Edge::Top => "Header",
            Edge::Bottom => "Footer",
        };
        let text = format!(
            "/Artifact <</Type/Pagination/Subtype/{part}>> BDC q BT /{name} {} Tf 0 g 0 Tr \
             {a:.5} {b:.5} {c:.5} {d:.5} {e:.3} {f:.3} Tm <{glyphs}> Tj ET Q EMC\n",
            line.size
        );
        append(doc, &mut object, &text)?;
        Ok(area)
    }

    fn font(&mut self, doc: &mut PdfDocument) -> Result<&(Font, PdfObject)> {
        if self.0.is_none() {
            let font = Font::new(FONT_FILE)?;
            let stored = doc.add_font(&font)?;
            self.0 = Some((font, stored));
        }
        self.0.as_ref().ok_or_else(|| EngineError::Invalid("the font is missing".into()))
    }
}

/// The letters as the font numbers them, and their width relative to the font size.
fn lay_out(font: &Font, text: &str) -> Result<(String, f32)> {
    let (mut glyphs, mut width) = (String::new(), 0.0);
    for letter in text.chars() {
        let glyph = font.encode_character(letter as i32)?;
        width += font.advance_glyph(glyph)?;
        write!(glyphs, "{glyph:04x}").map_err(|e| EngineError::Invalid(e.to_string()))?;
    }
    Ok((glyphs, width))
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

/// Pages can share or inherit their resources, so the page gets its own list.
fn add_font(doc: &PdfDocument, page: &mut PdfObject, font: &PdfObject) -> Result<String> {
    let mut resources = match page.get_dict_inheritable("Resources")? {
        Some(shared) => shared.copy_dict()?,
        None => doc.new_dict()?,
    };
    let mut fonts = match get(&resources, "Font")? {
        Some(shared) => shared.copy_dict()?,
        None => doc.new_dict()?,
    };
    let mut number = 0;
    let mut name = String::from("Running0");
    while let Some(known) = get(&fonts, &name)? {
        if known.is_indirect()? && known.as_indirect()? == font.as_indirect()? {
            return Ok(name);
        }
        number += 1;
        name = format!("Running{number}");
    }
    fonts.dict_put(name.as_str(), font.clone())?;
    resources.dict_put("Font", fonts)?;
    page.dict_put("Resources", resources)?;
    Ok(name)
}

/// Adds drawing instructions after the content, which can leave its own settings behind.
fn append(doc: &mut PdfDocument, page: &mut PdfObject, added: &str) -> Result<()> {
    let content = page_content(page)?;
    let (unopened, unclosed) = unbalanced(&content);
    let mut stream = |data: &[u8]| -> Result<PdfObject> {
        Ok(doc.add_stream(&Buffer::from_bytes(data)?, None, false)?)
    };
    let mut parts = vec![stream(b"q\n")?];
    if unopened.is_empty() {
        match get(page, "Contents")? {
            Some(list) if list.is_array()? => parts.extend(items(&list)?),
            Some(single) => parts.push(single),
            None => {}
        }
    } else {
        parts.push(stream(&without(&content, &unopened))?);
    }
    parts.push(stream(format!("\n{}{added}", "Q ".repeat(unclosed + 1)).as_bytes())?);
    let mut contents = doc.new_array()?;
    for part in parts {
        contents.array_push(part)?;
    }
    Ok(page.dict_put("Contents", contents)?)
}

/// Where the content restores settings it never saved, which readers ignore, and how many
/// saved settings it never restores.
fn unbalanced(content: &[u8]) -> (Vec<std::ops::Range<usize>>, usize) {
    let (mut unopened, mut depth) = (Vec::new(), 0);
    for operation in operations(content) {
        match operation.name {
            b"q" => depth += 1,
            b"Q" if depth == 0 => unopened.push(operation.place),
            b"Q" => depth -= 1,
            _ => {}
        }
    }
    (unopened, depth)
}

fn without(content: &[u8], places: &[std::ops::Range<usize>]) -> Vec<u8> {
    let mut kept = content.to_vec();
    for place in places {
        kept[place.clone()].fill(b' ');
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_settings_that_are_not_restored_or_never_saved() {
        let content = b"q 1 0 0 1 0 0 cm Q Q q q (Q) Tj Q";
        let (unopened, unclosed) = unbalanced(content);
        assert_eq!((unopened.len(), unclosed), (1, 1));
        assert_eq!(without(content, &unopened), b"q 1 0 0 1 0 0 cm Q   q q (Q) Tj Q");
    }
}
