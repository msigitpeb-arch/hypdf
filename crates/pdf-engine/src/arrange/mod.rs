mod edit;
mod prune;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use mupdf::pdf::{PdfDocument, PdfObject};

use crate::document::{open, to_bytes, to_bytes_merging_duplicates, with_large_stack};
use crate::merge::{self, Warning};
use crate::object::{get, items};
use crate::{EngineError, Result};

pub use edit::{Margins, PageEdit};

const INHERITED: [&str; 4] = ["Resources", "MediaBox", "CropBox", "Rotate"];

/// One page of the result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PagePick {
    /// Index into the list of source files.
    pub file: usize,
    /// Zero-based page in that file.
    pub page: usize,
    pub edit: PageEdit,
}

/// Builds a PDF from the picked pages, in that order. Merge, split, extract, delete,
/// reorder, duplicate, rotate and crop are all lists of picks.
pub fn arrange(sources: &[PathBuf], picks: &[PagePick]) -> Result<(Vec<u8>, Vec<Warning>)> {
    if picks.is_empty() {
        return Err(EngineError::Invalid("no pages selected".into()));
    }
    with_large_stack(|| {
        let docs = sources.iter().map(|path| open(path)).collect::<Result<Vec<_>>>()?;
        let plan = Plan::new(&docs, picks)?;
        let (mut doc, mut warnings) = if docs.len() == 1 && plan.dropped.is_empty() {
            keep_whole(docs, sources, &plan)?
        } else {
            merge::assemble_parts(sources, blank_unused(docs, &plan)?)?
        };
        rearrange(&mut doc, picks, &plan)?;
        warnings.dedup();
        // Equal page objects would become one page listed twice, which some readers reject.
        let bytes = if plan.has_duplicates {
            to_bytes(&doc, true)?
        } else {
            to_bytes_merging_duplicates(&doc)?
        };
        Ok((bytes, warnings))
    })
}

struct Plan {
    /// Number of the first page of each file when all files are joined.
    starts: Vec<usize>,
    order: Vec<usize>,
    dropped: BTreeSet<usize>,
    has_duplicates: bool,
}

impl Plan {
    fn new(docs: &[PdfDocument], picks: &[PagePick]) -> Result<Self> {
        let mut starts = Vec::with_capacity(docs.len() + 1);
        let mut total = 0;
        for doc in docs {
            starts.push(total);
            total += usize::try_from(doc.page_count()?).unwrap_or(0);
        }
        starts.push(total);
        let mut order = Vec::with_capacity(picks.len());
        for pick in picks {
            let position = starts.get(pick.file).map(|start| start + pick.page);
            let end = starts.get(pick.file + 1).copied().unwrap_or(0);
            match position {
                Some(position) if position < end => order.push(position),
                _ => return Err(EngineError::Invalid(format!("no page {}", pick.page + 1))),
            }
        }
        let used: BTreeSet<usize> = order.iter().copied().collect();
        let dropped = (0..total).filter(|page| !used.contains(page)).collect();
        Ok(Self { has_duplicates: used.len() < order.len(), starts, order, dropped })
    }

    fn keeps_order(&self) -> bool {
        self.order.iter().enumerate().all(|(index, page)| index == *page)
    }
}

/// With every page of one file in use, all document-level structures can stay.
fn keep_whole(
    mut docs: Vec<PdfDocument>,
    sources: &[PathBuf],
    plan: &Plan,
) -> Result<(PdfDocument, Vec<Warning>)> {
    let doc = docs.remove(0);
    let mut catalog = doc.catalog()?;
    let mut warnings = Vec::new();
    if merge::is_signed(&catalog)? {
        warnings.push(Warning::SignatureInvalidated(sources[0].clone()));
    }
    if !plan.keeps_order() && get(&catalog, "PageLabels")?.is_some() {
        catalog.dict_delete("PageLabels")?;
        warnings.push(Warning::PageLabelsDropped(sources[0].clone()));
    }
    Ok((doc, warnings))
}

/// Unused pages are emptied before anything is copied, so none of their content can end up
/// in the result. The empty pages keep the page numbers valid until links are resolved.
fn blank_unused(docs: Vec<PdfDocument>, plan: &Plan) -> Result<Vec<PdfDocument>> {
    for (doc, start) in docs.iter().zip(&plan.starts) {
        for number in 0..doc.page_count()? {
            if !plan.dropped.contains(&(start + number as usize)) {
                continue;
            }
            let mut page = doc.find_page(number)?;
            let mut blank = doc.new_dict()?;
            for key in ["Type", "Parent"] {
                if let Some(value) = get(&page, key)? {
                    blank.dict_put(key, value)?;
                }
            }
            page.write_object(&blank)?;
        }
    }
    Ok(docs)
}

fn rearrange(doc: &mut PdfDocument, picks: &[PagePick], plan: &Plan) -> Result<()> {
    let mut pages = Vec::new();
    for number in 0..doc.page_count()? {
        pages.push(own_attributes(doc.find_page(number)?)?);
    }
    let mut seen = HashSet::new();
    let mut result = Vec::with_capacity(plan.order.len());
    for position in &plan.order {
        let page = &pages[*position];
        result.push(if seen.insert(*position) { page.try_clone()? } else { copy(doc, page)? });
    }
    if !plan.dropped.is_empty() {
        let dropped = plan.dropped.iter().map(|p| Ok(pages[*p].as_indirect()?));
        prune::references(doc, &dropped.collect::<Result<_>>()?, &result)?;
    }
    let mut root = get(&doc.catalog()?, "Pages")?
        .ok_or_else(|| EngineError::Invalid("the document has no page tree".into()))?;
    let mut kids = doc.new_array()?;
    for (page, pick) in result.iter_mut().zip(picks) {
        pick.edit.apply(page)?;
        page.dict_put("Parent", root.try_clone()?)?;
        kids.array_push(page.try_clone()?)?;
    }
    root.dict_put("Kids", kids)?;
    root.dict_put("Count", PdfObject::new_int(i32::try_from(picks.len()).unwrap_or(0))?)?;
    for key in INHERITED {
        root.dict_delete(key)?;
    }
    Ok(())
}

/// Page tree nodes may hold values for all pages below them; the new tree is flat.
fn own_attributes(mut page: PdfObject) -> Result<PdfObject> {
    for key in INHERITED {
        if get(&page, key)?.is_none() {
            if let Some(value) = page.get_dict_inheritable(key)? {
                page.dict_put(key, value)?;
            }
        }
    }
    Ok(page)
}

/// A second copy shares content and images with the first but has its own annotations.
fn copy(doc: &mut PdfDocument, page: &PdfObject) -> Result<PdfObject> {
    let mut copied = doc.add_object(&page.copy_dict()?)?;
    copied.dict_delete("StructParents")?;
    let Some(list) = get(page, "Annots")? else {
        return Ok(copied);
    };
    let mut copies = HashMap::new();
    let mut annotations = doc.new_array()?;
    for annotation in items(&list)? {
        if !annotation.is_dict()? {
            continue;
        }
        let mut own = doc.add_object(&annotation.copy_dict()?)?;
        own.dict_put("P", copied.try_clone()?)?;
        own.dict_delete("StructParent")?;
        if annotation.is_indirect()? {
            copies.insert(annotation.as_indirect()?, own.try_clone()?);
        }
        annotations.array_push(own)?;
    }
    for mut own in items(&annotations)? {
        refer_to_copies(&mut own, &copies)?;
    }
    copied.dict_put("Annots", annotations)?;
    Ok(copied)
}

/// A comment, its popup window and its replies refer to each other.
fn refer_to_copies(annotation: &mut PdfObject, copies: &HashMap<i32, PdfObject>) -> Result<()> {
    for key in ["Popup", "Parent", "IRT"] {
        let Some(other) = annotation.get_dict(key)? else {
            continue;
        };
        if !other.is_indirect()? {
            continue;
        }
        if let Some(copy) = copies.get(&other.as_indirect()?) {
            annotation.dict_put(key, copy.try_clone()?)?;
        }
    }
    Ok(())
}
