use std::io::Read;

use flate2::read::ZlibDecoder;

use crate::flate::deflate;

const FLATE: &str = "/Filter/FlateDecode";
const UP: u8 = 2;

/// Stores the object index as differences between rows, which are nearly all equal.
/// MuPDF writes it plainly; a layout this does not recognise is returned unchanged.
pub fn pack(pdf: Vec<u8>) -> Vec<u8> {
    repacked(&pdf).unwrap_or(pdf)
}

/// The index is the last object, so nothing after it moves.
fn repacked(pdf: &[u8]) -> Option<Vec<u8>> {
    let tail = rfind(pdf, b"startxref")?;
    let trailer = std::str::from_utf8(&pdf[tail..]).ok()?;
    let start: usize = trailer.split_ascii_whitespace().nth(1)?.parse().ok()?;
    let object = pdf.get(start..tail)?;
    let marker = b"stream\n";
    let head = object.windows(marker.len()).position(|w| w == marker)?;
    let dict = std::str::from_utf8(&object[..head]).ok()?;
    if !dict.contains("/Type/XRef") || dict.contains("/DecodeParms") {
        return None;
    }
    let length_text = number_after(dict, "/Length ")?;
    let length: usize = length_text.parse().ok()?;
    let stored = object[head + marker.len()..].get(..length)?;
    let rows = if dict.contains(FLATE) { inflate(stored)? } else { stored.to_vec() };
    let columns = row_width(dict)?;
    let packed = deflate(&differences(&rows, columns)?)?;
    let parms =
        format!("/Length {}{FLATE}/DecodeParms<</Predictor 12/Columns {columns}>>", packed.len());
    if packed.len() + parms.len() >= deflate(&rows)?.len() {
        return None;
    }
    let dict = dict.replace(FLATE, "").replace(&format!("/Length {length_text}"), &parms);
    let parts: [&[u8]; 6] =
        [&pdf[..start], dict.as_bytes(), marker, &packed, b"\nendstream\nendobj\n\n", &pdf[tail..]];
    Some(parts.concat())
}

fn rfind(data: &[u8], word: &[u8]) -> Option<usize> {
    data.windows(word.len()).rposition(|w| w == word)
}

fn number_after<'a>(dict: &'a str, key: &str) -> Option<&'a str> {
    let rest = &dict[dict.find(key)? + key.len()..];
    let end = rest.find(|c: char| !c.is_ascii_digit())?;
    Some(&rest[..end])
}

fn row_width(dict: &str) -> Option<usize> {
    let rest = &dict[dict.find("/W[")? + 3..];
    let fields = rest[..rest.find(']')?].split_ascii_whitespace();
    let width = fields.map(|f| f.parse::<usize>().ok()).sum::<Option<usize>>()?;
    (width > 0).then_some(width)
}

fn differences(rows: &[u8], columns: usize) -> Option<Vec<u8>> {
    if rows.is_empty() || !rows.len().is_multiple_of(columns) {
        return None;
    }
    let mut out = Vec::with_capacity(rows.len() + rows.len() / columns);
    let mut above = vec![0; columns];
    for row in rows.chunks_exact(columns) {
        out.push(UP);
        out.extend(row.iter().zip(&above).map(|(byte, up)| byte.wrapping_sub(*up)));
        above.copy_from_slice(row);
    }
    Some(out)
}

fn inflate(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    ZlibDecoder::new(data).read_to_end(&mut out).ok()?;
    Some(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn unknown_layouts_stay_unchanged() {
        for data in [&b"no index"[..], b"xref\n0 1\nstartxref\n0\n%%EOF\n", b"startxref\n999\n"] {
            assert_eq!(pack(data.to_vec()), data);
        }
    }

    #[test]
    fn index_reads_back_and_shrinks() {
        let rows: Vec<u8> = (0..200u8).flat_map(|n| [2, 0, 7, n]).collect();
        let dict = "1 0 obj\n<</Type/XRef/W[1 2 1]/Index[0 200]/Length 800>>\n";
        let mut pdf = [dict.as_bytes(), b"stream\n", &rows].concat();
        pdf.extend_from_slice(b"\nendstream\nendobj\n\nstartxref\n0\n%%EOF\n");
        let packed = pack(pdf.clone());
        assert!(packed.len() < pdf.len() / 2);
        let body = rfind(&packed, b"stream\n").unwrap();
        let start = packed[..body].windows(7).position(|w| w == b"stream\n").unwrap() + 7;
        assert_eq!(inflate(&packed[start..]).unwrap(), differences(&rows, 4).unwrap());
    }
}
