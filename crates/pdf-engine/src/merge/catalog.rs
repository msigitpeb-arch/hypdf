use std::collections::HashSet;

use mupdf::pdf::{PdfDocument, PdfObject};

use super::{Part, Warning};
use crate::object::{flatten_name_tree, get, get_path, items};
use crate::Result;

const LAYER_LISTS: [&str; 6] = ["ON", "OFF", "Order", "AS", "Locked", "RBGroups"];

/// Document-level structures that pages depend on: form fields, layers, attachments.
#[derive(Default)]
pub struct CatalogParts {
    forms: Vec<PdfObject>,
    layers: Vec<PdfObject>,
    attachments: Vec<(PdfObject, PdfObject)>,
}

impl CatalogParts {
    pub fn add(
        &mut self,
        target: &mut PdfDocument,
        part: &mut Part<'_>,
        warnings: &mut Vec<Warning>,
    ) -> Result<()> {
        let catalog = part.source.catalog()?;
        warn_about_losses(&catalog, part, warnings)?;
        if let Some(form) = get(&catalog, "AcroForm")? {
            let mut form = part.copier.copy(target, &form)?;
            form.dict_delete("XFA")?;
            self.forms.push(form);
        }
        if let Some(layers) = get(&catalog, "OCProperties")? {
            self.layers.push(part.copier.copy(target, &layers)?);
        }
        if let Some(tree) = get_path(&catalog, &["Names", "EmbeddedFiles"])? {
            for (key, value) in flatten_name_tree(&tree)? {
                let entry = (key.try_clone()?, part.copier.copy(target, &value)?);
                self.attachments.push(entry);
            }
        }
        Ok(())
    }

    pub fn write(self, target: &mut PdfDocument, catalog: &mut PdfObject) -> Result<()> {
        if let Some(form) = combine_forms(target, self.forms)? {
            catalog.dict_put("AcroForm", form)?;
        }
        if let Some(layers) = combine_layers(target, self.layers)? {
            catalog.dict_put("OCProperties", layers)?;
        }
        if !self.attachments.is_empty() {
            let mut names = target.new_dict()?;
            names.dict_put("EmbeddedFiles", attachment_tree(target, self.attachments)?)?;
            catalog.dict_put("Names", names)?;
        }
        Ok(())
    }
}

pub fn is_signed(catalog: &PdfObject) -> Result<bool> {
    let flags = get_path(catalog, &["AcroForm", "SigFlags"])?;
    Ok(match flags {
        Some(flags) if flags.is_number()? => flags.as_int()? & 1 != 0,
        _ => false,
    })
}

fn warn_about_losses(
    catalog: &PdfObject,
    part: &Part<'_>,
    warnings: &mut Vec<Warning>,
) -> Result<()> {
    let path = || part.path.to_path_buf();
    if let Some(form) = get(catalog, "AcroForm")? {
        if is_signed(catalog)? {
            warnings.push(Warning::SignatureInvalidated(path()));
        }
        if get(&form, "XFA")?.is_some() {
            warnings.push(Warning::XfaFormDropped(path()));
        }
    }
    if get(catalog, "PageLabels")?.is_some() {
        warnings.push(Warning::PageLabelsDropped(path()));
    }
    if get(catalog, "StructTreeRoot")?.is_some() {
        warnings.push(Warning::AccessibilityTagsDropped(path()));
    }
    if get_path(catalog, &["Names", "JavaScript"])?.is_some() {
        warnings.push(Warning::ScriptsDropped(path()));
    }
    Ok(())
}

/// With several forms, each file's fields go below their own parent field. Otherwise two
/// fields called "Name" would become one field and show the same value.
fn combine_forms(target: &mut PdfDocument, mut forms: Vec<PdfObject>) -> Result<Option<PdfObject>> {
    if forms.len() < 2 {
        return Ok(forms.pop());
    }
    let mut combined = target.new_dict()?;
    let mut fields = target.new_array()?;
    let mut fonts = target.new_dict()?;
    for (index, form) in forms.iter().enumerate() {
        let dict = target.new_dict()?;
        let mut parent = target.add_object(&dict)?;
        parent.dict_put("T", PdfObject::new_string(&format!("file{}", index + 1))?)?;
        for key in ["DA", "Q"] {
            if let Some(value) = get(form, key)? {
                parent.dict_put(key, value)?;
            }
        }
        if let Some(kids) = get(form, "Fields")? {
            for mut field in items(&kids)? {
                field.dict_put("Parent", parent.try_clone()?)?;
            }
            parent.dict_put("Kids", kids)?;
        }
        fields.array_push(parent)?;
        merge_missing(&mut fonts, get_path(form, &["DR", "Font"])?)?;
        if let Some(flag) = get(form, "NeedAppearances")? {
            if flag.as_bool()? {
                combined.dict_put("NeedAppearances", PdfObject::new_bool(true))?;
            }
        }
    }
    let mut resources = target.new_dict()?;
    resources.dict_put("Font", fonts)?;
    combined.dict_put("DR", resources)?;
    combined.dict_put("Fields", fields)?;
    Ok(Some(combined))
}

fn merge_missing(into: &mut PdfObject, from: Option<PdfObject>) -> Result<()> {
    let Some(from) = from else { return Ok(()) };
    for index in 0..i32::try_from(from.dict_len()?).unwrap_or(0) {
        if let (Some(key), Some(value)) = (from.get_dict_key(index)?, from.get_dict_val(index)?) {
            if into.get_dict(key.try_clone()?)?.is_none() {
                into.dict_put(key, value)?;
            }
        }
    }
    Ok(())
}

fn combine_layers(
    target: &mut PdfDocument,
    mut sources: Vec<PdfObject>,
) -> Result<Option<PdfObject>> {
    if sources.len() < 2 {
        return Ok(sources.pop());
    }
    let mut groups = target.new_array()?;
    let mut config = target.new_dict()?;
    for source in &sources {
        append_all(&mut groups, get(source, "OCGs")?)?;
    }
    for list in LAYER_LISTS {
        let mut combined = target.new_array()?;
        for source in &sources {
            append_all(&mut combined, get_path(source, &["D", list])?)?;
        }
        if combined.len()? > 0 {
            config.dict_put(list, combined)?;
        }
    }
    let mut result = target.new_dict()?;
    result.dict_put("OCGs", groups)?;
    result.dict_put("D", config)?;
    Ok(Some(result))
}

fn append_all(into: &mut PdfObject, from: Option<PdfObject>) -> Result<()> {
    if let Some(from) = from {
        for item in items(&from)? {
            into.array_push(item)?;
        }
    }
    Ok(())
}

/// Name trees must be sorted and unique, so repeated attachment names get a number.
fn attachment_tree(
    target: &PdfDocument,
    attachments: Vec<(PdfObject, PdfObject)>,
) -> Result<PdfObject> {
    let mut used = HashSet::new();
    let mut entries = Vec::with_capacity(attachments.len());
    for (key, value) in attachments {
        let base = key.as_string()?;
        let mut name = base.clone();
        let mut copy = 2;
        while !used.insert(name.clone()) {
            name = format!("{base} ({copy})");
            copy += 1;
        }
        entries.push((PdfObject::new_string(&name)?, value));
    }
    let mut keyed = Vec::with_capacity(entries.len());
    for (key, value) in entries {
        keyed.push((key.as_bytes()?, key, value));
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    let mut names = target.new_array()?;
    for (_, key, value) in keyed {
        names.array_push(key)?;
        names.array_push(value)?;
    }
    let mut tree = target.new_dict()?;
    tree.dict_put("Names", names)?;
    Ok(tree)
}
