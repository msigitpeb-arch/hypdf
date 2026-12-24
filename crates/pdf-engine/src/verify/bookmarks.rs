use std::path::PathBuf;

use mupdf::pdf::PdfDocument;
use mupdf::Outline;

use crate::document::open;
use crate::Result;

/// A merged file has one bookmark per source with the source's own bookmarks below it;
/// a single processed file keeps its bookmarks as they are.
pub fn preserved(sources: &[PathBuf], starts: &[usize], result: &PdfDocument) -> Result<bool> {
    let after = result.outlines()?;
    for (index, path) in sources.iter().enumerate() {
        let before = open(path)?.outlines()?;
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
