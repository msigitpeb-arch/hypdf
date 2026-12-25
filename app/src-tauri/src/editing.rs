use std::path::PathBuf;

use pdf_engine::edit::{
    self, Anchor, Area, Change, Corners, Edge, Mark, Point, Replacement, Running, Shape, Stamp,
    Watermark,
};
use pdf_engine::merge::Warning;
use pdf_engine::output;
use pdf_engine::preview::Preview;
use pdf_engine::verify::VerifyOptions;
use serde::{Deserialize, Serialize};
use tauri::ipc::Response;
use tauri::{AppHandle, Manager};

use crate::files::Files;
use crate::images::Pictures;
use crate::jobs::{self, file_name, message};
use crate::outcome::{Report, SavedFile};

const MAX_SIDE: u32 = 2400;

#[derive(Serialize)]
pub struct TextLine {
    text: String,
    corners: [(f64, f64); 4],
}

#[derive(Deserialize)]
pub struct PageChange {
    page: usize,
    #[serde(flatten)]
    kind: Kind,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Kind {
    Text { line: usize, text: String, anchor: Side },
    Highlight { areas: Vec<Corners>, colour: [f32; 3] },
    Underline { areas: Vec<Corners>, colour: [f32; 3] },
    StrikeOut { areas: Vec<Corners>, colour: [f32; 3] },
    Rectangle { area: Bounds, width: f32, colour: [f32; 3] },
    Pen { strokes: Vec<Vec<Point>>, width: f32, colour: [f32; 3] },
    Note { area: Bounds, text: String, size: f32, colour: [f32; 3] },
    Picture { area: Bounds, picture: usize },
    Running { edge: End, anchor: Side, text: String, size: f32, distance: f32 },
    Watermark { text: String, diagonal: bool, size: f32, opacity: f32, colour: [f32; 3] },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Side {
    Left,
    Centre,
    Right,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum End {
    Top,
    Bottom,
}

impl From<Side> for Anchor {
    fn from(side: Side) -> Self {
        match side {
            Side::Left => Self::Left,
            Side::Centre => Self::Centre,
            Side::Right => Self::Right,
        }
    }
}

#[derive(Deserialize)]
struct Bounds {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl From<Bounds> for Area {
    fn from(b: Bounds) -> Self {
        Self { left: b.left, top: b.top, right: b.right, bottom: b.bottom }
    }
}

impl Kind {
    fn into_change(self, pictures: &Pictures) -> Result<Change, String> {
        let (shape, colour) = match self {
            Kind::Text { line, text, anchor } => {
                return Ok(Change::Text(Replacement { line, text, anchor: anchor.into() }));
            }
            Kind::Running { edge, anchor, text, size, distance } => {
                let edge = match edge {
                    End::Top => Edge::Top,
                    End::Bottom => Edge::Bottom,
                };
                let line = Running { text, size, edge, anchor: anchor.into(), distance };
                return Ok(Change::Running(line));
            }
            Kind::Watermark { text, diagonal, size, opacity, colour } => {
                let mark = Watermark { text, diagonal, size, opacity, colour };
                return Ok(Change::Watermark(mark));
            }
            Kind::Picture { area, picture } => {
                let image = pictures.get(picture).ok_or("The signature is gone.")?;
                return Ok(Change::Stamp(Stamp { area: area.into(), image }));
            }
            Kind::Highlight { areas, colour } => (Shape::Highlight(areas), colour),
            Kind::Underline { areas, colour } => (Shape::Underline(areas), colour),
            Kind::StrikeOut { areas, colour } => (Shape::StrikeOut(areas), colour),
            Kind::Rectangle { area, width, colour } => {
                (Shape::Rectangle { area: area.into(), width }, colour)
            }
            Kind::Pen { strokes, width, colour } => (Shape::Pen { strokes, width }, colour),
            Kind::Note { area, text, size, colour } => {
                (Shape::Text { area: area.into(), text, size }, colour)
            }
        };
        Ok(Change::Mark(Mark { shape, colour }))
    }
}

fn to_engine(
    pictures: &Pictures,
    changes: Vec<PageChange>,
) -> Result<Vec<(usize, Change)>, String> {
    let convert = |change: PageChange| Ok((change.page, change.kind.into_change(pictures)?));
    changes.into_iter().map(convert).collect()
}

/// Reads the file away from the window's thread and answers from it.
async fn with_file<T: Send + 'static>(
    app: AppHandle,
    file: usize,
    work: impl FnOnce(&[u8]) -> pdf_engine::Result<T> + Send + 'static,
) -> Result<T, String> {
    let path = app.state::<Files>().path(file).ok_or("The file is not open.")?;
    let read = move || {
        let pdf = std::fs::read(path).map_err(|e| message(e.into()))?;
        work(&pdf).map_err(message)
    };
    tauri::async_runtime::spawn_blocking(read).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn text_lines(app: AppHandle, file: usize, page: usize) -> Result<Vec<TextLine>, String> {
    let lines = with_file(app, file, move |pdf| edit::text_lines(pdf, page)).await?;
    Ok(lines.into_iter().map(|line| TextLine { text: line.text, corners: line.corners }).collect())
}

#[tauri::command]
pub async fn select_text(
    app: AppHandle,
    file: usize,
    page: usize,
    from: Point,
    to: Point,
) -> Result<Vec<Corners>, String> {
    with_file(app, file, move |pdf| Preview::from_bytes(pdf)?.select_text(page, from, to)).await
}

/// The page with changes that are not saved yet, as a JPEG.
#[tauri::command]
pub async fn preview_edits(
    app: AppHandle,
    file: usize,
    page: usize,
    side: u32,
    changes: Vec<PageChange>,
) -> Result<Response, String> {
    let changes = to_engine(&app.state(), changes)?;
    let draw = move |pdf: &[u8]| {
        Preview::with_changes(pdf, &changes)?.page_image(page, side.clamp(1, MAX_SIDE))
    };
    Ok(Response::new(with_file(app, file, draw).await?))
}

#[tauri::command]
pub async fn edit(
    app: AppHandle,
    file: usize,
    changes: Vec<PageChange>,
    path: PathBuf,
) -> Result<Report, String> {
    jobs::run(app, move |job| {
        job.progress("combine", 0, 0);
        let source = job.source(file)?;
        let original = std::fs::read(&source).map_err(|e| message(e.into()))?;
        let changes = to_engine(&job.app.state(), changes)?;
        let result = edit::edit(&original, &changes).map_err(message)?;
        let mut report = Report { edited_pages: result.pages.len(), ..Default::default() };
        if result.was_signed {
            report.add_losses(&[Warning::SignatureInvalidated(source.clone())]);
        }
        let sources = [source];
        let options = VerifyOptions { edited: result.pages, ..Default::default() };
        let check = job.check(&sources, &result.pdf, options)?;
        report.add_check(&check);
        if changes.iter().any(|(_, change)| matches!(change, Change::Running(_))) {
            report.covered = check.covered;
        }
        output::save(&path, &result.pdf, &sources).map_err(message)?;
        report.files.push(SavedFile { name: file_name(&path), size: result.pdf.len() });
        Ok((report, vec![path]))
    })
    .await
}
