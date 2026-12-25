use std::fmt::Write;

use mupdf::pdf::{PdfDocument, PdfObject};
use mupdf::{Buffer, Font};

use super::content::operations;
use super::marks::FONT_FILE;
use super::page::page_content;
use crate::object::{get, items};
use crate::{EngineError, Result};

/// Holds the font for text in the page content, stored once for all pages.
#[derive(Default)]
pub struct Printer(Option<(Font, PdfObject)>);

impl Printer {
    pub fn font(&mut self, doc: &mut PdfDocument) -> Result<&(Font, PdfObject)> {
        if self.0.is_none() {
            let font = Font::new(FONT_FILE)?;
            let stored = doc.add_font(&font)?;
            self.0 = Some((font, stored));
        }
        self.0.as_ref().ok_or_else(|| EngineError::Invalid("the font is missing".into()))
    }
}

/// Text as the font numbers and spaces it. Widths are relative to the font size.
pub struct Letters {
    /// Hexadecimal, for a PDF string.
    pub glyphs: String,
    pub advances: Vec<f32>,
}

impl Letters {
    pub fn new(font: &Font, text: &str) -> Result<Self> {
        let (mut glyphs, mut advances) = (String::new(), Vec::new());
        for letter in text.chars() {
            let glyph = font.encode_character(letter as i32)?;
            advances.push(font.advance_glyph(glyph)?);
            write!(glyphs, "{glyph:04x}").map_err(|e| EngineError::Invalid(e.to_string()))?;
        }
        Ok(Self { glyphs, advances })
    }

    pub fn width(&self) -> f32 {
        self.advances.iter().sum()
    }
}

/// Makes a font or setting usable on a page and returns its name there. Pages can share or
/// inherit their resources, so the page gets its own list.
pub fn add_resource(
    doc: &PdfDocument,
    page: &mut PdfObject,
    kind: &str,
    added: &PdfObject,
) -> Result<String> {
    let mut resources = match page.get_dict_inheritable("Resources")? {
        Some(shared) => shared.copy_dict()?,
        None => doc.new_dict()?,
    };
    let mut list = match get(&resources, kind)? {
        Some(shared) => shared.copy_dict()?,
        None => doc.new_dict()?,
    };
    let mut number = 0;
    let mut name = String::from("Added0");
    while let Some(known) = get(&list, &name)? {
        if known.is_indirect()?
            && added.is_indirect()?
            && known.as_indirect()? == added.as_indirect()?
        {
            return Ok(name);
        }
        number += 1;
        name = format!("Added{number}");
    }
    list.dict_put(name.as_str(), added.clone())?;
    resources.dict_put(kind, list)?;
    page.dict_put("Resources", resources)?;
    Ok(name)
}

/// Adds drawing instructions after the content, which can leave its own settings behind.
/// They become the last content stream.
pub fn append(doc: &mut PdfDocument, page: &mut PdfObject, added: &str) -> Result<()> {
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
    parts.push(stream(format!("\n{}\n", "Q ".repeat(unclosed + 1)).as_bytes())?);
    parts.push(stream(added.as_bytes())?);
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
