#![allow(clippy::unwrap_used)] // A failed step should stop the test.

mod common;

use common::fixtures;
use pdf_engine::export::{pages_to_images, Format, Picture};
use pdf_engine::monitor::Monitor;
use pdf_engine::{EngineError, Result};

fn convert(name: &str, pages: &[usize], format: Format, dpi: u16) -> Result<Vec<(usize, Vec<u8>)>> {
    let path = &fixtures(&[name])[0];
    let save = |index, image| Ok((index, image));
    pages_to_images(path, pages, Picture { format, dpi }, &Monitor::silent(), save)
}

#[test]
fn every_page_becomes_an_image_of_its_displayed_size() {
    for format in [Format::Jpeg, Format::Png] {
        let images = convert("mixed_pages", &[0, 1, 2], format, 144).unwrap();
        let places: Vec<usize> = images.iter().map(|(index, _)| *index).collect();
        assert_eq!(places, [0, 1, 2]);
        let size = |n: usize| {
            let image = image::load_from_memory(&images[n].1).unwrap();
            (image.width(), image.height())
        };
        // The first page is cropped, the third is turned.
        assert_eq!([size(0), size(1), size(2)], [(960, 1360), (1684, 1190), (1684, 1190)]);
    }
}

#[test]
fn chosen_pages_keep_their_order() {
    let all = convert("mixed_pages", &[0, 1], Format::Png, 72).unwrap();
    let turned = convert("mixed_pages", &[1, 0], Format::Png, 72).unwrap();
    assert_eq!(turned[0].1, all[1].1);
    assert_eq!(turned[1].1, all[0].1);
}

/// Word and other programs place an image in its real size only if it says its resolution.
#[test]
fn images_carry_their_resolution() {
    let jpeg = &convert("mixed_pages", &[0], Format::Jpeg, 300).unwrap()[0].1;
    assert_eq!(jpeg[13..18], [1, 1, 44, 1, 44]);
    let png = &convert("mixed_pages", &[0], Format::Png, 300).unwrap()[0].1;
    let chunk = png.windows(4).position(|name| name == b"pHYs").unwrap();
    assert_eq!(png[chunk + 4..chunk + 8], 11811_u32.to_be_bytes());
}

#[test]
fn impossible_requests_are_refused() {
    let huge = convert("mixed_pages", &[0], Format::Png, 5000).unwrap_err();
    assert!(huge.to_string().contains("page 1 is too large for 5000 DPI"));
    assert!(convert("mixed_pages", &[99], Format::Png, 72).is_err());
    let locked = convert("locked", &[0], Format::Png, 72).unwrap_err();
    assert!(matches!(locked, EngineError::PasswordRequired(_)));
}

#[test]
fn a_cancelled_job_stops() {
    let monitor = Monitor::silent();
    monitor.cancel();
    let picture = Picture { format: Format::Png, dpi: 72 };
    let result =
        pages_to_images(&fixtures(&["mixed_pages"])[0], &[0], picture, &monitor, |_, _| Ok(()));
    assert!(matches!(result, Err(EngineError::Cancelled)));
}
