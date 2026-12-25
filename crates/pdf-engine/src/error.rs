use std::path::PathBuf;
use std::{fmt, io};

pub type Result<T> = std::result::Result<T, EngineError>;

#[derive(Debug)]
pub enum EngineError {
    Pdf(mupdf::Error),
    Pdfium(String),
    Io(io::Error),
    Codec(String),
    PasswordRequired(PathBuf),
    WrongPassword,
    Invalid(String),
    /// Letters the font of the edited text does not have.
    MissingLetters(String),
    Cancelled,
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pdf(e) => write!(f, "PDF error: {e}"),
            Self::Pdfium(e) => write!(f, "PDFium error: {e}"),
            Self::Io(e) => write!(f, "file error: {e}"),
            Self::Codec(e) => write!(f, "image codec error: {e}"),
            Self::PasswordRequired(p) => write!(f, "password required: {}", p.display()),
            Self::WrongPassword => f.write_str("this password does not open the PDF"),
            Self::Invalid(e) => f.write_str(e),
            Self::MissingLetters(letters) => {
                write!(f, "this font does not have: {letters}")
            }
            Self::Cancelled => f.write_str("cancelled"),
        }
    }
}

impl std::error::Error for EngineError {}

impl From<mupdf::Error> for EngineError {
    fn from(e: mupdf::Error) -> Self {
        Self::Pdf(e)
    }
}

impl From<io::Error> for EngineError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
