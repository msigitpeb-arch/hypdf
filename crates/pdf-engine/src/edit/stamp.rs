use std::sync::Arc;

use mupdf::pdf::annotation::AnnotationFlags;
use mupdf::pdf::{PdfAnnotationType, PdfDocument, PdfObject};
use mupdf::{Buffer, Image};

use super::marks::{get_rotation, Area};
use crate::{EngineError, Result};

const CONTENTS: &str = "Signature";

/// A picture on top of a page, such as a signature.
#[derive(Debug, Clone, PartialEq)]
pub struct Stamp {
    /// In points from the top left of the displayed page.
    pub area: Area,
    /// JPEG or PNG data.
    pub image: Arc<Vec<u8>>,
}

/// Places images on pages and stores an image that is used on many pages only once.
#[derive(Default)]
pub struct Stamps(Vec<(Arc<Vec<u8>>, PdfObject)>);

impl Stamps {
    /// Adds the image upright, as an annotation that readers print but do not let people move.
    pub fn add(&mut self, doc: &mut PdfDocument, page: usize, stamp: &Stamp) -> Result<()> {
        if !stamp.area.has_size() {
            return Err(EngineError::Invalid("the signature has no size".into()));
        }
        let image = self.stored(doc, &stamp.image)?;
        let mut page = doc.load_pdf_page(i32::try_from(page).unwrap_or(i32::MAX))?;
        let mut annotation = page.create_annotation(PdfAnnotationType::Stamp)?;
        annotation.set_rect(stamp.area.into())?;
        annotation.set_contents(CONTENTS)?;
        annotation.set_flags(
            AnnotationFlags::IS_PRINT | AnnotationFlags::IS_READ_ONLY | AnnotationFlags::IS_LOCKED,
        )?;
        let mut object = annotation.object();
        let area = object.get_dict("Rect")?;
        annotation.update()?;
        let mut appearance = doc.new_dict()?;
        appearance.dict_put("N", drawing(doc, &image, get_rotation(&page)?)?)?;
        object.dict_put("AP", appearance)?;
        object.dict_put("Name", PdfObject::new_name(CONTENTS)?)?;
        // Updating drew a standard rubber stamp and gave the area its proportions.
        if let Some(area) = area {
            object.dict_put("Rect", area)?;
        }
        Ok(())
    }

    fn stored(&mut self, doc: &mut PdfDocument, image: &Arc<Vec<u8>>) -> Result<PdfObject> {
        if let Some((_, object)) = self.0.iter().find(|(known, _)| Arc::ptr_eq(known, image)) {
            return Ok(object.clone());
        }
        let object = doc.add_image(&Image::from_bytes(image)?)?;
        self.0.push((Arc::clone(image), object.clone()));
        Ok(object)
    }
}

/// Readers stretch the drawing to the annotation's area, so it needs only the right turn.
fn drawing(doc: &mut PdfDocument, image: &PdfObject, rotation: i32) -> Result<PdfObject> {
    let matrix = match rotation {
        90 => "0 1 -1 0 0 0",
        180 => "-1 0 0 -1 0 0",
        270 => "0 -1 1 0 0 0",
        _ => "1 0 0 1 0 0",
    };
    let mut form = doc.new_object_from_str(&format!(
        "<</Type/XObject/Subtype/Form/BBox[0 0 1 1]/Matrix[{matrix}]>>"
    ))?;
    let mut images = doc.new_dict()?;
    images.dict_put("Im0", image.clone())?;
    let mut resources = doc.new_dict()?;
    resources.dict_put("XObject", images)?;
    form.dict_put("Resources", resources)?;
    Ok(doc.add_stream(&Buffer::from_bytes(b"/Im0 Do")?, Some(&form), false)?)
}
