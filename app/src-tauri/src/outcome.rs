use std::path::PathBuf;

use pdf_engine::compress::{Compressed, Outcome};
use pdf_engine::merge::Warning;
use pdf_engine::verify::{Check, VerifyReport};
use serde::Serialize;

const SHOWN_AREAS: usize = 6;
const NAMED_PAGES: usize = 5;

/// What the window shows after a job.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub files: Vec<SavedFile>,
    pub pages: usize,
    /// Pages saved as images.
    pub images: usize,
    pub second_check: bool,
    pub changed_pages: usize,
    pub edited_pages: usize,
    /// Pages where a header, footer or number is on top of something.
    pub covered: Vec<usize>,
    /// Scans whose text can now be found.
    pub read_pages: usize,
    /// Pages left out because they had text already.
    pub had_text: usize,
    /// Pages that could not be read well.
    pub unclear: Vec<usize>,
    pub limit_met: Option<bool>,
    /// Bytes no compression may touch, in the largest file that misses the limit.
    pub kept: usize,
    /// Whether small text in scans may be hard to read.
    pub blurry: bool,
    /// How many PDFs the saved zip holds, if it was made from parts.
    pub packed: usize,
    pub worst: Vec<Worst>,
    pub losses: Vec<Loss>,
}

#[derive(Serialize)]
pub struct SavedFile {
    pub name: String,
    pub size: usize,
}

/// A place to look at after compressing.
#[derive(Serialize)]
pub struct Worst {
    /// Number for asking for its images.
    pub result: usize,
    pub page: usize,
    /// Named when there are several files.
    pub file: Option<String>,
}

#[derive(Serialize, PartialEq)]
pub struct Loss {
    kind: &'static str,
    file: String,
}

impl Report {
    pub fn add_check(&mut self, check: &VerifyReport) {
        self.second_check = check.pdfium_checked && (self.pages == 0 || self.second_check);
        self.pages += check.pages;
        self.changed_pages += check.pages - check.identical_pages;
    }

    pub fn add_losses(&mut self, warnings: &[Warning]) {
        for loss in warnings.iter().map(Loss::from) {
            if !self.losses.contains(&loss) {
                self.losses.push(loss);
            }
        }
    }

    pub fn add_limit(&mut self, compressed: &Compressed) {
        let met = !matches!(compressed.outcome, Outcome::TooLarge { .. });
        self.limit_met = Some(met && self.limit_met != Some(false));
        if !met {
            self.kept = self.kept.max(compressed.kept_bytes());
        }
    }

    /// Returns the pages to show, lowest quality first.
    pub fn add_compression(&mut self, compressed: &Compressed) -> Vec<usize> {
        self.blurry |= compressed.is_blurry();
        let mut pages = Vec::new();
        for page in compressed.images.iter().filter_map(|image| image.pages.first()) {
            if pages.len() < SHOWN_AREAS && !pages.contains(page) {
                pages.push(*page);
            }
        }
        pages
    }

    /// Names the file that the areas added last belong to.
    pub fn name_file(&mut self, name: &str) {
        for area in self.worst.iter_mut().filter(|area| area.file.is_none()) {
            area.file = Some(name.to_string());
        }
    }
}

impl From<&Warning> for Loss {
    fn from(warning: &Warning) -> Self {
        let (kind, path): (_, &PathBuf) = match warning {
            Warning::SignatureInvalidated(path) => ("signature", path),
            Warning::AccessibilityTagsDropped(path) => ("tags", path),
            Warning::ScriptsDropped(path) => ("scripts", path),
            Warning::XfaFormDropped(path) => ("xfa", path),
            Warning::PageLabelsDropped(path) => ("labels", path),
        };
        Self { kind, file: path.file_name().unwrap_or_default().to_string_lossy().into_owned() }
    }
}

/// Explains why a result was thrown away.
pub fn refusal(check: &VerifyReport) -> String {
    let mut found: Vec<String> = Vec::new();
    for issue in &check.issues {
        let what = match issue.check {
            Check::PageCount => "page count",
            Check::Bookmarks => "bookmarks",
            Check::PageSize => "page size",
            Check::Text => "text",
            Check::Links => "links",
            Check::Fonts => "fonts",
            Check::Annotations => "annotations",
            Check::Appearance(_) => "appearance",
        };
        let text = match issue.page {
            Some(page) => format!("{what} on page {}", page + 1),
            None => what.to_string(),
        };
        if !found.contains(&text) {
            found.push(text);
        }
    }
    let more = found.len().saturating_sub(NAMED_PAGES);
    found.truncate(NAMED_PAGES);
    let rest = if more > 0 { format!(" and {more} more") } else { String::new() };
    format!(
        "The result did not match the original, so nothing was saved. Different: {}{rest}.",
        found.join(", ")
    )
}
