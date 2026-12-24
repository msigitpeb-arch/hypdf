use std::path::Path;
use std::time::Instant;

use pdf_engine::compress::{self, Compressed, Container, Outcome, SizeLimit};
use pdf_engine::monitor::Monitor;
use pdf_engine::verify::{verify, VerifyOptions, VerifyReport};
use pdf_engine::{merge, output, package, EngineError};

use crate::args::{Args, Command};

const SHOWN: usize = 8;

/// Returns whether the result passed every check.
pub fn run(args: Args) -> Result<bool, String> {
    let started = Instant::now();
    let passed = match args.command {
        Command::Merge => run_merge(&args),
        Command::Compress => run_compress(&args),
        Command::Pack => run_pack(&args),
        Command::Verify => run_verify(&args),
    }
    .map_err(|e| e.to_string())?;
    println!("finished in {:.1} s", started.elapsed().as_secs_f32());
    Ok(passed)
}

fn run_merge(args: &Args) -> Result<bool, EngineError> {
    let (pdf, report) = merge::merge_to_bytes(&args.inputs)?;
    print_merge(&report);
    check_and_save(args, &pdf, &pdf, VerifyOptions::default())
}

fn run_compress(args: &Args) -> Result<bool, EngineError> {
    let source = std::fs::read(&args.inputs[0])?;
    let (container, monitor) = (Container::Pdf, Monitor::silent());
    let compressed = match (args.limit, args.preset) {
        (Some(bytes), _) => compress::to_limit(&source, SizeLimit { bytes, container }, &monitor)?,
        (None, Some(preset)) => compress::to_preset(&source, preset, container, &monitor)?,
        (None, None) => {
            let pdf = compress::lossless(&args.inputs[0])?;
            return check_and_save(args, &pdf, &pdf, VerifyOptions::default());
        }
    };
    print_compressed(&compressed);
    let options = verify_options(&compressed);
    check_and_save(args, &compressed.pdf, &compressed.pdf, options)
}

fn run_pack(args: &Args) -> Result<bool, EngineError> {
    let started = Instant::now();
    let (merged, report) = merge::merge_to_bytes(&args.inputs)?;
    print_merge(&report);
    println!("merge {:.1} s", started.elapsed().as_secs_f32());
    let limit = SizeLimit { bytes: args.limit.unwrap_or(usize::MAX), container: Container::Zip };
    let compressed = compress::to_limit(&merged, limit, &Monitor::silent())?;
    print_compressed(&compressed);
    println!("compress {:.1} s", started.elapsed().as_secs_f32());
    let name = args.file.with_extension("pdf");
    let name = name.file_name().unwrap_or_default().to_string_lossy();
    let zip = package::zip_bytes(&name, &compressed.pdf)?;
    let options = verify_options(&compressed);
    check_and_save(args, &compressed.pdf, &zip, options)
}

fn verify_options(compressed: &Compressed) -> VerifyOptions {
    VerifyOptions {
        changed_pages: compressed.changed_pages(),
        blurry: compressed.is_blurry(),
        fonts_repacked: !matches!(compressed.outcome, Outcome::Lossless { .. }),
        ..Default::default()
    }
}

fn run_verify(args: &Args) -> Result<bool, EngineError> {
    let pdf = std::fs::read(&args.file)?;
    let options = VerifyOptions { pdfium: args.pdfium.clone(), ..Default::default() };
    let report = verify(&args.inputs, &pdf, &options, &Monitor::silent())?;
    print_verify(&report);
    Ok(report.passed())
}

/// A result that fails verification is never written.
fn check_and_save(
    args: &Args,
    pdf: &[u8],
    file: &[u8],
    mut options: VerifyOptions,
) -> Result<bool, EngineError> {
    options.pdfium.clone_from(&args.pdfium);
    let report = verify(&args.inputs, pdf, &options, &Monitor::silent())?;
    print_verify(&report);
    if report.passed() {
        save(&args.file, file, args)?;
    } else {
        println!("not saved: verification failed");
    }
    Ok(report.passed())
}

fn save(path: &Path, bytes: &[u8], args: &Args) -> Result<(), EngineError> {
    output::save(path, bytes, &args.inputs)?;
    println!("saved {} ({} bytes)", path.display(), bytes.len());
    Ok(())
}

fn print_merge(report: &merge::MergeReport) {
    println!("merged {} pages", report.pages);
    for warning in &report.warnings {
        println!("  warning: {warning:?}");
    }
}

fn print_compressed(result: &Compressed) {
    println!("{:?}, {} images re-encoded", result.outcome, result.images.len());
    for image in result.images.iter().take(SHOWN) {
        let pages: Vec<_> = image.pages.iter().map(|p| p + 1).collect();
        println!("  score {:.3} pages {pages:?} {} bytes", image.score, image.bytes);
    }
}

fn print_verify(report: &VerifyReport) {
    println!(
        "verify: {} pages, {} identical, {} issues, PDFium {}",
        report.pages,
        report.identical_pages,
        report.issues.len(),
        if report.pdfium_checked { "checked" } else { "not checked" }
    );
    for issue in report.issues.iter().take(SHOWN * 3) {
        println!("  issue: page {:?} {:?}", issue.page.map(|p| p + 1), issue.check);
    }
    for (page, difference) in report.differences.iter().take(SHOWN) {
        println!("  page {} rms {:.2} shift {:.2}", page + 1, difference.rms, difference.shift);
    }
}
