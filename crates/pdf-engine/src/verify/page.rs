use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeSet;
use std::hash::{Hash, Hasher};

use mupdf::pdf::{PdfDocument, PdfObject, PdfPage};
use mupdf::text_page::TextPageFlags;
use mupdf::{Colorspace, Context, Matrix};

use super::pairs::{PagePair, Places};
use super::pixels::{blank, is_plain};
use super::{Check, Difference, VerifyOptions};
use crate::edit::{Area, EditedPage};
use crate::object::{get, items};
use crate::Result;

/// PDF points to pixels: 100 dpi.
const SCALE: f32 = 100.0 / 72.0;
/// Rounding adds up where a page blends in layers. It only counts as rounding when the page
/// is exactly the same without the marks.
const LAYERED_ROUNDING: u8 = 8;
const BOXES: [&str; 2] = ["MediaBox", "CropBox"];
const FONT_FILES: [&str; 3] = ["FontFile", "FontFile2", "FontFile3"];

pub struct Outcome {
    pub failed: Vec<Check>,
    pub difference: Difference,
    /// Added text is on top of something.
    pub covers: bool,
}

pub struct Checker<'a> {
    merged: &'a PdfDocument,
    places: &'a Places,
    options: &'a VerifyOptions,
}

impl<'a> Checker<'a> {
    pub fn new(merged: &'a PdfDocument, places: &'a Places, options: &'a VerifyOptions) -> Self {
        // Both sides are drawn without colour management so that a document-wide output
        // profile, which a merged file cannot keep per source, does not hide real changes.
        Context::get().disable_icc();
        Self { merged, places, options }
    }

    pub fn compare(&self, source: &PdfDocument, pair: PagePair) -> Result<Outcome> {
        if pair.edit.is_none() {
            return self.compare_shown(source, pair);
        }
        let mut page = source.find_page(pair.page as i32)?;
        let unedited = page.copy_dict()?;
        pair.edit.apply(&mut page)?;
        let outcome = self.compare_shown(source, pair);
        page.write_object(&unedited)?;
        outcome
    }

    fn compare_shown(&self, source: &PdfDocument, pair: PagePair) -> Result<Outcome> {
        match self.options.edited.get(&pair.result) {
            Some(edited) if edited.overlay.is_some() => self.compare_overlaid(source, pair, edited),
            edited => self.compare_parts(source, pair, edited),
        }
    }

    /// Without the added content the page must be as before, also where that can be seen.
    fn compare_overlaid(
        &self,
        source: &PdfDocument,
        pair: PagePair,
        edited: &EditedPage,
    ) -> Result<Outcome> {
        let mut object = self.merged.find_page(pair.result as i32)?;
        let marked = object.copy_dict()?;
        let mut contents = self.merged.new_array()?;
        if let Some(list) = get(&object, "Contents")? {
            let mut parts = items(&list)?;
            parts.pop();
            for part in parts {
                contents.array_push(part)?;
            }
        }
        object.dict_put("Contents", contents)?;
        let bare = EditedPage { overlay: None, ..edited.clone() };
        let outcome = self.compare_parts(source, pair, Some(&bare));
        object.write_object(&marked)?;
        let mut outcome = outcome?;
        let before = render(&source.load_pdf_page(pair.page as i32)?, Some(edited))?;
        let after = render(&self.merged.load_pdf_page(pair.result as i32)?, Some(edited))?;
        let around = if edited.areas().next().is_none() {
            Difference::between(&before, &after)
        } else {
            Difference::outside_edits(&before, &after, LAYERED_ROUNDING)
        };
        outcome.difference = outcome.difference.max(around);
        Ok(outcome)
    }

    fn compare_parts(
        &self,
        source: &PdfDocument,
        pair: PagePair,
        edited: Option<&EditedPage>,
    ) -> Result<Outcome> {
        let before = source.load_pdf_page(pair.page as i32)?;
        let after = self.merged.load_pdf_page(pair.result as i32)?;
        let mut failed = Vec::new();
        let mut expect = |check, same: bool| {
            if !same {
                failed.push(check);
            }
        };
        expect(Check::PageSize, geometry(&before)? == geometry(&after)?);
        let same_text = match edited {
            Some(edited) => {
                text_outside(&before, &edited.text)? == text_outside(&after, &edited.text)?
            }
            None => text(&before)? == text(&after)?,
        };
        expect(Check::Text, same_text);
        expect(
            Check::Links,
            self.links(&before, |page| self.places.of(pair.file, page))?
                == self.links(&after, Some)?,
        );
        let (old_fonts, new_fonts) = (self.fonts(&before)?, self.fonts(&after)?);
        let added_font = edited.is_some() && old_fonts.is_subset(&new_fonts);
        expect(Check::Fonts, added_font || old_fonts == new_fonts);
        let (old, mut new) = (annotations(&before)?, annotations(&after)?);
        if edited.is_some() {
            new.truncate(old.len());
        }
        expect(Check::Annotations, old == new);
        let mut old_image = Drawn::new(&before)?;
        let covers = edited.is_some_and(|e| e.text.iter().any(|area| !old_image.is_plain(area)));
        old_image.blank(edited);
        let old_image = old_image.pixels;
        let new_image = render(&after, edited)?;
        let mut difference = Difference::between(&old_image, &new_image);
        if edited.is_some() && !difference.is_identical() {
            difference = Difference::outside_edits(&old_image, &new_image, LAYERED_ROUNDING);
            drop(after);
            let bare = self.render_without_marks(pair.result, old.len(), edited)?;
            difference = difference.max(Difference::between(&old_image, &bare));
        }
        Ok(Outcome { failed, difference, covers })
    }

    /// Draws a page of the result with only its first `kept` annotations.
    fn render_without_marks(
        &self,
        page: usize,
        kept: usize,
        edited: Option<&EditedPage>,
    ) -> Result<Vec<u8>> {
        let mut object = self.merged.find_page(page as i32)?;
        let marked = object.copy_dict()?;
        if let Some(list) = get(&object, "Annots")? {
            let mut remaining = self.merged.new_array()?;
            for annotation in items(&list)?.into_iter().take(kept) {
                remaining.array_push(annotation)?;
            }
            object.dict_put("Annots", remaining)?;
        }
        let pixels = render(&self.merged.load_pdf_page(page as i32)?, edited);
        object.write_object(&marked)?;
        pixels
    }
}

struct Drawn {
    pixels: Vec<u8>,
    size: (usize, usize),
}

impl Drawn {
    fn new(page: &PdfPage) -> Result<Self> {
        let matrix = Matrix::new_scale(SCALE, SCALE);
        let pixmap = page.to_pixmap(&matrix, &Colorspace::device_rgb(), false, true)?;
        let size = (pixmap.width() as usize, pixmap.height() as usize);
        Ok(Self { pixels: pixmap.samples().to_vec(), size })
    }

    fn is_plain(&self, area: &Area) -> bool {
        is_plain(&self.pixels, self.size, area, SCALE)
    }

    fn blank(&mut self, edited: Option<&EditedPage>) {
        if let Some(edited) = edited {
            blank(&mut self.pixels, self.size.0, self.size.1, edited, SCALE);
        }
    }
}

/// Whether a page has the same pixels in two versions of a file.
pub fn draws_alike(before: &PdfDocument, after: &PdfDocument, page: i32) -> Result<bool> {
    Context::get().disable_icc();
    let draw = |doc: &PdfDocument| render(&doc.load_pdf_page(page)?, None);
    Ok(draw(before)? == draw(after)?)
}

fn render(page: &PdfPage, edited: Option<&EditedPage>) -> Result<Vec<u8>> {
    let mut drawn = Drawn::new(page)?;
    drawn.blank(edited);
    Ok(drawn.pixels)
}

/// The letters outside the edited areas, in an order that does not depend on the edits.
fn text_outside(page: &PdfPage, areas: &[Area]) -> Result<Vec<PlacedLetter>> {
    let hundredths = |v: f32| (v * 100.0) as i32;
    let is_inside = |x: i32, y: i32| {
        areas.iter().any(|a| {
            (hundredths(a.left)..=hundredths(a.right)).contains(&x)
                && (hundredths(a.top)..=hundredths(a.bottom)).contains(&y)
        })
    };
    let mut letters = text(page)?;
    letters.retain(|(letter, x, y)| !letter.is_some_and(char::is_whitespace) && !is_inside(*x, *y));
    letters.sort_unstable();
    Ok(letters)
}

/// A character with its place in hundredths of a point.
type PlacedLetter = (Option<char>, i32, i32);

fn text(page: &PdfPage) -> Result<Vec<PlacedLetter>> {
    let text = page.to_text_page(TextPageFlags::empty())?;
    let hundredths = |v: f32| (v * 100.0).round() as i32;
    let mut characters = Vec::new();
    for block in text.blocks() {
        for line in block.lines() {
            characters.extend(
                line.chars()
                    .map(|c| (c.char(), hundredths(c.origin().x), hundredths(c.origin().y))),
            );
        }
    }
    Ok(characters)
}

fn geometry(page: &PdfPage) -> Result<(Vec<Vec<u32>>, i32)> {
    let mut boxes = Vec::new();
    for key in BOXES {
        let corners = match page.object().get_dict_inheritable(key)? {
            Some(value) => {
                items(&value)?.iter().map(|v| Ok(v.as_float()?.to_bits())).collect::<Result<_>>()?
            }
            None => Vec::new(),
        };
        boxes.push(corners);
    }
    let rotation = match page.object().get_dict_inheritable("Rotate")? {
        Some(value) if value.is_number()? => value.as_int()?,
        _ => 0,
    };
    Ok((boxes, rotation))
}

fn annotations(page: &PdfPage) -> Result<Vec<Vec<u8>>> {
    let Some(list) = get(&page.object(), "Annots")? else {
        return Ok(Vec::new());
    };
    items(&list)?
        .iter()
        .filter_map(|a| get(a, "Subtype").transpose())
        .map(|subtype| Ok(subtype?.as_name()?))
        .collect()
}

impl Checker<'_> {
    /// Links to pages that are not in the result are left out. Positions on edited pages
    /// move with the edit, so then only the page counts.
    fn links(&self, page: &PdfPage, place: impl Fn(usize) -> Option<usize>) -> Result<Vec<String>> {
        let describe = |link: mupdf::Link| match link.dest {
            Some(dest) => {
                let target = place(dest.loc.page_number as usize)?;
                let position = (!self.places.any_edit).then_some(dest.kind);
                Some(format!("{:?} {target} {position:?}", link.bounds))
            }
            None => Some(format!("{:?} {}", link.bounds, link.uri)),
        };
        let mut links: Vec<String> = page.links()?.filter_map(describe).collect();
        links.sort();
        Ok(links)
    }

    /// Font names plus a fingerprint of the embedded font program.
    fn fonts(&self, page: &PdfPage) -> Result<BTreeSet<(Vec<u8>, u64)>> {
        let mut found = BTreeSet::new();
        let resources = page.object().get_dict_inheritable("Resources")?;
        let Some(fonts) = resources.map(|r| get(&r, "Font")).transpose()?.flatten() else {
            return Ok(found);
        };
        for index in 0..i32::try_from(fonts.dict_len()?).unwrap_or(0) {
            let Some(font) = fonts.get_dict_val(index)? else {
                continue;
            };
            let name = match get(&font, "BaseFont")? {
                Some(name) if name.is_name()? => name.as_name()?,
                _ => Vec::new(),
            };
            found.insert(if self.options.fonts_repacked {
                (without_subset_tag(&name).to_vec(), 0)
            } else {
                (name, font_program(&font)?)
            });
        }
        Ok(found)
    }
}

/// `ABCDEF+Arial` is a subset of `Arial`.
fn without_subset_tag(name: &[u8]) -> &[u8] {
    match name.iter().position(|b| *b == b'+') {
        Some(6) => without_subset_tag(&name[7..]),
        _ => name,
    }
}

fn font_program(font: &PdfObject) -> Result<u64> {
    let descendant = match get(font, "DescendantFonts")? {
        Some(list) => list.get_array(0)?,
        None => None,
    };
    let owner = match descendant {
        Some(inner) => inner,
        None => font.try_clone()?,
    };
    let Some(descriptor) = get(&owner, "FontDescriptor")? else {
        return Ok(0);
    };
    let mut hasher = DefaultHasher::new();
    for key in FONT_FILES {
        if let Some(program) = get(&descriptor, key)? {
            program.read_stream()?.hash(&mut hasher);
        }
    }
    Ok(hasher.finish())
}
