#![allow(clippy::unwrap_used)] // A failed step should stop the test.

mod common;

use std::path::{Path, PathBuf};

use common::fixtures;
use pdf_engine::monitor::Monitor;
use pdf_engine::protect::{check, lock, unlock};
use pdf_engine::verify::{verify, VerifyOptions};
use pdf_engine::EngineError;

const PASSWORD: &str = "Kunci (rahasia) \\ 2026!";

struct Saved(PathBuf);

impl Saved {
    fn new(name: &str, pdf: &[u8]) -> Self {
        let path = std::env::temp_dir().join(format!("{}-{name}.pdf", std::process::id()));
        std::fs::write(&path, pdf).unwrap();
        Self(path)
    }
}

impl Drop for Saved {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn assert_same(source: &Path, result: &[u8], password: &str) {
    let options = VerifyOptions { password: Some(password.into()), ..Default::default() };
    let sources = [source.to_path_buf()];
    let report = verify(&sources, result, &options, &Monitor::silent()).unwrap();
    assert!(report.passed(), "{}: {:?}", source.display(), report.issues);
    assert_eq!(report.identical_pages, report.pages);
}

#[test]
fn locking_and_unlocking_keeps_every_page() {
    let names =
        ["links_a", "outlines", "form_a", "layers", "scans", "attach_a", "editable", "mixed_pages"];
    for (name, path) in names.iter().zip(fixtures(&names)) {
        let locked = lock(&path, PASSWORD).unwrap().pdf;
        assert_same(&path, &locked, PASSWORD);
        let saved = Saved::new(name, &locked);
        let open = unlock(&saved.0, PASSWORD).unwrap().pdf;
        assert_same(&path, &open, "");
        assert_same(&saved.0, &open, PASSWORD);
    }
}

#[test]
fn a_locked_file_shows_nothing_and_opens_only_with_its_password() {
    let path = &fixtures(&["editable"])[0];
    let locked = lock(path, PASSWORD).unwrap().pdf;
    let saved = Saved::new("wrong", &locked);
    for wrong in ["", "Kunci", "kunci (rahasia) \\ 2026!"] {
        assert!(matches!(unlock(&saved.0, wrong), Err(EngineError::WrongPassword)));
        assert!(matches!(check(&saved.0, wrong), Err(EngineError::WrongPassword)));
    }
    check(&saved.0, PASSWORD).unwrap();
    let has = |text: &[u8]| locked.windows(text.len()).any(|part| part == text);
    assert!(has(b"/AESV3") && !has(b"/Contents") && !has(PASSWORD.as_bytes()));
}

/// Equal bytes in two copies would mean that the key does not come from fresh randomness.
#[test]
fn every_copy_has_its_own_key() {
    let path = &fixtures(&["links_a"])[0];
    let entry = |pdf: &[u8]| {
        let at = pdf.windows(4).position(|part| part == b"/UE<" || part == b"/UE(").unwrap();
        pdf[at..at + 36].to_vec()
    };
    let locked = || lock(path, "a").unwrap().pdf;
    assert_ne!(entry(&locked()), entry(&locked()));
}

#[test]
fn passwords_other_readers_may_refuse_are_not_used() {
    let path = &fixtures(&["links_a"])[0];
    for password in ["", "sandi é", "tab\t", &"x".repeat(128)] {
        assert!(matches!(lock(path, password), Err(EngineError::Invalid(_))));
    }
    assert!(lock(path, &"x".repeat(127)).is_ok());
    let locked = lock(&fixtures(&["locked"])[0], "a");
    assert!(matches!(locked, Err(EngineError::PasswordRequired(_))));
}
