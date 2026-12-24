use std::path::PathBuf;

use pdf_engine::compress::Preset;

pub const USAGE: &str = "\
usage:
  pdf-tools merge    -o out.pdf a.pdf b.pdf ...
  pdf-tools compress -o out.pdf in.pdf [--limit BYTES | --preset hyper|small|medium]
  pdf-tools pack     -o out.zip a.pdf b.pdf ... --limit BYTES
  pdf-tools verify   -r result.pdf a.pdf b.pdf ...
options:
  --pdfium PATH   also compare with PDFium (library file)";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Merge,
    Compress,
    Pack,
    Verify,
}

#[derive(Debug)]
pub struct Args {
    pub command: Command,
    pub inputs: Vec<PathBuf>,
    /// Output file, or the file to check for `verify`.
    pub file: PathBuf,
    pub limit: Option<usize>,
    pub preset: Option<Preset>,
    pub pdfium: Option<PathBuf>,
}

pub fn parse(mut raw: impl Iterator<Item = String>) -> Result<Args, String> {
    let command = match raw.next().as_deref() {
        Some("merge") => Command::Merge,
        Some("compress") => Command::Compress,
        Some("pack") => Command::Pack,
        Some("verify") => Command::Verify,
        _ => return Err(USAGE.into()),
    };
    let (mut inputs, mut file) = (Vec::new(), None);
    let (mut limit, mut preset, mut pdfium) = (None, None, None);
    while let Some(arg) = raw.next() {
        let mut value = || raw.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "-o" | "-r" => file = Some(PathBuf::from(value()?)),
            "--pdfium" => pdfium = Some(PathBuf::from(value()?)),
            "--preset" => preset = Some(parse_preset(&value()?)?),
            "--limit" => {
                let text = value()?;
                limit = Some(text.parse().map_err(|_| format!("invalid limit: {text}"))?);
            }
            option if option.starts_with('-') => return Err(format!("unknown option {option}")),
            _ => inputs.push(PathBuf::from(&arg)),
        }
    }
    let file = file.ok_or(USAGE)?;
    if inputs.is_empty() || (command == Command::Pack && limit.is_none()) {
        return Err(USAGE.into());
    }
    if command == Command::Compress && inputs.len() != 1 {
        return Err("compress takes exactly one PDF".into());
    }
    Ok(Args { command, inputs, file, limit, preset, pdfium })
}

fn parse_preset(name: &str) -> Result<Preset, String> {
    match name {
        "hyper" => Ok(Preset::Hyper),
        "small" => Ok(Preset::Small),
        "medium" => Ok(Preset::Medium),
        _ => Err(format!("unknown preset {name}")),
    }
}
