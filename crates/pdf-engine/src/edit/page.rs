use std::collections::HashMap;

use mupdf::pdf::{PdfDocument, PdfObject, PdfPage};
use mupdf::Buffer;

use super::content::{operations, Operation};
use super::font::{page_fonts, Font};
use super::line::{lines, Anchor, Line};
use super::matrix::Matrix;
use super::shown::{shown_text, Shown};
use crate::object::{get, items};
use crate::{EngineError, Result};

/// New text for one line of a page.
#[derive(Debug, Clone, PartialEq)]
pub struct Replacement {
    /// Number of the line in `text_lines` of the unedited page.
    pub line: usize,
    pub text: String,
    pub anchor: Anchor,
}

/// A line of text that can be edited.
#[derive(Debug, Clone, PartialEq)]
pub struct TextLine {
    pub text: String,
    /// Top left, top right, bottom left and bottom right corner as the text reads, in points
    /// from the top left of the displayed page.
    pub corners: [(f64, f64); 4],
}

/// The lines of a page whose text can be replaced.
pub fn text_lines(pdf: &[u8], page: usize) -> Result<Vec<TextLine>> {
    let doc = PdfDocument::from_bytes(pdf)?;
    let page = i32::try_from(page).unwrap_or(i32::MAX);
    let page_text = PageText::read(pdf, &doc, page)?;
    Ok(page_text.lines.iter().map(describe).collect())
}

fn describe(line: &Line) -> TextLine {
    TextLine { text: line.text(), corners: line.corners(line.extent()) }
}

struct PageText {
    fonts: HashMap<Vec<u8>, Font>,
    content: Vec<u8>,
    shown: Vec<Shown>,
    lines: Vec<Line>,
    number: i32,
}

impl PageText {
    fn read(pdf: &[u8], doc: &PdfDocument, number: i32) -> Result<Self> {
        let page = doc.load_pdf_page(number)?;
        let content = page_content(&page.object())?;
        let found: Vec<Operation<'_>> = operations(&content);
        let fonts = page_fonts(pdf, number)?;
        let shown = shown_text(&content, &found, &fonts, to_display(&page)?);
        let lines = lines(&shown);
        Ok(Self { fonts, content, shown, lines, number })
    }
}

/// From the page's own coordinates to points from the top left of the displayed page.
pub fn to_display(page: &PdfPage) -> Result<Matrix> {
    Ok(page.ctm()?.into())
}

pub fn page_content(page: &PdfObject) -> Result<Vec<u8>> {
    let Some(contents) = get(page, "Contents")? else {
        return Ok(Vec::new());
    };
    if contents.is_stream()? {
        return Ok(contents.read_stream()?);
    }
    let mut content = Vec::new();
    for part in items(&contents)? {
        if part.is_stream()? {
            content.extend(part.read_stream()?);
            content.push(b'\n');
        }
    }
    Ok(content)
}

/// Replaces text on one page and returns the corners of the areas it covered or covers now.
/// `pdf` is the unedited file `doc` was opened from.
pub fn replace_text(
    pdf: &[u8],
    doc: &mut PdfDocument,
    page: usize,
    replacements: &[&Replacement],
) -> Result<Vec<[(f64, f64); 4]>> {
    let text = PageText::read(pdf, doc, i32::try_from(page).unwrap_or(i32::MAX))?;
    let mut changes = Vec::new();
    let mut areas = Vec::new();
    for replacement in replacements {
        let line = text.lines.get(replacement.line);
        let line = line.ok_or_else(|| EngineError::Invalid("no such text on the page".into()))?;
        let font = line.font(&text.shown).and_then(|name| text.fonts.get(name));
        let font = font.ok_or_else(|| EngineError::Invalid("the font is missing".into()))?;
        let new = line.rewrite(&text.shown, font, &replacement.text, replacement.anchor)?;
        areas.extend([line.corners(line.extent()), line.corners(new.extent)]);
        let place = |index: usize| text.shown[index].place.clone();
        changes.extend(new.instructions.into_iter().map(|(index, new)| (place(index), new)));
    }
    changes.sort_by_key(|(place, _)| place.start);
    let mut content = Vec::with_capacity(text.content.len());
    let mut copied = 0;
    for (place, new) in changes {
        content.extend_from_slice(&text.content[copied..place.start]);
        content.extend_from_slice(new.as_bytes());
        copied = place.end;
    }
    content.extend_from_slice(&text.content[copied..]);
    // Pages can share their content, so the page gets a stream of its own.
    let stream = doc.add_stream(&Buffer::from_bytes(&content)?, None, false)?;
    doc.find_page(text.number)?.dict_put("Contents", stream)?;
    Ok(areas)
}
