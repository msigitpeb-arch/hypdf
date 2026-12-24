use mupdf::pdf::{PdfDocument, PdfObject};

use super::Part;
use crate::object::{get, int};
use crate::Result;

/// Builds one top-level bookmark per source file, with the file's own bookmarks below it.
#[derive(Default)]
pub struct OutlineBuilder {
    entries: Vec<Entry>,
}

struct Entry {
    item: PdfObject,
    first_page: i32,
}

impl OutlineBuilder {
    pub fn add(
        &mut self,
        target: &mut PdfDocument,
        part: &mut Part<'_>,
        first_page: i32,
    ) -> Result<()> {
        let existing = get(&part.source.catalog()?, "Outlines")?;
        let mut item = match existing {
            Some(root) if get(&root, "First")?.is_some() => {
                let mut item = part.copier.copy(target, &root)?;
                if !item.is_indirect()? {
                    item = target.add_object(&item)?;
                }
                collapse(&mut item)?;
                item
            }
            _ => {
                let empty = target.new_dict()?;
                target.add_object(&empty)?
            }
        };
        let title = part.path.file_stem().unwrap_or_default().to_string_lossy();
        item.dict_delete("Type")?;
        item.dict_put("Title", PdfObject::new_string(&title)?)?;
        self.entries.push(Entry { item, first_page });
        Ok(())
    }

    pub fn write(mut self, target: &mut PdfDocument, catalog: &mut PdfObject) -> Result<()> {
        if self.entries.len() == 1 {
            return write_single(self.entries.remove(0).item, catalog);
        }
        let dict = target.new_dict()?;
        let mut root = target.add_object(&dict)?;
        root.dict_put("Type", PdfObject::new_name("Outlines")?)?;
        let count = self.entries.len();
        for index in 0..count {
            let mut item = self.entries[index].item.try_clone()?;
            item.dict_put("Parent", root.try_clone()?)?;
            item.dict_put("Dest", page_top(target, self.entries[index].first_page)?)?;
            if index > 0 {
                item.dict_put("Prev", self.entries[index - 1].item.try_clone()?)?;
            }
            if index + 1 < count {
                item.dict_put("Next", self.entries[index + 1].item.try_clone()?)?;
            }
        }
        if let (Some(first), Some(last)) = (self.entries.first(), self.entries.last()) {
            root.dict_put("First", first.item.try_clone()?)?;
            root.dict_put("Last", last.item.try_clone()?)?;
        }
        root.dict_put("Count", PdfObject::new_int(i32::try_from(count).unwrap_or(0))?)?;
        catalog.dict_put("Outlines", root)?;
        Ok(())
    }
}

/// The bookmarks of a single file stay as they are, without a level for the file.
fn write_single(mut root: PdfObject, catalog: &mut PdfObject) -> Result<()> {
    if get(&root, "First")?.is_none() {
        return Ok(());
    }
    let count = int(&root, "Count")?.unwrap_or(1).abs();
    root.dict_put("Count", PdfObject::new_int(count)?)?;
    root.dict_put("Type", PdfObject::new_name("Outlines")?)?;
    root.dict_delete("Title")?;
    catalog.dict_put("Outlines", root)?;
    Ok(())
}

/// A negative count marks an outline item as closed.
fn collapse(item: &mut PdfObject) -> Result<()> {
    let count = int(item, "Count")?.unwrap_or(1).abs().max(1);
    item.dict_put("Count", PdfObject::new_int(-count)?)?;
    Ok(())
}

/// Null coordinates keep the reader's current zoom.
fn page_top(target: &PdfDocument, page: i32) -> Result<PdfObject> {
    let mut dest = target.new_array()?;
    dest.array_push(target.find_page(page)?)?;
    dest.array_push(PdfObject::new_name("XYZ")?)?;
    for _ in 0..3 {
        dest.array_push(PdfObject::new_null())?;
    }
    Ok(dest)
}
