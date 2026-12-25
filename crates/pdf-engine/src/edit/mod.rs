mod content;
mod font;
mod line;
mod marks;
mod matrix;
mod page;
mod running;
mod select;
mod shown;
mod stamp;

use std::collections::{BTreeMap, BTreeSet};

use mupdf::pdf::PdfDocument;

use crate::document::{parse, to_bytes, with_large_stack};
use crate::merge::is_signed;
use crate::Result;
use running::Printer;
use stamp::Stamps;

pub use line::Anchor;
pub use marks::{Area, Mark, Shape};
pub use page::{text_lines, Replacement, TextLine};
pub use running::{Edge, Running};
pub use select::{select_text, Corners, Point};
pub use stamp::Stamp;

/// Room around changed text for slanted and decorated letters, in points.
const MARGIN: f32 = 3.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Text(Replacement),
    Mark(Mark),
    Stamp(Stamp),
    Running(Running),
}

/// The parts of a page that are allowed to differ from the original.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EditedPage {
    /// Where text was replaced or added.
    pub text: Vec<Area>,
    pub marks: Vec<Area>,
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
                Change::Text(_) => {}
                Change::Running(line) => {
                    areas.text.push(grown(printer.add(doc, page, line)?));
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
        edited.insert(page, areas);
    }
    Ok(edited)
}

fn around(corners: [(f64, f64); 4]) -> Area {
    let smallest = |values: [f64; 4]| values.into_iter().fold(f64::INFINITY, f64::min) as f32;
    let largest = |values: [f64; 4]| values.into_iter().fold(f64::NEG_INFINITY, f64::max) as f32;
    let (across, down) = (corners.map(|c| c.0), corners.map(|c| c.1));
    grown(Area {
        left: smallest(across),
        top: smallest(down),
        right: largest(across),
        bottom: largest(down),
    })
}

fn grown(area: Area) -> Area {
    Area {
        left: area.left - MARGIN,
        top: area.top - MARGIN,
        right: area.right + MARGIN,
        bottom: area.bottom + MARGIN,
    }
}
