mod catalog;
mod copier;
mod destinations;
mod outline;

use std::path::{Path, PathBuf};

use mupdf::pdf::{PdfDocument, PdfObject};

use crate::document::{open, to_bytes_merging_duplicates, with_large_stack};
use crate::object::get;
use crate::{EngineError, Result};
pub(crate) use catalog::is_signed;
use catalog::CatalogParts;
use copier::Copier;

/// Things a merge cannot carry over. The page content itself is never affected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warning {
    SignatureInvalidated(PathBuf),
    AccessibilityTagsDropped(PathBuf),
    ScriptsDropped(PathBuf),
    XfaFormDropped(PathBuf),
    PageLabelsDropped(PathBuf),
}

#[derive(Debug)]
pub struct MergeReport {
    pub pages: usize,
    pub warnings: Vec<Warning>,
}

/// One source document being copied. One copier per source keeps links between
/// its pages pointing at the copied pages.
struct Part<'a> {
    path: &'a Path,
    source: PdfDocument,
    copier: Copier,
}

pub fn merge_to_bytes(sources: &[PathBuf]) -> Result<(Vec<u8>, MergeReport)> {
    if sources.is_empty() {
        return Err(EngineError::Invalid("no PDF selected".into()));
    }
    with_large_stack(|| {
        let docs = sources.iter().map(|path| open(path)).collect::<Result<_>>()?;
        let (target, warnings) = assemble_parts(sources, docs)?;
        let pages = usize::try_from(target.page_count()?).unwrap_or_default();
        Ok((to_bytes_merging_duplicates(&target)?, MergeReport { pages, warnings }))
    })
}

/// Joins documents opened from `paths` into a new one.
pub(crate) fn assemble_parts(
    paths: &[PathBuf],
    docs: Vec<PdfDocument>,
) -> Result<(PdfDocument, Vec<Warning>)> {
    let mut merger = Merger::new()?;
    for (path, doc) in paths.iter().zip(docs) {
        merger.append(path, doc)?;
    }
    merger.finish()
}

struct Merger {
    target: PdfDocument,
    page_root: PdfObject,
    kids: PdfObject,
    pages: i32,
    outline: outline::OutlineBuilder,
    parts: CatalogParts,
    warnings: Vec<Warning>,
}

impl Merger {
    fn new() -> Result<Self> {
        let target = PdfDocument::new();
        let page_root = get(&target.catalog()?, "Pages")?
            .ok_or_else(|| EngineError::Invalid("new document has no page tree".into()))?;
        Ok(Self {
            kids: target.new_array()?,
            outline: outline::OutlineBuilder::default(),
            parts: CatalogParts::default(),
            warnings: Vec::new(),
            pages: 0,
            page_root,
            target,
        })
    }

    fn append(&mut self, path: &Path, source: PdfDocument) -> Result<()> {
        let count = source.page_count()?;
        let first_object = self.target.xref_len()?;
        let mut part = Part { path, copier: Copier::default(), source };
        let source_pages = get(&part.source.catalog()?, "Pages")?
            .ok_or_else(|| EngineError::Invalid(format!("no pages in {}", path.display())))?;
        let mut pages = part.copier.copy(&mut self.target, &source_pages)?;
        pages.dict_put("Parent", self.page_root.try_clone()?)?;
        self.kids.array_push(pages)?;

        self.outline.add(&mut self.target, &mut part, self.pages)?;
        self.parts.add(&mut self.target, &mut part, &mut self.warnings)?;
        destinations::make_explicit(&mut self.target, &mut part, first_object)?;
        self.pages += count;
        Ok(())
    }

    fn finish(mut self) -> Result<(PdfDocument, Vec<Warning>)> {
        self.page_root.dict_put("Kids", self.kids)?;
        self.page_root.dict_put("Count", PdfObject::new_int(self.pages)?)?;
        let mut catalog = self.target.catalog()?;
        self.outline.write(&mut self.target, &mut catalog)?;
        self.parts.write(&mut self.target, &mut catalog)?;
        if self.target.page_count()? != self.pages {
            return Err(EngineError::Invalid("merged page count does not match".into()));
        }
        Ok((self.target, self.warnings))
    }
}
