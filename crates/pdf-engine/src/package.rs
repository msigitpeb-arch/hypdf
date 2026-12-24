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

/// A zip with one file.
pub fn zip_bytes(file_name: &str, contents: &[u8]) -> Result<Vec<u8>> {
    let mut zip = Zip::default();
    zip.add(file_name, contents)?;
    zip.finish()
}

/// Written here because libdeflate packs tighter than zip libraries.
#[derive(Default)]
pub struct Zip {
    files: Vec<u8>,
    directory: Vec<u8>,
    count: u16,
}

impl Zip {
    /// Names must differ from each other.
    pub fn add(&mut self, file_name: &str, contents: &[u8]) -> Result<()> {
        let packed = deflate(contents)?;
        let offset = size(self.files.len())?;
        self.count = self.count.checked_add(1).ok_or_else(too_large)?;
        let entry = entry(file_name, contents, packed.len())?;
        self.files.extend(LOCAL_HEADER.to_le_bytes());
        self.files.extend(&entry);
        self.files.extend(file_name.as_bytes());
        self.files.extend(&packed);
        self.directory.extend(DIRECTORY_ENTRY.to_le_bytes());
        self.directory.extend(VERSION.to_le_bytes());
        self.directory.extend(&entry);
        // Comment size, disk number and attributes.
        self.directory.extend([0; 10]);
        self.directory.extend(offset.to_le_bytes());
        self.directory.extend(file_name.as_bytes());
        Ok(())
    }

    pub fn finish(self) -> Result<Vec<u8>> {
        let start = size(self.files.len())?;
        let length = size(self.directory.len())?;
        let mut zip = self.files;
        zip.extend(self.directory);
        zip.extend(DIRECTORY_END.to_le_bytes());
        zip.extend([0; 4]);
        zip.extend(self.count.to_le_bytes());
        zip.extend(self.count.to_le_bytes());
        zip.extend(length.to_le_bytes());
        zip.extend(start.to_le_bytes());
        zip.extend([0; 2]);
        Ok(zip)
    }
}

/// The fields that the local header and the directory share.
fn entry(file_name: &str, contents: &[u8], packed: usize) -> Result<Vec<u8>> {
    let mut entry = Vec::new();
    for value in [VERSION, UTF8_NAMES, DEFLATE, 0, DOS_DATE] {
        entry.extend(value.to_le_bytes());
    }
    let mut crc = Crc::new();
    crc.update(contents);
    for value in [crc.sum(), size(packed)?, size(contents.len())?] {
        entry.extend(value.to_le_bytes());
    }
    let name_size = u16::try_from(file_name.len()).map_err(|_| too_large())?;
    entry.extend(name_size.to_le_bytes());
    entry.extend([0; 2]);
    Ok(entry)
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
