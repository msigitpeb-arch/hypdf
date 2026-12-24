use mupdf::pdf::PdfObject;

use crate::Result;

/// Guards against cyclic trees in malformed files.
const MAX_TREE_DEPTH: usize = 64;

pub fn get(dict: &PdfObject, key: &str) -> Result<Option<PdfObject>> {
    if !dict.is_dict()? {
        return Ok(None);
    }
    Ok(match dict.get_dict(key)? {
        Some(value) if !value.is_null()? => Some(value),
        _ => None,
    })
}

pub fn get_path(dict: &PdfObject, path: &[&str]) -> Result<Option<PdfObject>> {
    let mut current = dict.try_clone()?;
    for key in path {
        match get(&current, key)? {
            Some(next) => current = next,
            None => return Ok(None),
        }
    }
    Ok(Some(current))
}

pub fn name_is(dict: &PdfObject, key: &str, expected: &str) -> Result<bool> {
    match get(dict, key)? {
        Some(value) if value.is_name()? => Ok(value.as_name()? == expected.as_bytes()),
        _ => Ok(false),
    }
}

pub fn int(dict: &PdfObject, key: &str) -> Result<Option<i32>> {
    match get(dict, key)? {
        Some(value) if value.is_number()? => Ok(Some(value.as_int()?)),
        _ => Ok(None),
    }
}

pub fn items(array: &PdfObject) -> Result<Vec<PdfObject>> {
    if !array.is_array()? {
        return Ok(Vec::new());
    }
    // The crate's iterator treats a PDF null, common in link targets, as an error.
    (0..i32::try_from(array.len()?).unwrap_or(0))
        .map(|index| Ok(array.get_array(index)?.unwrap_or_else(PdfObject::new_null)))
        .collect()
}

/// A destination name is either a string (name tree) or a name (PDF 1.1 `Dests` dictionary).
pub fn text_key(value: &PdfObject) -> Result<Option<Vec<u8>>> {
    if value.is_string()? {
        Ok(Some(value.as_bytes()?))
    } else if value.is_name()? {
        Ok(Some(value.as_name()?))
    } else {
        Ok(None)
    }
}

pub fn flatten_name_tree(root: &PdfObject) -> Result<Vec<(PdfObject, PdfObject)>> {
    let mut entries = Vec::new();
    collect_names(root, 0, &mut entries)?;
    Ok(entries)
}

fn collect_names(
    node: &PdfObject,
    depth: usize,
    entries: &mut Vec<(PdfObject, PdfObject)>,
) -> Result<()> {
    if depth > MAX_TREE_DEPTH {
        return Ok(());
    }
    if let Some(names) = get(node, "Names")? {
        let mut names = items(&names)?.into_iter();
        while let (Some(key), Some(value)) = (names.next(), names.next()) {
            entries.push((key, value));
        }
    }
    if let Some(kids) = get(node, "Kids")? {
        for kid in items(&kids)? {
            collect_names(&kid, depth + 1, entries)?;
        }
    }
    Ok(())
}
