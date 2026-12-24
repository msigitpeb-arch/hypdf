use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_uchar, CStr};

use crate::{EngineError, Result};

const NAME_SIZE: usize = 128;
const MAX_LETTERS: usize = 8;
const MESSAGE_SIZE: usize = 256;
/// Letters that look the same but that fonts list under different numbers.
const SAME_LOOK: [&[char]; 2] = [&[' ', '\u{a0}'], &['-', '\u{2010}', '\u{ad}']];

#[repr(C)]
struct RawCode {
    code: u32,
    code_bytes: c_int,
    letters: [c_int; MAX_LETTERS],
    letter_count: c_int,
    width: f32,
    drawable: c_int,
}

#[repr(C)]
struct RawFont {
    name: [c_char; NAME_SIZE],
    vertical: c_int,
    code_count: usize,
    codes: *mut RawCode,
}

extern "C" {
    fn pdf_engine_page_fonts(
        data: *const c_uchar,
        size: usize,
        page: c_int,
        out: *mut *mut RawFont,
        count: *mut usize,
        message: *mut c_char,
        message_size: usize,
    ) -> c_int;
    fn pdf_engine_free_fonts(fonts: *mut RawFont, count: usize);
}

pub type Code = Vec<u8>;

#[derive(Debug, Clone)]
pub struct Letter {
    pub text: String,
    /// Relative to the font size.
    pub width: f64,
    drawable: bool,
}

pub struct Font {
    pub vertical: bool,
    letters: HashMap<Code, Letter>,
    codes: HashMap<char, Code>,
}

impl Font {
    /// Splits a shown string into its letters. `None` if the font does not explain a code.
    pub fn read(&self, bytes: &[u8]) -> Option<Vec<(Code, Letter)>> {
        let mut rest = bytes;
        let mut found = Vec::new();
        while !rest.is_empty() {
            let (code, letter) = (1..=2.min(rest.len()))
                .find_map(|length| self.letters.get_key_value(&rest[..length]))?;
            found.push((code.clone(), letter.clone()));
            rest = &rest[code.len()..];
        }
        Some(found)
    }

    pub fn code_for(&self, letter: char) -> Option<(&Code, &Letter)> {
        let same = SAME_LOOK.iter().find(|group| group.contains(&letter));
        let code = std::iter::once(&letter)
            .chain(same.into_iter().copied().flatten())
            .find_map(|candidate| self.codes.get(candidate))?;
        self.letters.get_key_value(code)
    }

    fn from_raw(codes: &[RawCode], vertical: bool) -> Self {
        let mut font = Self { vertical, letters: HashMap::new(), codes: HashMap::new() };
        for raw in codes {
            let bytes = raw.code.to_be_bytes();
            let code = bytes[bytes.len() - raw.code_bytes as usize..].to_vec();
            let letters = &raw.letters[..raw.letter_count as usize];
            let text: Option<String> = letters.iter().map(|l| char::from_u32(*l as u32)).collect();
            let text = text.filter(|t| !t.is_empty()).unwrap_or_else(|| "\u{fffd}".into());
            let letter =
                Letter { text, width: f64::from(raw.width) / 1000.0, drawable: raw.drawable != 0 };
            if let Some(single) = letter.only_char() {
                font.codes.entry(single).or_insert_with(|| code.clone());
            }
            font.letters.insert(code, letter);
        }
        font
    }
}

impl Letter {
    /// The letter this code can be used to write.
    fn only_char(&self) -> Option<char> {
        let mut chars = self.text.chars();
        let (first, more) = (chars.next()?, chars.next().is_some());
        let usable = self.width > 0.0 && (self.drawable || first.is_whitespace());
        (!more && usable).then_some(first)
    }
}

/// The fonts of a page by the name its content uses.
pub fn page_fonts(pdf: &[u8], page: i32) -> Result<HashMap<Vec<u8>, Font>> {
    let mut raw = std::ptr::null_mut();
    let mut count = 0;
    let mut message: [c_char; MESSAGE_SIZE] = [0; MESSAGE_SIZE];
    // SAFETY: the input outlives the call, the message buffer is zeroed and stays
    // NUL-terminated, and the fonts are only read after success, up to the reported counts,
    // and freed once.
    unsafe {
        let status = pdf_engine_page_fonts(
            pdf.as_ptr(),
            pdf.len(),
            page,
            &mut raw,
            &mut count,
            message.as_mut_ptr(),
            MESSAGE_SIZE,
        );
        if status != 0 || raw.is_null() {
            let text = CStr::from_ptr(message.as_ptr()).to_string_lossy();
            return Err(EngineError::Invalid(format!("the fonts could not be read: {text}")));
        }
        let fonts = std::slice::from_raw_parts(raw, count)
            .iter()
            .filter(|font| !font.codes.is_null())
            .map(|font| {
                let name = CStr::from_ptr(font.name.as_ptr()).to_bytes().to_vec();
                let codes = std::slice::from_raw_parts(font.codes, font.code_count);
                (name, Font::from_raw(codes, font.vertical != 0))
            })
            .collect();
        pdf_engine_free_fonts(raw, count);
        Ok(fonts)
    }
}
