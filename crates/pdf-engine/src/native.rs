use std::ffi::{c_char, c_int, c_uchar, CStr};

use crate::protect::Secrets;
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
    fn pdf_engine_protect(
        data: *const c_uchar,
        size: usize,
        password: *const c_char,
        secrets: *const Secrets,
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

/// Encrypts a PDF that has no password yet.
pub fn protect(pdf: &[u8], password: &CStr, secrets: &Secrets) -> Result<Vec<u8>> {
    // SAFETY: `call` keeps the rest of the contract; the password is NUL-terminated and, like
    // the secrets, only read during the call.
    let locked = call("locking the PDF", |out, size, message| unsafe {
        let (data, password) = (pdf.as_ptr(), password.as_ptr());
        pdf_engine_protect(data, pdf.len(), password, secrets, out, size, message, MESSAGE_SIZE)
    })?;
    Ok(xref_stream::pack(locked))
}

fn rewrite(pdf: &[u8], subset_fonts: bool, compress: bool) -> Result<Vec<u8>> {
    // SAFETY: `call` keeps the contract, and the input is only read during the call.
    call("rewriting the PDF", |out, size, message| unsafe {
        let (subset, compress) = (c_int::from(subset_fonts), c_int::from(compress));
        pdf_engine_rewrite(
            pdf.as_ptr(),
            pdf.len(),
            subset,
            compress,
            out,
            size,
            message,
            MESSAGE_SIZE,
        )
    })
}

/// Runs a job written in C that hands back a buffer of its own or a message.
fn call(
    what: &str,
    job: impl FnOnce(*mut *mut c_uchar, *mut usize, *mut c_char) -> c_int,
) -> Result<Vec<u8>> {
    let mut out = std::ptr::null_mut();
    let mut size = 0;
    let mut message: [c_char; MESSAGE_SIZE] = [0; MESSAGE_SIZE];
    let status = job(&mut out, &mut size, message.as_mut_ptr());
    // SAFETY: the message buffer is zeroed and stays NUL-terminated, and `out` is only read
    // after success reported its real size.
    unsafe {
        if status != 0 || out.is_null() {
            let text = CStr::from_ptr(message.as_ptr()).to_string_lossy();
            return Err(EngineError::Codec(format!("{what} failed: {text}")));
        }
        let bytes = std::slice::from_raw_parts(out, size).to_vec();
        pdf_engine_free(out);
        Ok(bytes)
    }
}
