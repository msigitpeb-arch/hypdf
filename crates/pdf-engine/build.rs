#![allow(clippy::expect_used)] // A build script reports problems by panicking.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=native");
    cc::Build::new()
        .files(["native/rewrite.c", "native/fonts.c", "native/protect.c"])
        .include(mupdf_headers())
        .compile("pdf_engine_native");
}

/// `mupdf-sys` does not tell dependents where its headers are, so ask cargo.
fn mupdf_headers() -> PathBuf {
    let cargo = std::env::var("CARGO").expect("cargo sets CARGO for build scripts");
    let target = std::env::var("TARGET").expect("cargo sets TARGET for build scripts");
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--offline"])
        .args(["--filter-platform", &target])
        .output()
        .expect("cargo metadata runs");
    let text = String::from_utf8_lossy(&output.stdout).replace("\\\\", "/");
    let manifest = text
        .split("\"manifest_path\":\"")
        .filter_map(|rest| rest.split('"').next())
        .find(|path| path.contains("/mupdf-sys-"))
        .expect("mupdf-sys is a dependency");
    PathBuf::from(manifest).with_file_name("mupdf").join("include")
}
