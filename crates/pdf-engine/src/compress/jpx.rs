use image::DynamicImage;
use mupdf::pdf::PdfObject;
use mupdf::Buffer;
use openjp2::{EncodeParameters, Image};

use crate::{EngineError, Result};

const MAX_RESOLUTIONS: u32 = 6;

pub fn encode(pixels: &DynamicImage, psnr: f32) -> Result<Vec<u8>> {
    let mut params = parameters(pixels).irreversible(true);
    let raw = params.low_level();
    raw.cp_fixed_quality = 1;
    raw.tcp_numlayers = 1;
    raw.tcp_distoratio[0] = psnr;
    finish(pixels, params)
}

/// Reversible: decoding gives back exactly the same samples.
pub fn encode_lossless(pixels: &DynamicImage) -> Result<Vec<u8>> {
    finish(pixels, parameters(pixels))
}

/// Replaces the data of an image object, keeping its colour space and mask.
pub fn store(object: &mut PdfObject, data: &[u8]) -> Result<()> {
    object.write_raw_stream_buffer(&Buffer::from_bytes(data)?)?;
    object.dict_put("Filter", PdfObject::new_name("JPXDecode")?)?;
    object.dict_delete("DecodeParms")?;
    Ok(())
}

fn parameters(pixels: &DynamicImage) -> EncodeParameters {
    let smallest = pixels.width().min(pixels.height()).max(1);
    let mut params =
        EncodeParameters::new().num_resolutions(MAX_RESOLUTIONS.min(smallest.ilog2() + 1));
    params.low_level().tcp_mct = i8::from(pixels.color().has_color()) as _;
    params
}

fn finish(pixels: &DynamicImage, params: EncodeParameters) -> Result<Vec<u8>> {
    Image::from_dynamic_image(pixels)
        .encode_jp2(params)
        .map_err(|e| EngineError::Codec(e.to_string()))
}

pub fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    let codec = |e: openjp2::Error| EngineError::Codec(e.to_string());
    let image = Image::from_bytes(bytes).map_err(codec)?;
    DynamicImage::try_from(&image).map_err(codec)
}
