use std::collections::BTreeSet;
use std::path::PathBuf;

use pdf_engine::arrange::{Blank, Margins, PageEdit, PagePick};
use serde::Deserialize;

use crate::jobs::Job;

/// One page of a result, as the window describes it.
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Pick {
    Page { file: usize, page: usize, rotate: i32, crop: Option<CropMargins> },
    Blank { blank: (f32, f32) },
}

#[derive(Deserialize)]
pub struct CropMargins {
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
}

/// The same pages as the engine wants them.
#[derive(Default)]
pub struct Resolved {
    /// Each file once, in the order the pages first use it.
    pub sources: Vec<PathBuf>,
    pub picks: Vec<PagePick>,
    pub blanks: Vec<Blank>,
}

impl Resolved {
    pub fn new(job: &Job, picks: &[Pick]) -> Result<Self, String> {
        let mut used: Vec<usize> = Vec::new();
        let mut resolved = Self::default();
        for (at, pick) in picks.iter().enumerate() {
            match pick {
                Pick::Blank { blank } => resolved.blanks.push(Blank { at, size: *blank }),
                Pick::Page { file, page, rotate, crop } => {
                    let index = used.iter().position(|id| id == file).unwrap_or_else(|| {
                        used.push(*file);
                        used.len() - 1
                    });
                    let edit = PageEdit { rotate: *rotate, crop: crop.as_ref().map(Margins::from) };
                    resolved.picks.push(PagePick { file: index, page: *page, edit });
                }
            }
        }
        resolved.sources = used.iter().map(|id| job.source(*id)).collect::<Result<_, _>>()?;
        Ok(resolved)
    }

    pub fn blank_places(&self) -> BTreeSet<usize> {
        self.blanks.iter().map(|blank| blank.at).collect()
    }
}

impl From<&CropMargins> for Margins {
    fn from(margins: &CropMargins) -> Self {
        let CropMargins { top, right, bottom, left } = *margins;
        Self { top, right, bottom, left }
    }
}
