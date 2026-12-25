#![allow(clippy::unwrap_used)] // A failed step should stop the test.

mod common;

use std::path::PathBuf;

use pdf_engine::edit::{edit, text_lines, Anchor, Change, Edge, Edited, Running};
use pdf_engine::monitor::Monitor;
use pdf_engine::verify::{verify, VerifyOptions, VerifyReport};
use pdf_engine::EngineError;

const DISTANCE: f32 = 20.0;

fn line(text: &str, edge: Edge, anchor: Anchor) -> Change {
    Change::Running(Running { text: text.into(), size: 10.0, edge, anchor, distance: DISTANCE })
}

fn read(name: &str) -> (Vec<PathBuf>, Vec<u8>, usize) {
    let paths = common::fixtures(&[name]);
    let pdf = std::fs::read(&paths[0]).unwrap();
    let options = VerifyOptions::default();
    let pages = verify(&paths, &pdf, &options, &Monitor::silent()).unwrap().pages;
    (paths, pdf, pages)
}

fn check(sources: &[PathBuf], result: &Edited) -> VerifyReport {
    let options = VerifyOptions { edited: result.pages.clone(), ..Default::default() };
    verify(sources, &result.pdf, &options, &Monitor::silent()).unwrap()
}

/// Covers turned, cropped and differently sized pages, shared content and fonts.
#[test]
fn numbers_appear_upright_in_place_and_change_nothing_else() {
    let names = ["editable", "mixed_pages", "links_a", "outlines", "scans", "layers", "form_a"];
    for name in names {
        let (sources, pdf, count) = read(name);
        let changes: Vec<_> = (0..count)
            .map(|page| (page, line(&format!("Page {}", page + 1), Edge::Bottom, Anchor::Right)))
            .collect();
        let result = edit(&pdf, &changes).unwrap();
        let report = check(&sources, &result);
        assert!(report.passed(), "{name}: {:?}", report.issues);
        for page in 0..count {
            let lines = text_lines(&result.pdf, page).unwrap();
            let text = format!("Page {}", page + 1);
            let number = lines.iter().find(|line| line.text == text);
            let [top_left, top_right, bottom_left, _] = number.unwrap().corners;
            assert!(top_left.0 < top_right.0 && top_left.1 < bottom_left.1, "{name}: not upright");
            let area = result.pages[&page].text[0];
            assert!((top_left.0 as f32) >= area.left && (top_right.0 as f32) <= area.right);
        }
    }
}

#[test]
fn a_second_run_adds_to_the_first() {
    let (_, pdf, _) = read("links_a");
    let first = edit(&pdf, &[(0, line("Atas é", Edge::Top, Anchor::Centre))]).unwrap();
    let path = std::env::temp_dir().join(format!("running-{}.pdf", std::process::id()));
    std::fs::write(&path, &first.pdf).unwrap();
    let second = edit(&first.pdf, &[(0, line("Bawah", Edge::Bottom, Anchor::Left))]).unwrap();
    let report = check(std::slice::from_ref(&path), &second);
    std::fs::remove_file(path).unwrap();
    assert!(report.passed(), "{:?}", report.issues);
    let texts: Vec<_> = text_lines(&second.pdf, 0).unwrap().into_iter().map(|l| l.text).collect();
    assert!(texts.contains(&"Atas é".into()) && texts.contains(&"Bawah".into()), "{texts:?}");
}

#[test]
fn text_on_top_of_something_is_reported() {
    let (sources, pdf, _) = read("editable");
    let top = text_lines(&pdf, 0).unwrap()[0].corners[0].1 as f32;
    let over = |distance| {
        let text = "Harga ".repeat(3);
        let edge = Edge::Top;
        let line = Running { text, size: 10.0, edge, anchor: Anchor::Left, distance };
        let result = edit(&pdf, &[(0, Change::Running(line))]).unwrap();
        check(&sources, &result).covered
    };
    assert_eq!(over(top), [0]);
    assert!(over(5.0).is_empty());
}

#[test]
fn text_that_cannot_be_shown_is_refused() {
    let (_, pdf, _) = read("links_a");
    let refused = |text: &str| edit(&pdf, &[(0, line(text, Edge::Top, Anchor::Left))]);
    assert!(matches!(refused(&"lebar ".repeat(60)), Err(EngineError::Invalid(_))));
    assert!(matches!(refused("页"), Err(EngineError::MissingLetters(_))));
}
