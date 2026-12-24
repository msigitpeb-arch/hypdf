use libdeflater::{CompressionLvl, Compressor};

pub fn deflate(plain: &[u8]) -> Option<Vec<u8>> {
    let mut compressor = Compressor::new(CompressionLvl::best());
    let mut out = vec![0; compressor.zlib_compress_bound(plain.len())];
    let written = compressor.zlib_compress(plain, &mut out).ok()?;
    out.truncate(written);
    Some(out)
}
