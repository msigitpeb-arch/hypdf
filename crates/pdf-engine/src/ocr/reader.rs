use std::ffi::{c_char, c_int, c_uchar, c_void, CStr};
use std::ptr::NonNull;

use crate::{EngineError, Result};

/// Must match `ocr_model` in ocr.cpp.
#[repr(C)]
struct Model {
    name: *const c_char,
    data: *const c_uchar,
    size: usize,
}

/// Must match `ocr_word` in ocr.cpp.
#[repr(C)]
struct RawWord {
    text: *const c_char,
    confidence: f32,
    ends: [c_int; 4],
    height: f32,
}

extern "C" {
    fn pdf_engine_ocr_open(models: *const Model, count: usize) -> *mut c_void;
    fn pdf_engine_ocr_close(reader: *mut c_void);
    fn pdf_engine_ocr_read(
        reader: *mut c_void,
        pixels: *const c_uchar,
        width: c_int,
        height: c_int,
        dpi: c_int,
        should_stop: extern "C" fn(*mut c_void) -> bool,
        handler: extern "C" fn(*mut c_void, *const RawWord),
        context: *mut c_void,
    ) -> c_int;
}

const DONE: c_int = 0;
const STOPPED: c_int = 2;

static INDONESIAN: &[u8] = include_bytes!("../../models/ind.traineddata");
static ENGLISH: &[u8] = include_bytes!("../../models/eng.traineddata");

/// A word in a picture. Positions are in pixels from the top left.
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub text: String,
    /// Up to 100.
    pub confidence: f32,
    /// Where its baseline starts and ends, in reading direction.
    pub start: (f64, f64),
    pub end: (f64, f64),
    /// From the lowest to the highest letters of its line.
    pub height: f64,
}

/// Rows of grey pixels, one byte each.
pub struct Picture {
    pub pixels: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub dpi: f32,
}

/// Tesseract with its Indonesian and English models. Stays on the thread that made it.
pub struct Reader(NonNull<c_void>);

impl Reader {
    pub fn new() -> Result<Self> {
        let models = [(c"ind", INDONESIAN), (c"eng", ENGLISH)].map(|(name, data)| Model {
            name: name.as_ptr(),
            data: data.as_ptr(),
            size: data.len(),
        });
        // SAFETY: the models are static, and the list is only read during the call.
        let reader = unsafe { pdf_engine_ocr_open(models.as_ptr(), models.len()) };
        NonNull::new(reader)
            .map(Self)
            .ok_or_else(|| EngineError::Codec("text recognition could not start".into()))
    }

    /// Returns nothing if `should_stop` said so before the end.
    pub fn read(
        &mut self,
        picture: &Picture,
        should_stop: &dyn Fn() -> bool,
    ) -> Result<Option<Vec<Word>>> {
        let Picture { pixels, width, height, dpi } = picture;
        if pixels.len() != width * height {
            return Err(EngineError::Codec("the page picture is incomplete".into()));
        }
        let side = |value: usize| {
            c_int::try_from(value).map_err(|_| EngineError::Codec("the page is too large".into()))
        };
        let mut reading = Reading { words: Vec::new(), should_stop };
        // SAFETY: the pixels have the promised size, and both functions get the `Reading` they
        // expect, which outlives the call.
        let status = unsafe {
            pdf_engine_ocr_read(
                self.0.as_ptr(),
                pixels.as_ptr(),
                side(*width)?,
                side(*height)?,
                *dpi as c_int,
                is_over,
                collect,
                (&raw mut reading).cast(),
            )
        };
        match status {
            DONE => Ok(Some(reading.words)),
            STOPPED => Ok(None),
            _ => Err(EngineError::Codec("text recognition failed".into())),
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        // SAFETY: the reader came from `pdf_engine_ocr_open` and is closed once.
        unsafe { pdf_engine_ocr_close(self.0.as_ptr()) }
    }
}

struct Reading<'a> {
    words: Vec<Word>,
    should_stop: &'a dyn Fn() -> bool,
}

extern "C" fn is_over(reading: *mut c_void) -> bool {
    // SAFETY: `Reader::read` passes its reading.
    let reading = unsafe { &*reading.cast::<Reading>() };
    (reading.should_stop)()
}

extern "C" fn collect(reading: *mut c_void, word: *const RawWord) {
    // SAFETY: `Reader::read` passes its reading, and the word is valid during the call.
    let (reading, word) = unsafe { (&mut *reading.cast::<Reading>(), &*word) };
    // SAFETY: the text is NUL-terminated.
    let text = unsafe { CStr::from_ptr(word.text) }.to_string_lossy().trim().to_owned();
    let [x0, y0, x1, y1] = word.ends.map(f64::from);
    reading.words.push(Word {
        text,
        confidence: word.confidence,
        start: (x0, y0),
        end: (x1, y1),
        height: word.height.into(),
    });
}
