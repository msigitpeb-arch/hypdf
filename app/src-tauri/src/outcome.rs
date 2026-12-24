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
    pub second_check: bool,
    pub changed_pages: usize,
    pub edited_pages: usize,
    pub limit_met: Option<bool>,
    /// Number for asking for images of the worst areas.
    pub result: Option<usize>,
    pub worst: Vec<usize>,
    pub losses: Vec<Loss>,
}

#[derive(Serialize)]
pub struct SavedFile {
    pub name: String,
    pub size: usize,
}

#[derive(Serialize, PartialEq)]
pub struct Loss {
    kind: &'static str,
    file: String,
}

impl Report {
    pub fn add_check(&mut self, check: &VerifyReport) {
        self.pages += check.pages;
        self.second_check = check.pdfium_checked;
        self.changed_pages += check.pages - check.identical_pages;
    }

    pub fn add_losses(&mut self, warnings: &[Warning]) {
        for loss in warnings.iter().map(Loss::from) {
            if !self.losses.contains(&loss) {
                self.losses.push(loss);
            }
        }
    }

    pub fn add_compression(&mut self, compressed: &Compressed) {
        self.limit_met = Some(!matches!(compressed.outcome, Outcome::TooLarge { .. }));
        for page in compressed.images.iter().filter_map(|image| image.pages.first()) {
            if self.worst.len() < SHOWN_AREAS && !self.worst.contains(page) {
                self.worst.push(*page);
            }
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
