use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use mupdf::pdf::PdfDocument;

use super::{bookmarks, Check, Issue, VerifyOptions, VerifyReport};
use crate::arrange::{PageEdit, PagePick};
use crate::document::{authenticate, open_with};
use crate::object::get;
use crate::Result;

#[derive(Debug, Clone, Copy)]
pub struct PagePair {
    pub file: usize,
    pub page: usize,
    pub result: usize,
    pub edit: PageEdit,
}

/// Where each source page is in the result; the first place if it was duplicated.
pub struct Places {
    found: HashMap<(usize, usize), usize>,
    pub any_edit: bool,
}

impl Places {
    pub fn new(pairs: &[PagePair]) -> Self {
        let mut found = HashMap::new();
        for pair in pairs {
            found.entry((pair.file, pair.page)).or_insert(pair.result);
        }
        Self { found, any_edit: pairs.iter().any(|p| !p.edit.is_none()) }
    }

    pub fn of(&self, file: usize, page: usize) -> Option<usize> {
        self.found.get(&(file, page)).copied()
    }
}

/// Without picks, the result holds all pages of all sources in order.
pub fn match_pages(
    sources: &[PathBuf],
    result: &[u8],
    options: &VerifyOptions,
    report: &mut VerifyReport,
) -> Result<Vec<PagePair>> {
    let password = options.password.as_deref();
    let mut merged = PdfDocument::from_bytes(result)?;
    authenticate(&mut merged, password)?;
    let mut starts = Vec::with_capacity(sources.len());
    let picks = options.picks.as_deref();
    let pairs = match picks {
        Some(picks) => from_picks(picks, &options.blanks),
        None => whole_files(sources, password, &mut starts)?,
    };
    if usize::try_from(merged.page_count()?).unwrap_or(0) != pairs.len() + options.blanks.len() {
        report.issues.push(Issue { page: None, check: Check::PageCount });
        return Ok(pairs);
    }
    for place in &options.blanks {
        if get(&merged.find_page(*place as i32)?, "Contents")?.is_some() {
            report.issues.push(Issue { page: Some(*place), check: Check::PageCount });
        }
    }
    let kept = match picks {
        Some(_) => bookmarks::follow_pages((sources, password), &Places::new(&pairs), &merged)?,
        None => bookmarks::preserved((sources, password), &starts, &merged)?,
    };
    if !kept {
        report.issues.push(Issue { page: None, check: Check::Bookmarks });
    }
    Ok(pairs)
}

fn from_picks(picks: &[PagePick], blanks: &BTreeSet<usize>) -> Vec<PagePair> {
    let places = (0..).filter(|place| !blanks.contains(place));
    let pair = |(result, pick): (usize, &PagePick)| PagePair {
        file: pick.file,
        page: pick.page,
        result,
        edit: pick.edit,
    };
    places.zip(picks).map(pair).collect()
}

fn whole_files(
    sources: &[PathBuf],
    password: Option<&str>,
    starts: &mut Vec<usize>,
) -> Result<Vec<PagePair>> {
    let mut pairs = Vec::new();
    for (file, path) in sources.iter().enumerate() {
        starts.push(pairs.len());
        for page in 0..usize::try_from(open_with(path, password)?.page_count()?).unwrap_or(0) {
            pairs.push(PagePair { file, page, result: pairs.len(), edit: PageEdit::default() });
        }
    }
    Ok(pairs)
}
