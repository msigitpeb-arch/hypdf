use std::collections::{HashMap, HashSet};

use mupdf::pdf::{PdfDocument, PdfObject};

use super::Part;
use crate::object::{flatten_name_tree, get, get_path, items, name_is, text_key};
use crate::Result;

const MAX_DIRECT_DEPTH: usize = 32;

type Named = HashMap<Vec<u8>, PdfObject>;

struct Resolver {
    named: Named,
    pages: Vec<PdfObject>,
    page_numbers: HashSet<i32>,
}

/// Two files often use the same destination name ("chapter1"), so named links are resolved
/// to the page they point at instead of merging the name tables. Links by page number are
/// resolved too, because the numbers change in the merged file.
pub fn make_explicit(
    target: &mut PdfDocument,
    part: &mut Part<'_>,
    first_object: usize,
) -> Result<()> {
    let mut pages = Vec::new();
    for number in 0..part.source.page_count()? {
        pages.push(part.copier.copy(target, &part.source.find_page(number)?)?);
    }
    let named = named_destinations(target, part)?;
    let page_numbers = pages.iter().map(|p| Ok(p.as_indirect()?)).collect::<Result<_>>()?;
    let resolver = Resolver { named, pages, page_numbers };
    for number in first_object..target.xref_len()? {
        let reference = target.new_indirect(i32::try_from(number).unwrap_or(0), 0)?;
        if let Some(mut object) = reference.resolve()? {
            resolver.rewrite(&mut object, 0)?;
        }
    }
    Ok(())
}

fn named_destinations(target: &mut PdfDocument, part: &mut Part<'_>) -> Result<Named> {
    let catalog = part.source.catalog()?;
    let mut named = Named::new();
    if let Some(dict) = get(&catalog, "Dests")? {
        for index in 0..i32::try_from(dict.dict_len()?).unwrap_or(0) {
            if let (Some(key), Some(value)) = (dict.get_dict_key(index)?, dict.get_dict_val(index)?)
            {
                named.extend(entry(target, part, &key, &value)?);
            }
        }
    }
    if let Some(tree) = get_path(&catalog, &["Names", "Dests"])? {
        for (key, value) in flatten_name_tree(&tree)? {
            named.extend(entry(target, part, &key, &value)?);
        }
    }
    Ok(named)
}

fn entry(
    target: &mut PdfDocument,
    part: &mut Part<'_>,
    key: &PdfObject,
    value: &PdfObject,
) -> Result<Option<(Vec<u8>, PdfObject)>> {
    let explicit = match get(value, "D")? {
        Some(inner) => inner,
        None => value.try_clone()?,
    };
    if let (Some(key), true) = (text_key(key)?, explicit.is_array()?) {
        return Ok(Some((key, part.copier.copy(target, &explicit)?)));
    }
    Ok(None)
}

impl Resolver {
    fn rewrite(&self, object: &mut PdfObject, depth: usize) -> Result<()> {
        if depth > MAX_DIRECT_DEPTH {
            return Ok(());
        }
        if object.is_dict()? {
            self.replace(object, "Dest")?;
            if name_is(object, "S", "GoTo")? {
                self.replace(object, "D")?;
            }
            for index in 0..i32::try_from(object.dict_len()?).unwrap_or(0) {
                if let Some(child) = object.get_dict_val(index)? {
                    self.rewrite_direct(child, depth)?;
                }
            }
        } else {
            for child in items(object)? {
                self.rewrite_direct(child, depth)?;
            }
        }
        Ok(())
    }

    fn rewrite_direct(&self, mut child: PdfObject, depth: usize) -> Result<()> {
        if !child.is_indirect()? && (child.is_dict()? || child.is_array()?) {
            self.rewrite(&mut child, depth + 1)?;
        }
        Ok(())
    }

    fn replace(&self, dict: &mut PdfObject, key: &str) -> Result<()> {
        let Some(value) = get(dict, key)? else {
            return Ok(());
        };
        let name = text_key(&value)?;
        let mut explicit = match name.and_then(|n| self.named.get(&n)) {
            Some(found) => found.copy_array()?,
            None if value.is_array()? => value.copy_array()?,
            None => return Ok(()),
        };
        if let Some(page) = self.corrected_page(&explicit)? {
            explicit.array_put(0, page)?;
        }
        dict.dict_put(key, explicit)?;
        Ok(())
    }

    /// The page to use when the target is a page number or a page no longer in the file.
    /// Readers open the first page for the latter, so the link keeps doing that.
    fn corrected_page(&self, dest: &PdfObject) -> Result<Option<PdfObject>> {
        let Some(first) = dest.get_array(0)? else {
            return Ok(None);
        };
        let page = if first.is_indirect()? {
            let number = first.as_indirect()?;
            if self.page_numbers.contains(&number) {
                return Ok(None);
            }
            self.pages.first()
        } else if first.is_int()? {
            usize::try_from(first.as_int()?).ok().and_then(|n| self.pages.get(n))
        } else {
            None
        };
        Ok(page.map(PdfObject::try_clone).transpose()?)
    }
}
