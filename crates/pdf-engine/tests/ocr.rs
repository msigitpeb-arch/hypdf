#![allow(clippy::unwrap_used)] // A failed step should stop the test.

mod common;

use std::path::PathBuf;

use mupdf::pdf::PdfDocument;
use mupdf::text_page::TextPageFlags;
use pdf_engine::monitor::Monitor;
use pdf_engine::ocr::{recognise, Recognised};
use pdf_engine::verify::{verify, VerifyOptions};
use pdf_engine::EngineError;

const LINES: [&str; 4] = [
    "Laporan kegiatan bulanan",
    "Seluruh peserta wajib mengisi daftar hadir sebelum acara dimulai.",
    "The meeting starts at 9.30 and every guest receives a printed schedule.",
    "Biaya perjalanan sebesar 1.250.000 dibayarkan setelah laporan diterima.",
];
const TURNED: usize = 1;
const UPSIDE_DOWN: usize = 2;
const NUMBERED: usize = 4;
const REAL_TEXT: usize = 5;

fn read() -> (Vec<PathBuf>, Vec<u8>) {
    let sources = common::fixtures(&["readable_scans"]);
    let pdf = std::fs::read(&sources[0]).unwrap();
    (sources, pdf)
}

fn recognise_all(pdf: &[u8]) -> Recognised {
    recognise(pdf, &[0, 1, 2, 3, 4, 5, 6], &Monitor::silent()).unwrap()
}

/// The text of a page with the place of each letter on the displayed page.
fn letters(pdf: &[u8], page: usize) -> Vec<(char, f32, f32)> {
    let doc = PdfDocument::from_bytes(pdf).unwrap();
    let text = doc.load_pdf_page(page as i32).unwrap();
    let text = text.to_text_page(TextPageFlags::empty()).unwrap();
    let mut letters = Vec::new();
    for block in text.blocks() {
        for line in block.lines() {
            letters.extend(line.chars().map(|c| (c.char().unwrap(), c.origin().x, c.origin().y)));
        }
    }
    letters
}

fn text(pdf: &[u8], page: usize) -> String {
    let letters: String = letters(pdf, page).into_iter().map(|(letter, _, _)| letter).collect();
    letters.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn scans_get_text_whichever_way_up_and_look_the_same() {
    let (sources, pdf) = read();
    let result = recognise_all(&pdf);
    assert_eq!(result.pages.keys().copied().collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
    assert_eq!((result.skipped, result.unclear), (vec![REAL_TEXT], vec![]));
    for page in 0..=NUMBERED {
        let found = text(&result.pdf, page);
        for line in LINES {
            assert!(found.contains(line), "page {page}: {found}");
        }
    }
    let options = VerifyOptions { edited: result.pages, ..Default::default() };
    let report = verify(&sources, &result.pdf, &options, &Monitor::silent()).unwrap();
    assert!(report.passed(), "{:?}", report.issues);
    assert_eq!(report.identical_pages, report.pages);
}

#[test]
fn words_are_where_their_picture_is() {
    let (_, pdf) = read();
    let result = recognise_all(&pdf).pdf;
    let near = |page: usize, letter: char, (x, y): (f32, f32)| {
        let found = letters(&result, page);
        let (_, left, top) = *found.iter().find(|(l, _, _)| *l == letter).unwrap();
        assert!((left - x).hypot(top - y) < 3.0, "page {page}: {letter} at {left}, {top}");
    };
    // The first line starts at 72, 100 on a page of 595 by 842 points.
    near(0, 'L', (72.0, 100.0));
    near(TURNED, 'L', (842.0 - 100.0, 72.0));
    near(UPSIDE_DOWN, 'L', (595.0 - 72.0, 842.0 - 100.0));
}

#[test]
fn a_second_run_finds_nothing_to_do() {
    let (_, pdf) = read();
    let first = recognise_all(&pdf);
    let second = recognise_all(&first.pdf);
    assert!(second.pages.is_empty(), "{:?}", second.pages.keys());
    assert_eq!(second.skipped, [0, 1, 2, 3, 4, 5]);
}

#[test]
fn text_that_is_already_there_is_not_doubled() {
    let (_, pdf) = read();
    let result = recognise_all(&pdf).pdf;
    // One is the page number, the other is in 1.250.000.
    assert_eq!(text(&result, NUMBERED).matches('5').count(), 2);
    for name in ["links_a", "mixed_pages", "form_a"] {
        let short = std::fs::read(&common::fixtures(&[name])[0]).unwrap();
        let result = recognise(&short, &[0], &Monitor::silent()).unwrap();
        assert!(result.pages.is_empty(), "{name}: {}", text(&result.pdf, 0));
    }
}

#[test]
fn reading_can_be_stopped() {
    let (_, pdf) = read();
    let monitor = Monitor::silent();
    monitor.cancel();
    assert!(matches!(recognise(&pdf, &[0], &monitor), Err(EngineError::Cancelled)));
}

/// The first page has a picture of random dots.
#[test]
fn noise_is_named_as_unclear_and_does_not_take_long() {
    let noise = std::fs::read(&common::fixtures(&["outlines"])[0]).unwrap();
    let start = std::time::Instant::now();
    let result = recognise(&noise, &[0], &Monitor::silent()).unwrap();
    assert_eq!(result.unclear, [0]);
    assert!(result.pages.is_empty(), "{}", text(&result.pdf, 0));
    assert!(start.elapsed().as_secs() < 30);
}
