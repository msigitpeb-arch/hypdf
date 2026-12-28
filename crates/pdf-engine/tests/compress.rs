#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use common::fixtures;
use pdf_engine::compress::{
    lossless, lossless_bytes, to_limit, to_preset, Container, Outcome, Preset, SizeLimit,
};
use pdf_engine::monitor::Monitor;
use pdf_engine::verify::{verify, VerifyOptions};
use pdf_engine::EngineError;

fn limit(bytes: usize) -> SizeLimit {
    SizeLimit { bytes, container: Container::Pdf }
}

#[test]
fn lossless_changes_no_pixel() {
    for name in ["scans", "links_a", "form_a", "layers", "mixed_pages", "outlines"] {
        let sources = fixtures(&[name]);
        let packed = lossless(&sources[0]).unwrap();
        let check =
            verify(&sources, &packed, &VerifyOptions::default(), &Monitor::silent()).unwrap();
        assert!(check.passed(), "{name}: {:?}", check.issues);
        assert_eq!(check.identical_pages, check.pages, "{name}");
    }
}

#[test]
fn equal_pictures_are_stored_once() {
    let sources = fixtures(&["twins"]);
    let packed = lossless(&sources[0]).unwrap();
    let check = verify(&sources, &packed, &VerifyOptions::default(), &Monitor::silent()).unwrap();
    assert!(check.passed(), "{:?}", check.issues);
    let pictures = packed.windows(14).filter(|part| part == b"/Subtype/Image").count();
    assert_eq!(pictures, 4, "two different pictures, each with its mask");
}

#[test]
fn limit_changes_scans_but_not_the_chart() {
    let sources = fixtures(&["scans"]);
    let original = std::fs::read(&sources[0]).unwrap();
    let wanted = lossless(&sources[0]).unwrap().len() * 7 / 10;
    let result = to_limit(&original, limit(wanted), &Monitor::silent()).unwrap();
    assert!(matches!(result.outcome, Outcome::Reached { bytes } if bytes <= wanted));
    assert_eq!(result.changed_pages(), [0, 1].into());
    let options = VerifyOptions {
        changed_pages: result.changed_pages(),
        fonts_repacked: true,
        ..Default::default()
    };
    let check = verify(&sources, &result.pdf, &options, &Monitor::silent()).unwrap();
    assert!(check.passed(), "{:?}", check.issues);
}

#[test]
fn presets_rise_in_size_and_change_only_scans() {
    let sources = fixtures(&["scans"]);
    let original = std::fs::read(&sources[0]).unwrap();
    let mut sizes = Vec::new();
    for preset in [Preset::Hyper, Preset::Small, Preset::Medium] {
        let result = to_preset(&original, preset, Container::Pdf, &Monitor::silent()).unwrap();
        assert_eq!(result.changed_pages(), [0, 1].into(), "{preset:?}");
        assert_eq!(result.is_blurry(), preset == Preset::Hyper);
        let options = VerifyOptions {
            changed_pages: result.changed_pages(),
            blurry: result.is_blurry(),
            fonts_repacked: true,
            ..Default::default()
        };
        let check = verify(&sources, &result.pdf, &options, &Monitor::silent()).unwrap();
        assert!(check.passed(), "{preset:?}: {:?}", check.issues);
        sizes.push(result.pdf.len());
    }
    sizes.push(lossless(&sources[0]).unwrap().len());
    assert!(sizes.is_sorted(), "{sizes:?}");
}

#[test]
fn impossible_limit_is_reported_instead_of_blurring() {
    let original = std::fs::read(&fixtures(&["scans"])[0]).unwrap();
    let result = to_limit(&original, limit(20_000), &Monitor::silent()).unwrap();
    assert!(matches!(result.outcome, Outcome::TooLarge { bytes } if bytes > 20_000));
    assert!(result.kept_bytes() < result.pdf.len());
}

#[test]
fn generous_limit_keeps_every_pixel() {
    let original = std::fs::read(&fixtures(&["scans"])[0]).unwrap();
    let result = to_limit(&original, limit(usize::MAX), &Monitor::silent()).unwrap();
    assert!(result.images.is_empty());
}

#[test]
fn repeated_outlines_are_shared_without_visible_change() {
    let sources = fixtures(&["outlines"]);
    let packed = lossless(&sources[0]).unwrap();
    let result = to_limit(&packed, limit(packed.len() - 1), &Monitor::silent()).unwrap();
    assert!(matches!(result.outcome, Outcome::Reached { .. }), "{:?}", result.outcome);
    assert_eq!(result.redrawn_pages, [0].into());
    let options = VerifyOptions {
        changed_pages: result.changed_pages(),
        fonts_repacked: true,
        ..Default::default()
    };
    let check = verify(&sources, &result.pdf, &options, &Monitor::silent()).unwrap();
    assert!(check.passed(), "{:?}", check.issues);
    assert!(check.differences.iter().all(|(_, d)| d.rms < 2.0), "{:?}", check.differences);
}

#[test]
fn kept_pictures_look_the_same_in_every_preset() {
    let sources = fixtures(&["pictures"]);
    let original = std::fs::read(&sources[0]).unwrap();
    for preset in [Preset::Hyper, Preset::Small, Preset::Medium] {
        let result = to_preset(&original, preset, Container::Pdf, &Monitor::silent()).unwrap();
        assert!(matches!(result.outcome, Outcome::Reached { .. }), "{:?}", result.outcome);
        assert!(result.changed_pages().is_empty());
        let options = VerifyOptions { fonts_repacked: true, ..Default::default() };
        let check = verify(&sources, &result.pdf, &options, &Monitor::silent()).unwrap();
        assert!(check.passed(), "{preset:?}: {:?}", check.issues);
        assert_eq!(check.identical_pages, 2);
    }
}

#[test]
fn cancelling_stops_before_the_first_picture() {
    let original = std::fs::read(&fixtures(&["scans"])[0]).unwrap();
    let monitor = Monitor::new(|_, _, _| panic!("no step may start"));
    monitor.cancel();
    let result = to_preset(&original, Preset::Medium, Container::Pdf, &monitor);
    assert!(matches!(result, Err(EngineError::Cancelled)));
    assert!(matches!(lossless_bytes(original, &monitor), Err(EngineError::Cancelled)));
}

#[test]
fn locked_file_is_refused() {
    let locked = std::fs::read(&fixtures(&["locked"])[0]).unwrap();
    assert!(to_limit(&locked, limit(usize::MAX), &Monitor::silent()).is_err());
    assert!(lossless(&fixtures(&["locked"])[0]).is_err());
}

#[test]
fn small_files_never_grow() {
    for name in ["attach_a", "numbered_target", "links_a"] {
        let source = &fixtures(&[name])[0];
        assert!(lossless(source).unwrap().len() <= std::fs::read(source).unwrap().len());
    }
}
