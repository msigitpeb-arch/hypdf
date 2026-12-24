use std::collections::HashSet;

use mupdf::pdf::{PdfDocument, PdfObject};

use crate::object::{get, int, items, name_is};
use crate::Result;

const MAX_DEPTH: usize = 64;

/// Removes links, bookmarks and form fields that belong to dropped pages. Destinations must
/// already point at page objects.
pub fn references(
    doc: &PdfDocument,
    dropped: &HashSet<i32>,
    kept_pages: &[PdfObject],
) -> Result<()> {
    let mut kept_annotations = HashSet::new();
    for page in kept_pages {
        let Some(list) = get(page, "Annots")? else {
            continue;
        };
        for mut annotation in items(&list)? {
            if annotation.is_indirect()? {
                kept_annotations.insert(annotation.as_indirect()?);
            }
            if leads_to(&annotation, dropped)? {
                remove_target(&mut annotation)?;
            }
        }
    }
    let mut catalog = doc.catalog()?;
    if let Some(mut outlines) = get(&catalog, "Outlines")? {
        if prune_bookmarks(&mut outlines, dropped, 0)? == 0 {
            catalog.dict_delete("Outlines")?;
        }
    }
    if let Some(mut form) = get(&catalog, "AcroForm")? {
        // The calculation order refers to fields directly; its scripts are gone anyway.
        form.dict_delete("CO")?;
        if !prune_fields(doc, &mut form, "Fields", &kept_annotations, 0)? {
            catalog.dict_delete("AcroForm")?;
        }
    }
    Ok(())
}

fn leads_to(item: &PdfObject, pages: &HashSet<i32>) -> Result<bool> {
    if !item.is_dict()? {
        return Ok(false);
    }
    let target = match (get(item, "Dest")?, get(item, "A")?) {
        (Some(dest), _) => Some(dest),
        (None, Some(action)) if name_is(&action, "S", "GoTo")? => get(&action, "D")?,
        _ => None,
    };
    let page = match target {
        Some(dest) if dest.is_array()? => dest.get_array(0)?,
        _ => None,
    };
    Ok(match page {
        Some(page) => page.is_indirect()? && pages.contains(&page.as_indirect()?),
        None => false,
    })
}

fn remove_target(item: &mut PdfObject) -> Result<()> {
    item.dict_delete("Dest")?;
    item.dict_delete("A")?;
    Ok(())
}

/// A bookmark to a dropped page stays, without a target, only if one below it is kept.
/// Returns how many entries show when `parent` is open.
fn prune_bookmarks(parent: &mut PdfObject, dropped: &HashSet<i32>, depth: usize) -> Result<usize> {
    let mut kept: Vec<PdfObject> = Vec::new();
    let mut visible = 0;
    let mut seen = HashSet::new();
    let mut next = if depth < MAX_DEPTH { get(parent, "First")? } else { None };
    while let Some(mut item) = next {
        if item.is_indirect()? && !seen.insert(item.as_indirect()?) {
            break;
        }
        next = get(&item, "Next")?;
        let is_open = int(&item, "Count")?.unwrap_or(0) > 0;
        let below = prune_bookmarks(&mut item, dropped, depth + 1)?;
        if leads_to(&item, dropped)? {
            if below == 0 {
                continue;
            }
            remove_target(&mut item)?;
        }
        if below > 0 {
            let count = i32::try_from(below).unwrap_or(1);
            item.dict_put("Count", PdfObject::new_int(if is_open { count } else { -count })?)?;
        }
        visible += 1 + if is_open { below } else { 0 };
        kept.push(item);
    }
    relink(parent, &mut kept)?;
    if depth == 0 {
        parent.dict_put("Count", PdfObject::new_int(i32::try_from(visible).unwrap_or(0))?)?;
    }
    Ok(visible)
}

fn relink(parent: &mut PdfObject, items: &mut [PdfObject]) -> Result<()> {
    for key in ["First", "Last", "Count"] {
        parent.dict_delete(key)?;
    }
    for index in 0..items.len() {
        let previous = index.checked_sub(1).map(|i| items[i].try_clone()).transpose()?;
        let next = items.get(index + 1).map(PdfObject::try_clone).transpose()?;
        for (key, neighbour) in [("Prev", previous), ("Next", next)] {
            match neighbour {
                Some(neighbour) => items[index].dict_put(key, neighbour)?,
                None => items[index].dict_delete(key)?,
            }
        }
    }
    if let (Some(first), Some(last)) = (items.first(), items.last()) {
        parent.dict_put("First", first.try_clone()?)?;
        parent.dict_put("Last", last.try_clone()?)?;
    }
    Ok(())
}

/// Returns whether any field below `node` is still on a page.
fn prune_fields(
    doc: &PdfDocument,
    node: &mut PdfObject,
    key: &str,
    kept: &HashSet<i32>,
    depth: usize,
) -> Result<bool> {
    let Some(children) = get(node, key)?.filter(|_| depth < MAX_DEPTH) else {
        return Ok(node.is_indirect()? && kept.contains(&node.as_indirect()?));
    };
    let mut remaining = doc.new_array()?;
    for mut child in items(&children)? {
        if prune_fields(doc, &mut child, "Kids", kept, depth + 1)? {
            remaining.array_push(child)?;
        }
    }
    let any = remaining.len()? > 0;
    node.dict_put(key, remaining)?;
    Ok(any)
}
