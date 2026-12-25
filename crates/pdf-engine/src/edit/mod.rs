mod content;
mod font;
mod hidden;
mod line;
mod marks;
mod matrix;
mod page;
mod printer;
mod running;
mod select;
mod shown;
mod stamp;
mod watermark;

use std::collections::{BTreeMap, BTreeSet};

use mupdf::pdf::PdfDocument;

use crate::document::{parse, to_bytes, with_large_stack};
use crate::merge::is_signed;
use crate::{EngineError, Result};
use stamp::Stamps;

pub(crate) use hidden::{print_hidden, HiddenWord};
pub use line::Anchor;
pub use marks::{Area, Mark, Shape};
pub use page::{text_lines, Replacement, TextLine};
pub(crate) use printer::Printer;
pub use running::{Edge, Running};
pub use select::{select_text, Corners, Point};
pub use stamp::Stamp;
pub use watermark::Watermark;

/// Room around changed text for slanted and decorated letters, in points.
const MARGIN: f32 = 3.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Text(Replacement),
    Mark(Mark),
    Stamp(Stamp),
    Running(Running),
    /// At most one for a page.
    Watermark(Watermark),
}

/// The parts of a page that are allowed to differ from the original.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EditedPage {
    /// Where text was replaced or added.
    pub text: Vec<Area>,
    pub marks: Vec<Area>,
    /// Set if the last content stream of the page was added over everything else: where it
    /// can be seen. Without that stream the page is as it was.
    pub overlay: Option<Vec<Area>>,
}

impl EditedPage {
    pub fn areas(&self) -> impl Iterator<Item = &Area> {
        self.text.iter().chain(&self.marks).chain(self.overlay.iter().flatten())
    }
}

pub type EditedPages = BTreeMap<usize, EditedPage>;

pub struct Edited {
    pub pdf: Vec<u8>,
    /// What may differ from the original.
    pub pages: EditedPages,
    /// The file was signed; its signature no longer holds.
    pub was_signed: bool,
}

/// Applies changes, each to a zero-based page. Lines are numbered as in the unedited file.
pub fn edit(pdf: &[u8], changes: &[(usize, Change)]) -> Result<Edited> {
    with_large_stack(|| {
        let mut doc = parse(pdf)?;
        let was_signed = is_signed(&doc.catalog()?)?;
        let pages = apply(pdf, &mut doc, changes)?;
        Ok(Edited { pdf: to_bytes(&doc, true)?, pages, was_signed })
    })
}

/// Applies changes to an open document without saving it. `pdf` is the file it came from.
pub fn apply(
    pdf: &[u8],
    doc: &mut PdfDocument,
    changes: &[(usize, Change)],
) -> Result<EditedPages> {
    let mut edited = EditedPages::new();
    let (mut stamps, mut printer) = (Stamps::default(), Printer::default());
    let pages: BTreeSet<usize> = changes.iter().map(|(page, _)| *page).collect();
    for page in pages {
        let on_page = || changes.iter().filter(|(p, _)| *p == page).map(|(_, change)| change);
        let mut areas = EditedPage::default();
        let texts: Vec<_> = on_page()
            .filter_map(|change| match change {
                Change::Text(replacement) => Some(replacement),
                _ => None,
            })
            .collect();
        if !texts.is_empty() {
            let replaced = page::replace_text(pdf, doc, page, &texts)?;
            areas.text.extend(replaced.into_iter().map(around));
        }
        for change in on_page() {
            match change {
                Change::Text(_) | Change::Watermark(_) => {}
                Change::Running(line) => {
                    areas.text.push(grown(line.print(doc, page, &mut printer)?));
                }
                Change::Stamp(stamp) => {
                    stamps.add(doc, page, stamp)?;
                    areas.marks.push(grown(stamp.area));
                }
                Change::Mark(mark) => {
                    let area = grown(marks::draw(doc, page, mark)?);
                    match mark.shape {
                        Shape::Text { .. } => areas.text.push(area),
                        _ => areas.marks.push(area),
                    }
                }
            }
        }
        areas.overlay = add_watermark(doc, page, on_page(), &mut printer)?;
        edited.insert(page, areas);
    }
    Ok(edited)
}

/// Comes after all other changes, so that its content stream is the last one.
fn add_watermark<'a>(
    doc: &mut PdfDocument,
    page: usize,
    changes: impl Iterator<Item = &'a Change>,
    printer: &mut Printer,
) -> Result<Option<Vec<Area>>> {
    let mut wanted = changes.filter_map(|change| match change {
        Change::Watermark(watermark) => Some(watermark),
        _ => None,
    });
    match (wanted.next(), wanted.next()) {
        (None, _) => Ok(None),
        (Some(watermark), None) => watermark.print(doc, page, printer).map(Some),
        _ => Err(EngineError::Invalid("a page can get one watermark at a time".into())),
    }
}

fn around(corners: [(f64, f64); 4]) -> Area {
    grown(bounds(corners))
}

fn bounds(points: impl IntoIterator<Item = (f64, f64)>) -> Area {
    let none = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut across, mut down) = (none, none);
    for (x, y) in points {
        across = (across.0.min(x as f32), across.1.max(x as f32));
        down = (down.0.min(y as f32), down.1.max(y as f32));
    }
    Area { left: across.0, top: down.0, right: across.1, bottom: down.1 }
}

fn grown(area: Area) -> Area {
    Area {
        left: area.left - MARGIN,
        top: area.top - MARGIN,
        right: area.right + MARGIN,
        bottom: area.bottom + MARGIN,
    }
}
