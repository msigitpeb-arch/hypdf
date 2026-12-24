#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::fixtures;
use mupdf::pdf::PdfDocument;
use pdf_engine::monitor::Monitor;
use pdf_engine::output;
use pdf_engine::verify::{verify, Check, VerifyOptions};

fn checks(source: &str, result: &[u8]) -> Vec<Check> {
    let report =
        verify(&fixtures(&[source]), result, &VerifyOptions::default(), &Monitor::silent())
            .unwrap();
    report.issues.iter().map(|i| i.check).collect()
}

fn edited(name: &str, edit: impl FnOnce(&mut PdfDocument)) -> Vec<u8> {
    let bytes = std::fs::read(&fixtures(&[name])[0]).unwrap();
    let mut doc = PdfDocument::from_bytes(&bytes).unwrap();
    edit(&mut doc);
    let mut out = Vec::new();
    doc.write_to(&mut out).unwrap();
    out
}

#[test]
fn different_text_is_detected() {
    let other = std::fs::read(&fixtures(&["links_b"])[0]).unwrap();
    let found = checks("links_a", &other);
    assert!(!found.is_empty());
}

#[test]
fn missing_page_is_detected() {
    let shorter = edited("links_a", |doc| doc.delete_page(3).unwrap());
    assert_eq!(checks("links_a", &shorter), [Check::PageCount]);
}

#[test]
fn removed_links_are_detected() {
    let stripped = edited("links_a", |doc| {
        doc.load_pdf_page(0).unwrap().object().dict_delete("Annots").unwrap();
    });
    let found = checks("links_a", &stripped);
    assert!(found.contains(&Check::Links) && found.contains(&Check::Annotations));
}

#[test]
fn source_is_never_overwritten() {
    let sources = fixtures(&["links_a"]);
    assert!(output::save(&sources[0], b"x", &sources).is_err());
}
