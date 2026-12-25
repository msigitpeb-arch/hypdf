#![allow(clippy::expect_used)] // A build script reports problems by panicking.

use std::path::{Path, PathBuf};
use std::process::Command;

const TESSERACT_PARTS: [&str; 12] = [
    "api", "arch", "ccmain", "ccstruct", "ccutil", "classify", "cutil", "dict", "lstm", "textord",
    "viewer", "wordrec",
];
const TESSERACT_OPTIONS: [&str; 6] = [
    "HAVE_LEPTONICA",
    "HAVE_TESSERACT",
    "TESSERACT_IMAGEDATA_AS_PIX",
    "TESSERACT_DISABLE_DEBUG_FONTS",
    "GRAPHICS_DISABLED",
    "DISABLED_LEGACY_ENGINE",
];
/// Leptonica only gets raw pixels, so it needs no image formats.
const IMAGE_FORMATS: [&str; 9] = [
    "LIBPNG",
    "LIBTIFF",
    "LIBJPEG",
    "LIBZ",
    "LIBGIF",
    "LIBUNGIF",
    "LIBWEBP",
    "LIBWEBP_ANIM",
    "LIBJP2K",
];
/// Files for one kind of processor: the end of their name, what turns them on, and the options
/// for other compilers and for MSVC. Tesseract picks among them when it runs.
const X86_FILES: [(&str, &str, &str, &str); 4] = [
    ("sse", "SSE4_1", "-msse4.1", ""),
    ("avx", "AVX", "-mavx", "/arch:AVX"),
    ("avx2", "AVX2", "-mavx2", "/arch:AVX2"),
    ("fma", "FMA", "-mfma", "/arch:AVX2"),
];
const ARM_FILES: [(&str, &str, &str, &str); 1] = [("neon", "NEON", "", "")];
const OTHER_PROCESSORS: [&str; 7] = ["sse", "avx", "avx2", "avx512", "fma", "neon", "rvv"];

fn main() {
    println!("cargo:rerun-if-changed=native");
    let mupdf = mupdf_sources();
    cc::Build::new()
        .files(["native/rewrite.c", "native/fonts.c", "native/protect.c"])
        .include(mupdf.join("include"))
        .compile("pdf_engine_native");
    build_tesseract(&mupdf);
    build_leptonica(&mupdf);
}

/// MuPDF brings the sources of Tesseract, but its own build leaves them out on Windows.
fn build_tesseract(mupdf: &Path) {
    let root = mupdf.join("thirdparty/tesseract");
    let arm = std::env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "aarch64");
    let processors = if arm { &ARM_FILES[..] } else { &X86_FILES[..] };
    let new_build = || {
        let mut build = cc::Build::new();
        build.cpp(true).std("c++17").warnings(false).opt_level(2);
        build.includes([root.join("include"), mupdf.join("thirdparty/leptonica/src")]);
        build.includes([mupdf.join("include"), mupdf.join("scripts/tesseract")]);
        build.includes(TESSERACT_PARTS.map(|part| root.join("src").join(part)));
        for option in TESSERACT_OPTIONS {
            build.define(option, None);
        }
        for (_, feature, _, _) in processors {
            build.define(&format!("HAVE_{feature}"), None);
        }
        build
    };
    let files = sources(mupdf, "tesseract");
    let is_for = |file: &Path, processor: &str| {
        let name = file.file_stem().unwrap_or_default().to_string_lossy();
        file.parent().is_some_and(|parent| parent.ends_with("arch")) && name.ends_with(processor)
    };
    let mut all = new_build();
    for (processor, feature, flag, msvc_flag) in processors {
        let mut build = new_build();
        build.files(files.iter().filter(|file| is_for(file, processor)));
        let is_msvc = build.get_compiler().is_like_msvc();
        let option = if is_msvc { msvc_flag } else { flag };
        if !option.is_empty() {
            build.flag(option);
        }
        if is_msvc {
            build.define(&format!("__{feature}__"), None);
        }
        all.objects(build.compile_intermediates());
    }
    let is_common = |file: &&PathBuf| !OTHER_PROCESSORS.iter().any(|name| is_for(file, name));
    all.files(files.iter().filter(is_common)).file("native/ocr.cpp").compile("pdf_engine_ocr");
}

fn build_leptonica(mupdf: &Path) {
    let root = mupdf.join("thirdparty/leptonica/src");
    let mut build = cc::Build::new();
    build.warnings(false).opt_level(2);
    build.includes([&root, &mupdf.join("include"), &mupdf.join("scripts/tesseract")]);
    for format in IMAGE_FORMATS {
        build.define(&format!("HAVE_{format}"), "0");
    }
    build.files(sources(mupdf, "leptonica")).compile("pdf_engine_leptonica");
}

/// Not every file in the folders is needed, so this reads the list MuPDF builds from.
fn sources(mupdf: &Path, folder: &str) -> Vec<PathBuf> {
    let list = std::fs::read_to_string(mupdf.join("Makelists")).expect("MuPDF lists its files");
    let start = format!("thirdparty/{folder}/src/");
    let names = list.lines().filter_map(|line| line.split_once("_SRC += "));
    let ours = names.map(|(_, name)| name.trim()).filter(|name| name.starts_with(&start));
    ours.map(|name| mupdf.join(name)).collect()
}

/// `mupdf-sys` does not tell dependents where its sources are, so ask cargo.
fn mupdf_sources() -> PathBuf {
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
    PathBuf::from(manifest).with_file_name("mupdf")
}
