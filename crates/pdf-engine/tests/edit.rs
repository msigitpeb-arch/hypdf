#![allow(clippy::unwrap_used, clippy::panic)] // A failed step should stop the test.

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use pdf_engine::edit::{
    edit, text_lines, Anchor, Area, Change, Edited, EditedPages, Mark, Replacement, Shape, Stamp,
};
use pdf_engine::monitor::Monitor;
use pdf_engine::preview::Preview;
use pdf_engine::verify::{verify, Check, VerifyOptions};
use pdf_engine::EngineError;

const SHARED: usize = 0;
const SHARED_TWIN: usize = 1;
const ROTATED: usize = 2;
const SUBSET_FONT: usize = 3;
const RED: [f32; 3] = [0.9, 0.1, 0.1];

fn fixture() -> (Vec<PathBuf>, Vec<u8>) {
    let paths = common::fixtures(&["editable"]);
    let pdf = std::fs::read(&paths[0]).unwrap();
    (paths, pdf)
}

fn texts(pdf: &[u8], page: usize) -> Vec<String> {
    text_lines(pdf, page).unwrap().into_iter().map(|line| line.text).collect()
}

fn replace(line: usize, text: &str, anchor: Anchor) -> Change {
    Change::Text(Replacement { line, text: text.into(), anchor })
}

fn issues(sources: &[PathBuf], pdf: &[u8], edited: EditedPages) -> Vec<Check> {
    let options = VerifyOptions { edited, ..Default::default() };
    let report = verify(sources, pdf, &options, &Monitor::silent()).unwrap();
    report.issues.iter().map(|issue| issue.check).collect()
}

#[test]
fn lines_join_what_reads_as_one_text() {
    let (_, pdf) = fixture();
    let expected = ["Harga satuan", " biru", "Kolom 100 akhir", "Baris dua", "Baris tiga"];
    assert_eq!(texts(&pdf, SHARED), expected);
}

#[test]
fn replaced_text_leaves_everything_else_in_place() {
    let (sources, pdf) = fixture();
    let changes = [
        (SHARED, replace(0, "Harga total", Anchor::Left)),
        (SHARED, replace(3, "Baris kedua", Anchor::Left)),
        (SHARED, replace(4, "Baris (3)", Anchor::Left)),
    ];
    let Edited { pdf: result, pages: edited, .. } = edit(&pdf, &changes).unwrap();
    let expected = ["Harga total", " biru", "Kolom 100 akhir", "Baris kedua", "Baris (3)"];
    assert_eq!(texts(&result, SHARED), expected);
    assert_eq!(texts(&result, SHARED_TWIN), texts(&pdf, SHARED));
    assert_eq!(issues(&sources, &result, edited), []);
}

#[test]
fn changes_outside_the_edited_parts_are_found() {
    let (sources, pdf) = fixture();
    let changes = [(SHARED, replace(0, "Harga total", Anchor::Left))];
    let Edited { pdf: result, pages: mut edited, .. } = edit(&pdf, &changes).unwrap();
    for page in edited.values_mut() {
        page.text.clear();
    }
    let found = issues(&sources, &result, edited);
    assert!(found.contains(&Check::Text), "{found:?}");
    assert!(found.iter().any(|check| matches!(check, Check::Appearance(_))), "{found:?}");
}

#[test]
fn columns_keep_their_place_and_the_anchor_keeps_its_edge() {
    let (sources, pdf) = fixture();
    let edges = |pdf: &[u8]| {
        let line = &text_lines(pdf, SHARED).unwrap()[2];
        (line.corners[0].0, line.corners[1].0)
    };
    for anchor in [Anchor::Left, Anchor::Centre, Anchor::Right] {
        let change = replace(2, "Kolom 25000 akhir", anchor);
        let Edited { pdf: result, pages: edited, .. } = edit(&pdf, &[(SHARED, change)]).unwrap();
        let ((old_start, old_end), (start, end)) = (edges(&pdf), edges(&result));
        assert!((old_start - start).abs() < 0.01 && (old_end - end).abs() < 0.01, "{anchor:?}");
        assert_eq!(issues(&sources, &result, edited), []);
    }
    let change = replace(0, "Harga", Anchor::Right);
    let Edited { pdf: result, .. } = edit(&pdf, &[(SHARED, change)]).unwrap();
    let (old, new) = (text_lines(&pdf, SHARED).unwrap(), text_lines(&result, SHARED).unwrap());
    assert!((old[0].corners[1].0 - new[0].corners[1].0).abs() < 0.01);
}

#[test]
fn letters_the_font_lacks_are_named() {
    let (_, pdf) = fixture();
    let attempt = |text: &str| edit(&pdf, &[(SUBSET_FONT, replace(0, text, Anchor::Left))]);
    let Edited { pdf: result, .. } = attempt("Nomor 4202").unwrap();
    assert_eq!(texts(&result, SUBSET_FONT), ["Nomor 4202"]);
    match attempt("Nomor 2025 Z") {
        Err(EngineError::MissingLetters(letters)) => assert_eq!(letters, "5Z"),
        other => panic!("expected missing letters, got {:?}", other.map(|_| ())),
    }
}

#[test]
fn marks_are_added_as_annotations_only() {
    let (sources, pdf) = fixture();
    let area = Area { left: 100.0, top: 200.0, right: 260.0, bottom: 240.0 };
    for page in [SHARED, ROTATED] {
        let line = &text_lines(&pdf, page).unwrap()[0];
        let corners = line.corners.map(|(x, y)| (x as f32, y as f32));
        let stroke = vec![(300.0, 300.0), (340.0, 330.0), (360.0, 300.0)];
        let shapes = [
            Shape::Highlight(vec![corners]),
            Shape::Underline(vec![corners]),
            Shape::StrikeOut(vec![corners]),
            Shape::Rectangle { area, width: 2.0 },
            Shape::Pen { strokes: vec![stroke], width: 2.0 },
            Shape::Text { area, text: "Catatan baru".into(), size: 12.0 },
        ];
        let marks = shapes.map(|shape| (page, Change::Mark(Mark { shape, colour: RED })));
        let Edited { pdf: result, pages: edited, .. } = edit(&pdf, &marks).unwrap();
        assert_eq!(texts(&result, page), texts(&pdf, page));
        assert_eq!(issues(&sources, &result, edited), []);
    }
}

#[test]
fn text_boxes_name_letters_they_cannot_show() {
    let (_, pdf) = fixture();
    let area = Area { left: 100.0, top: 200.0, right: 260.0, bottom: 240.0 };
    let shape = Shape::Text { area, text: "Rp 5 \u{4e2d}".into(), size: 12.0 };
    match edit(&pdf, &[(0, Change::Mark(Mark { shape, colour: RED }))]) {
        Err(EngineError::MissingLetters(letters)) => assert_eq!(letters, "\u{4e2d}"),
        other => panic!("expected missing letters, got {:?}", other.map(|_| ())),
    }
}

#[test]
fn empty_marks_are_refused() {
    let (_, pdf) = fixture();
    let mark = Mark { shape: Shape::Highlight(Vec::new()), colour: RED };
    assert!(edit(&pdf, &[(0, Change::Mark(mark))]).is_err());
}

#[test]
fn selecting_covers_whole_lines_between_two_points() {
    let (sources, pdf) = fixture();
    let lines = text_lines(&pdf, SHARED).unwrap();
    let middle = |a: (f64, f64), b: (f64, f64)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let from = middle(lines[3].corners[0], lines[3].corners[2]);
    let to = middle(lines[4].corners[1], lines[4].corners[3]);
    let point = |(x, y): (f64, f64)| (x as f32, y as f32);
    let preview = Preview::open(&sources[0]).unwrap();
    let areas = preview.select_text(SHARED, point(from), point(to)).unwrap();
    assert_eq!(areas.len(), 2);
    assert!((areas[1][1].0 - to.0 as f32).abs() < 1.5);
}

#[test]
fn signatures_stand_upright_and_share_one_image() {
    let (sources, pdf) = fixture();
    let png = common::fixtures(&["editable"])[0].with_file_name("picture.png");
    let image = Arc::new(std::fs::read(png).unwrap());
    let area = Area { left: 100.0, top: 300.0, right: 220.0, bottom: 380.0 };
    let stamp = || Change::Stamp(Stamp { area, image: Arc::clone(&image) });
    let one = edit(&pdf, &[(SHARED, stamp())]).unwrap();
    let later = Shape::Rectangle { area, width: 1.0 };
    let later = Change::Mark(Mark { shape: later, colour: RED });
    let signed = edit(&pdf, &[(SHARED, stamp()), (ROTATED, stamp()), (SHARED, later)]).unwrap();
    assert!(signed.pdf.len() < one.pdf.len() + 2500);
    for page in [SHARED, ROTATED] {
        let drawn = Preview::from_bytes(&signed.pdf).unwrap().page_image(page, 842).unwrap();
        let drawn = image::load_from_memory(&drawn).unwrap().to_rgb8();
        let [r, g, _] = drawn.get_pixel(110, 310).0;
        let [_, _, b] = drawn.get_pixel(210, 370).0;
        assert!(r > 150 && g < 110 && b > 150, "page {page}");
        let [r, g, b] = drawn.get_pixel(110, 370).0;
        assert!(r > 200 && g > 200 && b > 200, "page {page}");
    }
    assert_eq!(issues(&sources, &signed.pdf, signed.pages), []);
}
