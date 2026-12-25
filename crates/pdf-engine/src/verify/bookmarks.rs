use std::path::PathBuf;

use mupdf::pdf::PdfDocument;
use mupdf::Outline;

use super::pairs::Places;
use crate::document::open_with;
use crate::Result;

/// The source files and the password that opens them.
type Sources<'a> = (&'a [PathBuf], Option<&'a str>);

/// A merged file has one bookmark per source with the source's own bookmarks below it;
/// a single processed file keeps its bookmarks as they are.
pub fn preserved(
    (sources, password): Sources,
    starts: &[usize],
    result: &PdfDocument,
) -> Result<bool> {
    let after = result.outlines()?;
    for (index, path) in sources.iter().enumerate() {
        let before = open_with(path, password)?.outlines()?;
        let kept = match after.get(index) {
            Some(entry) if after.len() == sources.len() && page(entry) == Some(starts[index]) => {
                same(&before, &entry.down, starts[index])
            }
            _ => false,
        };
        if !kept && !(sources.len() == 1 && same(&before, &after, 0)) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Bookmarks to pages in the result are all there, in order, and point at those pages.
pub fn follow_pages(
    (sources, password): Sources,
    places: &Places,
    result: &PdfDocument,
) -> Result<bool> {
    let mut expected = Vec::new();
    for (file, path) in sources.iter().enumerate() {
        collect(
            &open_with(path, password)?.outlines()?,
            &|page| places.of(file, page),
            &mut expected,
        );
    }
    let mut found = Vec::new();
    let after = result.outlines()?;
    if sources.len() == 1 {
        collect(&after, &Some, &mut found);
    } else {
        after.iter().for_each(|file| collect(&file.down, &Some, &mut found));
    }
    Ok(expected == found)
}

fn collect(
    items: &[Outline],
    place: &dyn Fn(usize) -> Option<usize>,
    found: &mut Vec<(String, usize)>,
) {
    for item in items {
        if let Some(place) = page(item).and_then(place) {
            found.push((item.title.clone(), place));
        }
        collect(&item.down, place, found);
    }
}

fn page(entry: &Outline) -> Option<usize> {
    entry.dest.as_ref().map(|d| d.loc.page_number as usize)
}

fn same(before: &[Outline], after: &[Outline], offset: usize) -> bool {
    before.len() == after.len()
        && before.iter().zip(after).all(|(a, b)| {
            a.title == b.title
                && page(a).map(|p| p + offset) == page(b)
                && same(&a.down, &b.down, offset)
        })
}
