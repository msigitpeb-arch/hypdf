#![allow(clippy::unwrap_used)] // A failed step should stop the test.

mod common;

use std::path::PathBuf;

use mupdf::pdf::PdfDocument;
use mupdf::Buffer;
use pdf_engine::edit::{edit, Anchor, Change, Edge, Edited, Running, Watermark};
use pdf_engine::monitor::Monitor;
use pdf_engine::preview::Preview;
use pdf_engine::verify::{verify, VerifyOptions, VerifyReport};

fn watermark(text: &str, diagonal: bool) -> Change {
    let colour = [0.8, 0.1, 0.1];
    Change::Watermark(Watermark { text: text.into(), diagonal, size: 1.0, opacity: 0.3, colour })
}

fn read(name: &str) -> (Vec<PathBuf>, Vec<u8>, usize) {
    let paths = common::fixtures(&[name]);
    let pdf = std::fs::read(&paths[0]).unwrap();
    let options = VerifyOptions::default();
    let pages = verify(&paths, &pdf, &options, &Monitor::silent()).unwrap().pages;
    (paths, pdf, pages)
}

fn check(sources: &[PathBuf], pdf: &[u8], result: &Edited) -> VerifyReport {
    let options = VerifyOptions { edited: result.pages.clone(), ..Default::default() };
    verify(sources, pdf, &options, &Monitor::silent()).unwrap()
}

/// Covers turned, cropped and differently sized pages, shared content, scans and layers.
#[test]
fn watermarks_show_on_every_page_and_change_nothing_below() {
    let names = ["editable", "mixed_pages", "links_a", "outlines", "scans", "layers", "form_a"];
    for name in names {
        let (sources, pdf, count) = read(name);
        for diagonal in [true, false] {
            let changes: Vec<_> = (0..count).map(|p| (p, watermark("ÅDRAFTg", diagonal))).collect();
            let result = edit(&pdf, &changes).unwrap();
            let report = check(&sources, &result.pdf, &result);
            assert!(report.passed(), "{name}: {:?}", report.issues);
            let (before, after) =
                (Preview::from_bytes(&pdf).unwrap(), Preview::from_bytes(&result.pdf).unwrap());
            for page in 0..count {
                let image = |preview: &Preview| preview.page_image(page, 300).unwrap();
                assert_ne!(image(&before), image(&after), "{name}: page {page}");
            }
        }
    }
}

#[test]
fn changes_below_the_letters_are_found() {
    let (sources, pdf, _) = read("editable");
    let result = edit(&pdf, &[(0, watermark("DRAFT", true))]).unwrap();
    let area = result.pages[&0].overlay.as_ref().unwrap()[2];
    let mut doc = PdfDocument::from_bytes(&result.pdf).unwrap();
    let mut page = doc.find_page(0).unwrap();
    let parts = page.get_dict("Contents").unwrap().unwrap();
    let height = doc.load_pdf_page(0).unwrap().bounds().unwrap().height();
    let (x, y) = ((area.left + area.right) / 2.0, height - (area.top + area.bottom) / 2.0);
    let dot = Buffer::from_bytes(format!("{x} {y} 3 3 re f\n").as_bytes()).unwrap();
    let dot = doc.add_stream(&dot, None, false).unwrap();
    let last = parts.len().unwrap() as i32 - 1;
    let mut contents = doc.new_array().unwrap();
    for index in 0..last {
        contents.array_push(parts.get_array(index).unwrap().unwrap()).unwrap();
    }
    contents.array_push(dot).unwrap();
    contents.array_push(parts.get_array(last).unwrap().unwrap()).unwrap();
    page.dict_put("Contents", contents).unwrap();
    let mut changed = Vec::new();
    doc.write_to(&mut changed).unwrap();
    assert!(!check(&sources, &changed, &result).passed());
}

#[test]
fn a_page_gets_one_watermark_after_its_other_changes() {
    let (sources, pdf, _) = read("links_a");
    let number = Change::Running(Running {
        text: "1".into(),
        size: 10.0,
        edge: Edge::Bottom,
        anchor: Anchor::Centre,
        distance: 20.0,
    });
    let both = edit(&pdf, &[(0, watermark("COPY", true)), (0, number)]).unwrap();
    assert!(check(&sources, &both.pdf, &both).passed());
    assert!(edit(&pdf, &[(0, watermark("A", true)), (0, watermark("B", true))]).is_err());
    assert!(edit(&pdf, &[(0, watermark("页", true))]).is_err());
}
