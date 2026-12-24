use std::collections::HashMap;

use mupdf::pdf::{PdfDocument, PdfObject};
use mupdf::Buffer;

use crate::object::{get, items};
use crate::{EngineError, Result};

/// Direct (inline) values nest only a few levels in real files.
const MAX_DIRECT_DEPTH: usize = 128;
/// Bookmarks may point into the accessibility tags. Merged files have no tag tree, and this
/// link would carry a dead copy of the whole tree along.
const TAG_LINK: &[u8] = b"SE";

/// Copies objects between documents without touching stream bytes.
///
/// MuPDF's own graft map recurses along object chains and silently cuts them off when its
/// error stack is full: a list of 200 bookmarks lost 77 of them. This one uses a queue.
#[derive(Default)]
pub struct Copier {
    copied: HashMap<i32, PdfObject>,
    queue: Vec<(PdfObject, PdfObject)>,
}

impl Copier {
    /// Copies `object` with everything it refers to; repeated references stay shared.
    pub fn copy(&mut self, target: &mut PdfDocument, object: &PdfObject) -> Result<PdfObject> {
        let result = self.value(target, object, 0)?;
        while let Some((source, mut copy)) = self.queue.pop() {
            let Some(contents) = source.resolve()? else {
                continue;
            };
            copy.write_object(&self.value(target, &contents, 0)?)?;
            if source.is_stream()? {
                copy.write_raw_stream_buffer(&Buffer::from_bytes(&source.read_raw_stream()?)?)?;
            }
        }
        Ok(result)
    }

    fn value(
        &mut self,
        target: &mut PdfDocument,
        object: &PdfObject,
        depth: usize,
    ) -> Result<PdfObject> {
        if depth > MAX_DIRECT_DEPTH {
            return Err(EngineError::Invalid("objects are nested too deeply".into()));
        }
        if object.is_indirect()? {
            return self.reference(target, object);
        }
        if object.is_dict()? {
            let mut dict = target.new_dict()?;
            let is_bookmark = get(object, "Title")?.is_some();
            for index in 0..i32::try_from(object.dict_len()?).unwrap_or(0) {
                if let (Some(key), Some(value)) =
                    (object.get_dict_key(index)?, object.get_dict_val(index)?)
                {
                    if is_bookmark && key.as_name()? == TAG_LINK {
                        continue;
                    }
                    dict.dict_put(key, self.value(target, &value, depth + 1)?)?;
                }
            }
            return Ok(dict);
        }
        if object.is_array()? {
            let mut array = target.new_array()?;
            for item in items(object)? {
                array.array_push(self.value(target, &item, depth + 1)?)?;
            }
            return Ok(array);
        }
        Ok(object.try_clone()?)
    }

    fn reference(&mut self, target: &mut PdfDocument, object: &PdfObject) -> Result<PdfObject> {
        let number = object.as_indirect()?;
        if let Some(existing) = self.copied.get(&number) {
            return Ok(existing.try_clone()?);
        }
        let copy = target.create_object()?;
        self.copied.insert(number, copy.try_clone()?);
        self.queue.push((object.try_clone()?, copy.try_clone()?));
        Ok(copy)
    }
}
