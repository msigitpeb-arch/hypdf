#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::fixtures;
use mupdf::pdf::PdfDocument;
use pdf_engine::merge::merge_to_bytes;
use pdf_engine::monitor::Monitor;
use pdf_engine::verify::{verify, VerifyOptions};
use pdf_engine::EngineError;

fn merge_verified(names: &[&str]) -> PdfDocument {
    let sources = fixtures(names);
    let (bytes, report) = merge_to_bytes(&sources).unwrap();
    let check = verify(&sources, &bytes, &VerifyOptions::default(), &Monitor::silent()).unwrap();
    assert!(check.passed(), "{:?}", check.issues);
    assert_eq!(check.identical_pages, report.pages);
    PdfDocument::from_bytes(&bytes).unwrap()
}

#[test]
fn same_destination_name_in_two_files_keeps_both_targets() {
    let merged = merge_verified(&["links_a", "links_b"]);
    let named_target = |page: i32| {
        let page = merged.load_page(page).unwrap();
        let links: Vec<_> = page.links().unwrap().collect();
        links.last().unwrap().dest.unwrap().loc.page_number
    };
    assert_eq!((named_target(0), named_target(4)), (1, 7));
}

#[test]
fn bookmarks_are_nested_below_each_file() {
    let merged = merge_verified(&["links_a", "mixed_pages", "links_b"]);
    let outline = merged.outlines().unwrap();
    let titles: Vec<_> = outline.iter().map(|o| o.title.as_str()).collect();
    assert_eq!(titles, ["links_a", "mixed_pages", "links_b"]);
    assert_eq!(outline[0].down[0].down[0].title, "Bagian é");
    assert_eq!(outline[2].dest.unwrap().loc.page_number, 8);
}

#[test]
fn equal_form_field_names_stay_separate() {
    let merged = merge_verified(&["form_a", "form_b"]);
    let form = merged.catalog().unwrap().get_dict("AcroForm").unwrap().unwrap();
    let parents = form.get_dict("Fields").unwrap().unwrap();
    let value = |index| {
        let parent = parents.get_array(index).unwrap().unwrap();
        let field = parent.get_dict("Kids").unwrap().unwrap().get_array(0).unwrap().unwrap();
        field.get_dict("V").unwrap().unwrap().as_string().unwrap()
    };
    assert_eq!((value(0), value(1)), ("Budi".into(), "Siti".into()));
}

#[test]
fn hidden_layers_stay_hidden() {
    merge_verified(&["layers", "layers", "links_a"]);
}

#[test]
fn attachments_with_the_same_name_are_both_kept() {
    let merged = merge_verified(&["attach_a", "attach_b"]);
    assert_eq!(merged.embedded_files().unwrap().len(), 2);
}

#[test]
fn damaged_file_is_repaired_or_refused_but_never_half_merged() {
    merge_verified(&["broken", "links_b"]);
    assert!(merge_to_bytes(&fixtures(&["links_a", "not_a_pdf"])).is_err());
}

#[test]
fn locked_file_reports_password() {
    let error = merge_to_bytes(&fixtures(&["locked"])).unwrap_err();
    assert!(matches!(error, EngineError::PasswordRequired(_)));
}

#[test]
fn long_bookmark_lists_are_not_cut_off() {
    let merged = merge_verified(&["many_bookmarks", "links_a"]);
    assert_eq!(merged.outlines().unwrap()[0].down.len(), 600);
}

#[test]
fn bookmark_by_page_number_follows_its_own_file() {
    let merged = merge_verified(&["links_a", "numbered_target"]);
    let outline = merged.outlines().unwrap();
    assert_eq!(outline[1].down[0].dest.unwrap().loc.page_number, 5);
}

#[test]
fn bookmarks_do_not_carry_dead_tags_along() {
    let has_tag = |doc: &PdfDocument| {
        (1..doc.count_objects().unwrap() as i32).any(|number| {
            let kind = doc.new_indirect(number, 0).unwrap().get_dict("S").unwrap();
            kind.is_some_and(|kind| kind.as_name().is_ok_and(|name| name == b"H1"))
        })
    };
    let source = std::fs::read(&fixtures(&["tagged_bookmark"])[0]).unwrap();
    assert!(has_tag(&PdfDocument::from_bytes(&source).unwrap()));
    assert!(!has_tag(&merge_verified(&["tagged_bookmark", "links_a"])));
}
