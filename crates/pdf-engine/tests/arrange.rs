#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::fixtures;
use mupdf::pdf::PdfDocument;
use pdf_engine::arrange::{arrange, arrange_with_blanks, Blank, Margins, PageEdit, PagePick};
use pdf_engine::merge::Warning;
use pdf_engine::monitor::Monitor;
use pdf_engine::verify::{verify, VerifyOptions};

const PLAIN: PageEdit = PageEdit { rotate: 0, crop: None };

fn pick(file: usize, page: usize) -> PagePick {
    PagePick { file, page, edit: PLAIN }
}

fn arrange_verified(names: &[&str], picks: Vec<PagePick>) -> (PdfDocument, Vec<Warning>) {
    let sources = fixtures(names);
    let (bytes, warnings) = arrange(&sources, &picks).unwrap();
    let options = VerifyOptions { picks: Some(picks), ..Default::default() };
    let check = verify(&sources, &bytes, &options, &Monitor::silent()).unwrap();
    assert!(check.passed(), "{:?}", check.issues);
    assert_eq!(check.identical_pages, check.pages);
    (PdfDocument::from_bytes(&bytes).unwrap(), warnings)
}

fn source(name: &str) -> PdfDocument {
    PdfDocument::from_bytes(&std::fs::read(&fixtures(&[name])[0]).unwrap()).unwrap()
}

fn size(doc: &PdfDocument, page: i32) -> (f32, f32) {
    let bounds = doc.load_pdf_page(page).unwrap().bounds().unwrap();
    (bounds.width().round(), bounds.height().round())
}

fn contains(doc: &PdfDocument, wanted: &str) -> bool {
    (1..doc.xref_len().unwrap() as i32).any(|number| {
        let object = doc.new_indirect(number, 0).unwrap();
        let stream = object.is_stream().unwrap().then(|| object.read_stream().unwrap());
        let text = format!("{}", object.resolve().unwrap().unwrap());
        text.contains(wanted)
            || stream.is_some_and(|s| String::from_utf8_lossy(&s).contains(wanted))
    })
}

#[test]
fn reordered_and_duplicated_pages_match_their_sources() {
    let picks = vec![pick(0, 3), pick(0, 0), pick(0, 0), pick(0, 2), pick(0, 1)];
    let (doc, _) = arrange_verified(&["links_a"], picks);
    assert_eq!(doc.page_count().unwrap(), 5);
}

#[test]
fn pages_of_several_files_can_be_mixed() {
    let picks = vec![pick(1, 0), pick(0, 1), pick(1, 2), pick(0, 0)];
    arrange_verified(&["links_a", "links_b"], picks);
}

#[test]
fn empty_pages_go_between_the_others() {
    let picks: Vec<_> = (0..4).map(|page| pick(0, page)).collect();
    let blank = |at| Blank { at, size: (300.0, 200.0) };
    for names in [&["links_a"][..], &["links_a", "links_b"]] {
        let sources = fixtures(names);
        let blanks = [blank(0), blank(2), blank(6)];
        let (bytes, _) = arrange_with_blanks(&sources, &picks, &blanks).unwrap();
        let mut options = VerifyOptions {
            picks: Some(picks.clone()),
            blanks: blanks.iter().map(|b| b.at).collect(),
            ..Default::default()
        };
        let check = verify(&sources, &bytes, &options, &Monitor::silent()).unwrap();
        assert!(check.passed(), "{:?}", check.issues);
        let doc = PdfDocument::from_bytes(&bytes).unwrap();
        assert_eq!((doc.page_count().unwrap(), size(&doc, 2)), (7, (300.0, 200.0)));
        options.blanks = [0, 3, 6].into();
        assert!(!verify(&sources, &bytes, &options, &Monitor::silent()).unwrap().passed());
    }
    assert!(arrange_with_blanks(&fixtures(&["links_a"]), &picks, &[blank(9)]).is_err());
}

#[test]
fn deleted_pages_leave_nothing_behind() {
    let (doc, _) = arrange_verified(&["links_a"], vec![pick(0, 1), pick(0, 2)]);
    let page_objects = (1..doc.xref_len().unwrap() as i32).filter(|number| {
        let kind = doc.new_indirect(*number, 0).unwrap().get_dict("Type").unwrap();
        kind.is_some_and(|k| k.as_name().is_ok_and(|n| n == b"Page"))
    });
    assert_eq!(page_objects.count(), 2);
}

#[test]
fn form_values_of_deleted_pages_are_gone() {
    assert!(contains(&source("form_a"), "Budi"));
    let (doc, _) = arrange_verified(&["form_a", "links_a"], vec![pick(1, 0)]);
    assert!(!contains(&doc, "Budi"));
}

#[test]
fn only_bookmarks_to_kept_pages_remain() {
    let (doc, _) = arrange_verified(&["numbered_target"], vec![pick(0, 1), pick(0, 2)]);
    assert_eq!(doc.outlines().unwrap()[0].dest.unwrap().loc.page_number, 0);
    let (doc, _) = arrange_verified(&["numbered_target"], vec![pick(0, 0)]);
    assert!(doc.outlines().unwrap().is_empty());
}

#[test]
fn margins_follow_the_displayed_page_after_rotation() {
    let crop = Some(Margins { top: 100.0, right: 0.0, bottom: 0.0, left: 20.0 });
    let edits = [
        PageEdit { rotate: 0, crop },
        PageEdit { rotate: 90, crop },
        PageEdit { rotate: 180, crop },
        PageEdit { rotate: -90, crop },
    ];
    let picks = edits.iter().map(|edit| PagePick { file: 0, page: 0, edit: *edit }).collect();
    let (doc, _) = arrange_verified(&["links_a"], picks);
    let (width, height) = size(&source("links_a"), 0);
    let upright = (width - 20.0, height - 100.0);
    let turned = (height - 20.0, width - 100.0);
    let sizes: Vec<_> = (0..4).map(|page| size(&doc, page)).collect();
    assert_eq!(sizes, [upright, turned, upright, turned]);
    // The text sits 100 pt lower on the uncropped page, so its place must move up by that.
    let first_y = |doc: &PdfDocument| {
        let words = doc.load_pdf_page(0).unwrap().words(Default::default()).unwrap();
        words[0].bounds.y0
    };
    let original = source("links_a");
    assert!((first_y(&original) - first_y(&doc) - 100.0).abs() < 0.1);
}

#[test]
fn impossible_requests_are_refused() {
    let sources = fixtures(&["links_a"]);
    let huge = Some(Margins { top: 900.0, ..Default::default() });
    let cropped = PagePick { file: 0, page: 0, edit: PageEdit { rotate: 0, crop: huge } };
    assert!(arrange(&sources, &[cropped]).is_err());
    assert!(arrange(&sources, &[pick(0, 99)]).is_err());
    assert!(arrange(&sources, &[pick(1, 0)]).is_err());
    assert!(arrange(&sources, &[]).is_err());
}

#[test]
fn copied_pages_keep_their_annotations() {
    arrange_verified(&["form_a"], vec![pick(0, 0), pick(0, 0)]);
}

/// MuPDF repairs such a file halfway and forgets edits made before that.
#[test]
fn damaged_files_keep_their_new_order() {
    let mut bytes = std::fs::read(&fixtures(&["links_a"])[0]).unwrap();
    let table = bytes.windows(6).position(|w| w == b"\nxref\n").unwrap();
    let last_entry = bytes.windows(7).rposition(|w| w == b"trailer").unwrap() - 20;
    assert!(table < last_entry);
    bytes[last_entry..last_entry + 10].copy_from_slice(b"0000000003");
    let path = std::env::temp_dir().join(format!("pdf-tools-damaged-{}.pdf", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let sources = [path];
    let picks: Vec<_> = [3, 2, 1, 0, 0].map(|page| pick(0, page)).to_vec();
    let (result, _) = arrange(&sources, &picks).unwrap();
    let options = VerifyOptions { picks: Some(picks), ..Default::default() };
    let check = verify(&sources, &result, &options, &Monitor::silent()).unwrap();
    std::fs::remove_file(&sources[0]).unwrap();
    assert!(check.passed(), "{:?}", check.issues);
}
