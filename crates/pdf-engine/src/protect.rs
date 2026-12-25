use std::ffi::CString;
use std::path::Path;

use mupdf::pdf::PdfDocument;

use crate::document::{authenticate, open, open_with, to_bytes_without_password, with_large_stack};
use crate::merge::is_signed;
use crate::{native, EngineError, Result};

/// The longest password a PDF can have.
pub const LONGEST_PASSWORD: usize = 127;

/// Random bytes for one locked file. Must match `secrets` in protect.c.
#[repr(C)]
pub struct Secrets([u8; Self::SIZE]);

impl Secrets {
    const SIZE: usize = 32 + 16 + 16 + 4 + 16 + 6;

    fn new() -> Result<Self> {
        let mut bytes = [0; Self::SIZE];
        getrandom::fill(&mut bytes).map_err(|e| EngineError::Codec(e.to_string()))?;
        Ok(Self(bytes))
    }
}

pub struct Copy {
    pub pdf: Vec<u8>,
    /// Digital signatures no longer match, since the file was written anew.
    pub was_signed: bool,
}

/// A copy that opens only with the password, encrypted with AES-256.
pub fn lock(path: &Path, password: &str) -> Result<Copy> {
    // Readers disagree about how other letters are encoded, which would lock people out.
    if !password.bytes().all(|b| b == b' ' || b.is_ascii_graphic()) {
        let text = "use only letters without accents, digits and common symbols in the password";
        return Err(EngineError::Invalid(text.into()));
    }
    if password.is_empty() || password.len() > LONGEST_PASSWORD {
        let text = format!("the password needs 1 to {LONGEST_PASSWORD} characters");
        return Err(EngineError::Invalid(text));
    }
    let password = CString::new(password).map_err(|e| EngineError::Invalid(e.to_string()))?;
    with_large_stack(|| {
        let doc = open(path)?;
        let was_signed = is_signed(&doc.catalog()?)?;
        let plain = to_bytes_without_password(&doc)?;
        let pdf = native::protect(&plain, &password, &Secrets::new()?)?;
        if !PdfDocument::from_bytes(&pdf)?.needs_password()? {
            return Err(EngineError::Invalid("the copy could not be locked".into()));
        }
        Ok(Copy { pdf, was_signed })
    })
}

/// A copy that opens without a password. The password must be known.
pub fn unlock(path: &Path, password: &str) -> Result<Copy> {
    with_large_stack(|| {
        let doc = open_with(path, Some(password))?;
        let was_signed = is_signed(&doc.catalog()?)?;
        let pdf = native::pack_objects(&to_bytes_without_password(&doc)?, false)?;
        Ok(Copy { pdf, was_signed })
    })
}

/// Fails if the password does not open the file.
pub fn check(path: &Path, password: &str) -> Result<()> {
    authenticate(&mut PdfDocument::from_bytes(&std::fs::read(path)?)?, Some(password))
}
