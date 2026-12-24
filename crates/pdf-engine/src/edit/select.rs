use mupdf::pdf::PdfDocument;
use mupdf::text_page::TextPageFlags;

use crate::Result;

pub type Point = (f32, f32);
/// Top left, top right, bottom left and bottom right corner, as the text reads.
pub type Corners = [Point; 4];

/// The letters between two points of a page in reading order, one area per line.
pub fn select_text(doc: &PdfDocument, page: usize, from: Point, to: Point) -> Result<Vec<Corners>> {
    let page = doc.load_pdf_page(i32::try_from(page).unwrap_or(i32::MAX))?;
    let text = page.to_text_page(TextPageFlags::empty())?;
    let mut letters: Vec<(usize, Corners)> = Vec::new();
    let mut line_number = 0;
    for block in text.blocks() {
        for line in block.lines() {
            line_number += 1;
            letters.extend(line.chars().map(|letter| {
                let q = letter.quad();
                let corners = [q.ul, q.ur, q.ll, q.lr].map(|p| (p.x, p.y));
                (line_number, corners)
            }));
        }
    }
    let (Some(first), Some(last)) = (nearest(&letters, from), nearest(&letters, to)) else {
        return Ok(Vec::new());
    };
    let mut areas: Vec<(usize, Corners)> = Vec::new();
    for (line, corners) in &letters[first.min(last)..=first.max(last)] {
        match areas.last_mut() {
            Some((same, area)) if same == line => {
                area[1] = corners[1];
                area[3] = corners[3];
            }
            _ => areas.push((*line, *corners)),
        }
    }
    Ok(areas.into_iter().map(|(_, area)| area).collect())
}

/// Areas of neighbouring lines overlap, so the closest middle decides between them.
fn nearest(letters: &[(usize, Corners)], (x, y): Point) -> Option<usize> {
    let distance = |corners: &Corners| {
        let (across, down) = (span(corners.map(|c| c.0)), span(corners.map(|c| c.1)));
        let beyond = |(low, high): (f32, f32), at: f32| (low - at).max(at - high).max(0.0);
        let off_middle = |(low, high): (f32, f32), at: f32| ((low + high) / 2.0 - at).abs();
        let outside = beyond(across, x).hypot(beyond(down, y));
        (outside, off_middle(across, x) + off_middle(down, y))
    };
    let places = letters.iter().enumerate();
    let distances = places.map(|(index, (_, corners))| (index, distance(corners)));
    let closer = |a: (f32, f32), b: (f32, f32)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1));
    distances.min_by(|a, b| closer(a.1, b.1)).map(|(index, _)| index)
}

fn span(values: [f32; 4]) -> (f32, f32) {
    let low = values.into_iter().fold(f32::INFINITY, f32::min);
    (low, values.into_iter().fold(f32::NEG_INFINITY, f32::max))
}
