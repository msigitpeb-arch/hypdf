use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::hash::{Hash, Hasher};

use mupdf::pdf::{PdfDocument, PdfObject};

use crate::document::{parse, to_bytes};
use crate::object::{get, int, name_is};
use crate::Result;

/// An image leads to its mask, a colour space and a colour profile, never deeper.
const MAX_DEPTH: usize = 8;
/// Guards against damaged files.
const MAX_NESTING: usize = 64;

/// Some programs store the same picture again on every page. Equal pictures and colour
/// profiles are stored once.
pub fn merge(doc: PdfDocument) -> Result<PdfDocument> {
    let count = i32::try_from(doc.xref_len()?).unwrap_or(0);
    let twins = find(&doc, count)?;
    if twins.is_empty() {
        return Ok(doc);
    }
    for number in 1..count {
        redirect(&doc, &mut doc.new_indirect(number, 0)?, &twins, 0)?;
    }
    parse(&to_bytes(&doc, false)?)
}

/// Maps the number of every copy to the first equal object.
fn find(doc: &PdfDocument, count: i32) -> Result<BTreeMap<i32, i32>> {
    let (mut candidates, mut masks) = (Vec::new(), BTreeSet::new());
    for number in 1..count {
        let object = doc.new_indirect(number, 0)?;
        if !object.is_stream()? {
            continue;
        }
        if name_is(&object, "Subtype", "Image")? {
            candidates.push(number);
            for key in ["SMask", "Mask"] {
                if let Some(mask) = get(&object, key)?.filter(|m| m.is_indirect().unwrap_or(false))
                {
                    masks.insert(mask.as_indirect()?);
                }
            }
        } else if get(&object, "Type")?.is_none() && int(&object, "N")?.is_some() {
            candidates.push(number);
        }
    }
    // A mask is reduced to suit its picture, so different pictures must not share one.
    candidates.retain(|number| !masks.contains(number));
    let mut first = HashMap::new();
    let mut twins = BTreeMap::new();
    for number in candidates {
        let kept = *first.entry(fingerprint(&doc.new_indirect(number, 0)?)?).or_insert(number);
        if kept != number {
            twins.insert(number, kept);
        }
    }
    Ok(twins)
}

fn fingerprint(object: &PdfObject) -> Result<String> {
    let mut text = String::new();
    describe(object, &mut text, 0)?;
    Ok(text)
}

/// Writes out what an object holds, with the streams it refers to replaced by their content.
fn describe(object: &PdfObject, text: &mut String, depth: usize) -> Result<()> {
    let is_opaque = object.is_indirect()? && object.is_dict()? && !object.is_stream()?;
    if is_opaque || depth > MAX_DEPTH {
        text.push_str(&object.to_string());
    } else if object.is_dict()? {
        text.push_str("<<");
        for index in 0..i32::try_from(object.dict_len()?).unwrap_or(0) {
            let (Some(key), Some(value)) =
                (object.get_dict_key(index)?, object.get_dict_val(index)?)
            else {
                continue;
            };
            if key.as_name()? != b"Length" {
                let _ = write!(text, "{key} ");
                describe(&value, text, depth + 1)?;
            }
        }
        text.push_str(">>");
        if object.is_stream()? {
            let data = object.read_raw_stream()?;
            let mut hasher = DefaultHasher::new();
            data.hash(&mut hasher);
            let _ = write!(text, "{} {:x} ", data.len(), hasher.finish());
        }
    } else if object.is_array()? {
        text.push('[');
        for index in 0..i32::try_from(object.len()?).unwrap_or(0) {
            if let Some(value) = object.get_array(index)? {
                describe(&value, text, depth + 1)?;
            }
        }
        text.push(']');
    } else if let Some(value) = object.resolve()? {
        let _ = write!(text, "{value} ");
    }
    Ok(())
}

/// Points every reference to a copy at the object that is kept.
fn redirect(
    doc: &PdfDocument,
    object: &mut PdfObject,
    twins: &BTreeMap<i32, i32>,
    depth: usize,
) -> Result<()> {
    let is_array = object.is_array()?;
    if depth > MAX_NESTING || !(is_array || object.is_dict()?) {
        return Ok(());
    }
    let length = if is_array { object.len()? } else { object.dict_len()? };
    for index in 0..i32::try_from(length).unwrap_or(0) {
        let value = if is_array { object.get_array(index)? } else { object.get_dict_val(index)? };
        let Some(mut value) = value else {
            continue;
        };
        if !value.is_indirect()? {
            redirect(doc, &mut value, twins, depth + 1)?;
            continue;
        }
        let Some(kept) = twins.get(&value.as_indirect()?) else {
            continue;
        };
        let kept = doc.new_indirect(*kept, 0)?;
        if is_array {
            object.array_put(index, kept)?;
        } else if let Some(key) = object.get_dict_key(index)? {
            object.dict_put(key, kept)?;
        }
    }
    Ok(())
}
