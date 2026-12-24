use libdeflater::{CompressionLvl, Compressor, Crc};

use crate::{EngineError, Result};

const LOCAL_HEADER: u32 = 0x0403_4b50;
const DIRECTORY_ENTRY: u32 = 0x0201_4b50;
const DIRECTORY_END: u32 = 0x0605_4b50;
/// 1 January 1980, the earliest date a zip can hold: equal input gives an equal zip.
const DOS_DATE: u16 = 0x0021;
const VERSION: u16 = 20;
const UTF8_NAMES: u16 = 1 << 11;
const DEFLATE: u16 = 8;

/// A zip with one file. Written here because libdeflate packs tighter than zip libraries.
pub fn zip_bytes(file_name: &str, contents: &[u8]) -> Result<Vec<u8>> {
    let packed = deflate(contents)?;
    let mut entry = Vec::new();
    for value in [VERSION, UTF8_NAMES, DEFLATE, 0, DOS_DATE] {
        entry.extend(value.to_le_bytes());
    }
    let mut crc = Crc::new();
    crc.update(contents);
    for value in [crc.sum(), size(packed.len())?, size(contents.len())?] {
        entry.extend(value.to_le_bytes());
    }
    let name_size = u16::try_from(file_name.len()).map_err(|_| too_large())?;
    entry.extend(name_size.to_le_bytes());
    entry.extend([0; 2]);

    let mut zip = LOCAL_HEADER.to_le_bytes().to_vec();
    zip.extend(&entry);
    zip.extend(file_name.as_bytes());
    zip.extend(&packed);
    let directory = size(zip.len())?;
    zip.extend(DIRECTORY_ENTRY.to_le_bytes());
    zip.extend(VERSION.to_le_bytes());
    zip.extend(&entry);
    // Comment size, disk number, attributes and the offset of the local header are all zero.
    zip.extend([0; 14]);
    zip.extend(file_name.as_bytes());
    let directory_size = size(zip.len())? - directory;
    zip.extend(DIRECTORY_END.to_le_bytes());
    zip.extend([0, 0, 0, 0, 1, 0, 1, 0]);
    zip.extend(directory_size.to_le_bytes());
    zip.extend(directory.to_le_bytes());
    zip.extend([0; 2]);
    Ok(zip)
}

fn deflate(contents: &[u8]) -> Result<Vec<u8>> {
    let mut compressor = Compressor::new(CompressionLvl::best());
    let mut packed = vec![0; compressor.deflate_compress_bound(contents.len())];
    let length = compressor
        .deflate_compress(contents, &mut packed)
        .map_err(|e| EngineError::Codec(format!("zip compression failed: {e}")))?;
    packed.truncate(length);
    Ok(packed)
}

fn size(bytes: usize) -> Result<u32> {
    u32::try_from(bytes).map_err(|_| too_large())
}

fn too_large() -> EngineError {
    EngineError::Codec("the file is too large for a zip".into())
}
