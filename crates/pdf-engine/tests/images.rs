#![allow(clippy::unwrap_used, clippy::panic)] // A failed step should stop the test.

use std::path::{Path, PathBuf};

use image::RgbImage;
use pdf_engine::images::{check, is_image, to_pdf, ImagePick, Layout, Paper};
use pdf_engine::monitor::Monitor;
use pdf_engine::preview::Preview;

const ALL: [&str; 5] = [
    "photo_turned.jpg",
    "photo_cmyk.jpg",
    "picture.png",
    "picture_1bit.png",
    "picture_see_through.png",
];
const ACTUAL_SIZE: Layout = Layout { paper: Paper::Image, margin: 0.0 };

fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

fn pick(name: &str, rotate: i32) -> ImagePick {
    ImagePick { path: path(name), rotate }
}

fn pages(pdf: &[u8]) -> Vec<(f32, f32)> {
    let round = |v: f32| (v * 10.0).round() / 10.0;
    let sizes = Preview::from_bytes(pdf).unwrap().summary().unwrap().pages;
    sizes.into_iter().map(|(w, h)| (round(w), round(h))).collect()
}

fn draw(pdf: &[u8], page: usize) -> RgbImage {
    let jpeg = Preview::from_bytes(pdf).unwrap().page_image(page, 240).unwrap();
    image::load_from_memory(&jpeg).unwrap().to_rgb8()
}

fn is_red(image: &RgbImage, x: u32, y: u32) -> bool {
    let [r, g, b] = image.get_pixel(x, y).0;
    r > 150 && g < 110 && b < 110
}

#[test]
fn every_kind_of_image_is_stored_without_change() {
    let picks = ALL.map(|name| pick(name, 0));
    let pdf = to_pdf(&picks, ACTUAL_SIZE, &Monitor::silent()).unwrap();
    check(&picks, &pdf, &Monitor::silent()).unwrap();
    let jpeg = std::fs::read(path("photo_turned.jpg")).unwrap();
    assert!(pdf.windows(jpeg.len()).any(|part| part == jpeg));
}

#[test]
fn a_different_image_is_noticed() {
    for (stored, claimed) in
        [("photo_cmyk.jpg", "photo_turned.jpg"), ("picture_1bit.png", "picture.png")]
    {
        let pdf = to_pdf(&[pick(stored, 0)], ACTUAL_SIZE, &Monitor::silent()).unwrap();
        assert!(check(&[pick(claimed, 0)], &pdf, &Monitor::silent()).is_err());
    }
}

#[test]
fn photos_stand_upright_and_turn_when_asked() {
    let picks = [0, 90, 180, 270].map(|rotate| pick("photo_turned.jpg", rotate));
    let pdf = to_pdf(&picks, ACTUAL_SIZE, &Monitor::silent()).unwrap();
    assert_eq!(pages(&pdf), [(120.0, 80.0), (80.0, 120.0), (120.0, 80.0), (80.0, 120.0)]);
    let red_corners = [(10, 10), (150, 10), (230, 150), (10, 230)];
    for (page, (x, y)) in red_corners.into_iter().enumerate() {
        assert!(is_red(&draw(&pdf, page), x, y), "page {page}");
    }
}

#[test]
fn paper_follows_the_image_and_margins_stay_empty() {
    let picks = [pick("picture.png", 0), pick("picture.png", 90)];
    let layout = Layout { paper: Paper::A4, margin: 36.0 };
    let pdf = to_pdf(&picks, layout, &Monitor::silent()).unwrap();
    assert_eq!(pages(&pdf), [(841.9, 595.3), (595.3, 841.9)]);
    let page = draw(&pdf, 0);
    assert!(!is_red(&page, 5, 40) && is_red(&page, 30, 40));
}

#[test]
fn png_files_do_not_grow() {
    let scene = image::RgbImage::from_fn(600, 400, |x, y| {
        image::Rgb([(x / 3) as u8, (y / 2) as u8, ((x + y) / 4) as u8])
    });
    let source = std::env::temp_dir().join(format!("pdf-engine-{}.png", std::process::id()));
    scene.save(&source).unwrap();
    let size = source.metadata().unwrap().len() as usize;
    let picks = [ImagePick { path: source.clone(), rotate: 0 }];
    let pdf = to_pdf(&picks, ACTUAL_SIZE, &Monitor::silent());
    let same = pdf.as_ref().map(|pdf| check(&picks, pdf, &Monitor::silent()).is_ok());
    std::fs::remove_file(&source).unwrap();
    assert!(same.unwrap());
    assert!(pdf.unwrap().len() < size + 1500);
}

#[test]
fn an_image_used_twice_is_stored_once() {
    let once = to_pdf(&[pick("picture.png", 0)], ACTUAL_SIZE, &Monitor::silent()).unwrap();
    let picks = vec![pick("picture.png", 0); 20];
    let often = to_pdf(&picks, ACTUAL_SIZE, &Monitor::silent()).unwrap();
    check(&picks, &often, &Monitor::silent()).unwrap();
    assert!(often.len() < once.len() + 20 * 700, "{} and {}", once.len(), often.len());
}

#[test]
fn unusable_input_is_refused() {
    assert!(is_image(&path("picture.png")) && !is_image(&path("editable.pdf")));
    assert!(to_pdf(&[], ACTUAL_SIZE, &Monitor::silent()).is_err());
    let wide = Layout { paper: Paper::A4, margin: 400.0 };
    assert!(to_pdf(&[pick("picture.png", 0)], wide, &Monitor::silent()).is_err());
    assert!(to_pdf(&[pick("not_a_pdf.pdf", 0)], ACTUAL_SIZE, &Monitor::silent()).is_err());
}
