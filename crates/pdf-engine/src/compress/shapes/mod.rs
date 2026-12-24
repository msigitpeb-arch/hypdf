mod grid;
mod outline;

use std::collections::{BTreeMap, BTreeSet};

use mupdf::pdf::{PdfDocument, PdfObject};
use mupdf::Buffer;
use rayon::prelude::*;

use super::Container;
use crate::object::{get, items};
use crate::Result;
use grid::Grid;
use outline::Outline;

/// Shorter page contents are not worth rewriting.
const MIN_CONTENT: usize = 100_000;
/// Followed by the object number, so that name and reference repeat and compress well.
const PREFIX: &str = "PtShape";
/// In a PDF every stored outline is packed on its own and needs an index entry. That pays
/// off only when it saves this many bytes of path on other pages.
const WORTH_STORING: usize = 1_500;

struct Drawing {
    page: i32,
    stream: PdfObject,
    content: Vec<u8>,
    placed: Vec<Placed>,
}

/// An outline at `start..end` of the content, reduced to a shared path plus its position.
struct Placed {
    start: usize,
    end: usize,
    before: String,
    path: Vec<u8>,
}

/// Some generators draw every letter as its own outline. Equal outlines are stored once
/// and reused where that is smaller. Returns the pages whose drawing instructions were
/// rewritten.
pub fn share(doc: &mut PdfDocument, container: Container) -> Result<BTreeSet<usize>> {
    let drawings = find_drawings(doc)?;
    let mut numbers = stored_paths(&drawings, container);
    let mut forms = BTreeMap::new();
    for (path, number) in &mut numbers {
        let dict = doc.new_object_from_str("<</Subtype/Form/BBox[-9999 -9999 9999 9999]>>")?;
        let form = doc.add_stream(&Buffer::from_bytes(path)?, Some(&dict), false)?;
        *number = form.as_indirect()?;
        forms.insert(*number, form);
    }
    let mut changed = BTreeSet::new();
    for mut drawing in drawings {
        let (content, used) = rewrite(&drawing, &numbers);
        drawing.stream.write_stream_buffer(&Buffer::from_bytes(&content)?)?;
        add_resources(doc, &mut doc.find_page(drawing.page)?, &forms, &used)?;
        changed.extend(usize::try_from(drawing.page));
    }
    Ok(changed)
}

/// The outlines to store once, with room for their object numbers. Sorted order puts similar
/// outlines next to each other. A zip packs them together, so there even outlines used once
/// belong here.
fn stored_paths(drawings: &[Drawing], container: Container) -> BTreeMap<Vec<u8>, i32> {
    let mut uses: BTreeMap<&[u8], usize> = BTreeMap::new();
    for drawing in drawings {
        let paths: BTreeSet<&[u8]> = drawing.placed.iter().map(|p| p.path.as_slice()).collect();
        for path in paths {
            *uses.entry(path).or_default() += 1;
        }
    }
    let is_stored = |path: &[u8], pages: usize| {
        container == Container::Zip || (pages - 1) * path.len() > WORTH_STORING
    };
    let stored = uses.into_iter().filter(|(path, pages)| is_stored(path, *pages));
    stored.map(|(path, _)| (path.to_vec(), 0)).collect()
}

fn find_drawings(doc: &PdfDocument) -> Result<Vec<Drawing>> {
    let mut large = Vec::new();
    for page in 0..doc.page_count()? {
        for stream in contents(&doc.find_page(page)?)? {
            let content = stream.read_stream()?;
            if content.len() >= MIN_CONTENT {
                large.push((page, stream, content));
            }
        }
    }
    let bytes: Vec<&[u8]> = large.iter().map(|(_, _, content)| content.as_slice()).collect();
    let placed: Vec<Vec<Placed>> = bytes.into_par_iter().map(place).collect();
    let drawings = large.into_iter().zip(placed).map(|((page, stream, content), placed)| Drawing {
        page,
        stream,
        content,
        placed,
    });
    Ok(drawings.filter(Drawing::is_mostly_outlines).collect())
}

impl Drawing {
    fn is_mostly_outlines(&self) -> bool {
        let covered: usize = self.placed.iter().map(|p| p.end - p.start).sum();
        covered > self.content.len() / 2
    }
}

fn contents(page: &PdfObject) -> Result<Vec<PdfObject>> {
    match get(page, "Contents")? {
        Some(stream) if stream.is_stream()? => Ok(vec![stream]),
        Some(list) => items(&list),
        None => Ok(Vec::new()),
    }
}

fn place(content: &[u8]) -> Vec<Placed> {
    let outlines = outline::find_all(content);
    let grid = Grid::detect(&outlines);
    outlines.iter().map(|outline| reduce(outline, &grid)).collect()
}

fn reduce(outline: &Outline, grid: &Grid) -> Placed {
    let (scale, path) = grid.path(outline);
    let (x, y) = (outline::short(outline.place.0, 3), outline::short(outline.place.1, 3));
    Placed {
        start: outline.start,
        end: outline.end,
        before: format!("q {} 0 0 {} {x} {y} cm {} ", scale.0, scale.1, outline.colour),
        path,
    }
}

fn rewrite(drawing: &Drawing, numbers: &BTreeMap<Vec<u8>, i32>) -> (Vec<u8>, BTreeSet<i32>) {
    let mut out = Vec::with_capacity(drawing.content.len() / 4);
    let mut used = BTreeSet::new();
    let mut position = 0;
    for placed in &drawing.placed {
        out.extend_from_slice(&drawing.content[position..placed.start]);
        out.extend_from_slice(placed.before.as_bytes());
        if let Some(number) = numbers.get(&placed.path) {
            out.extend_from_slice(format!("/{PREFIX}{number} Do").as_bytes());
            used.insert(*number);
        } else {
            out.extend_from_slice(&placed.path);
        }
        out.extend_from_slice(b" Q");
        position = placed.end;
    }
    out.extend_from_slice(&drawing.content[position..]);
    (out, used)
}

/// The page may share its resources with others, so it gets its own copy.
fn add_resources(
    doc: &PdfDocument,
    page: &mut PdfObject,
    forms: &BTreeMap<i32, PdfObject>,
    used: &BTreeSet<i32>,
) -> Result<()> {
    let copy = |dict: Option<PdfObject>| match dict {
        Some(dict) if dict.is_dict()? => dict.copy_dict(),
        _ => doc.new_dict(),
    };
    let mut resources = copy(page.get_dict_inheritable("Resources")?)?;
    let mut objects = copy(get(&resources, "XObject")?)?;
    for number in used {
        objects.dict_put(format!("{PREFIX}{number}"), forms[number].try_clone()?)?;
    }
    resources.dict_put("XObject", objects)?;
    page.dict_put("Resources", resources)?;
    Ok(())
}
