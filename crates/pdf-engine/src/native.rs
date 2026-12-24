use std::ffi::{c_char, c_int, c_uchar, CStr};

use crate::{xref_stream, EngineError, Result};

const MESSAGE_SIZE: usize = 256;

extern "C" {
    fn pdf_engine_rewrite(
        data: *const c_uchar,
        size: usize,
        subset_fonts: c_int,
        compress: c_int,
        out: *mut *mut c_uchar,
        out_size: *mut usize,
        message: *mut c_char,
        message_size: usize,
    ) -> c_int;
    fn pdf_engine_free(data: *mut c_uchar);
}

/// Removes glyphs no page uses from embedded fonts. Glyphs in use keep their shape.
pub fn subset_fonts(pdf: &[u8]) -> Result<Vec<u8>> {
    rewrite(pdf, true, false)
}

/// Packs small objects together, which saves far more than compressing them one by one.
pub fn pack_objects(pdf: &[u8], compress: bool) -> Result<Vec<u8>> {
    Ok(xref_stream::pack(rewrite(pdf, false, compress)?))
}

fn rewrite(pdf: &[u8], subset_fonts: bool, compress: bool) -> Result<Vec<u8>> {
    let mut out = std::ptr::null_mut();
    let mut size = 0;
    let mut message: [c_char; MESSAGE_SIZE] = [0; MESSAGE_SIZE];
    // SAFETY: the input outlives the call, the message buffer is zeroed and stays
    // NUL-terminated, and `out` is only read after success reported its real size.
    unsafe {
        let status = pdf_engine_rewrite(
            pdf.as_ptr(),
            pdf.len(),
            c_int::from(subset_fonts),
            c_int::from(compress),
            &mut out,
            &mut size,
            message.as_mut_ptr(),
            MESSAGE_SIZE,
        );
        if status != 0 || out.is_null() {
            let text = CStr::from_ptr(message.as_ptr()).to_string_lossy();
            return Err(EngineError::Codec(format!("rewriting the PDF failed: {text}")));
        }
        let bytes = std::slice::from_raw_parts(out, size).to_vec();
        pdf_engine_free(out);
        Ok(bytes)
    }
}
