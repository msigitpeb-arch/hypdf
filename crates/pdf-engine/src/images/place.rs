use std::io::Cursor;

use image::codecs::jpeg::JpegDecoder;
use image::metadata::Orientation;
use image::ImageDecoder;

use super::{Layout, Paper};
use crate::{EngineError, Result};

const A4: (f32, f32) = (595.276, 841.89);
const LETTER: (f32, f32) = (612.0, 792.0);
/// PDF readers do not have to support larger pages.
const LONGEST_SIDE: f32 = 14400.0;

/// How a stored image is shown: mirrored left to right first, then turned clockwise.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Turn {
    mirrored: bool,
    quarters: i32,
}

impl Turn {
    /// Cameras store photos as the sensor saw them and note how to hold them.
    pub fn of_jpeg(bytes: &[u8]) -> Self {
        let found = JpegDecoder::new(Cursor::new(bytes)).and_then(|mut d| d.orientation());
        let (mirrored, quarters) = match found.unwrap_or(Orientation::NoTransforms) {
            Orientation::NoTransforms => (false, 0),
            Orientation::Rotate90 => (false, 1),
            Orientation::Rotate180 => (false, 2),
            Orientation::Rotate270 => (false, 3),
            Orientation::FlipHorizontal => (true, 0),
            Orientation::Rotate270FlipH => (true, 1),
            Orientation::FlipVertical => (true, 2),
            Orientation::Rotate90FlipH => (true, 3),
        };
        Self { mirrored, quarters }
    }

    pub fn then(self, degrees: i32) -> Self {
        Self { quarters: (self.quarters + degrees / 90).rem_euclid(4), ..self }
    }

    /// The matrix that draws an image into a box, as in a `cm` instruction.
    fn matrix(self, [x, y, w, h]: [f32; 4]) -> [f32; 6] {
        let [a, b, c, d, e, f] = match self.quarters {
            0 => [w, 0.0, 0.0, h, x, y],
            1 => [0.0, -h, w, 0.0, x, y + h],
            2 => [-w, 0.0, 0.0, -h, x + w, y + h],
            _ => [0.0, h, -w, 0.0, x + w, y],
        };
        if self.mirrored {
            [-a, -b, c, d, e + a, f + b]
        } else {
            [a, b, c, d, e, f]
        }
    }
}

/// The page size, and the matrix that centres the image inside the margins.
pub fn place(size: (f32, f32), turn: Turn, layout: Layout) -> Result<((f32, f32), [f32; 6])> {
    let (wide, tall) = if turn.quarters % 2 == 0 { size } else { (size.1, size.0) };
    let around = layout.margin.max(0.0) * 2.0;
    let upright = |(w, h): (f32, f32)| if wide > tall { (h, w) } else { (w, h) };
    let page = match layout.paper {
        Paper::Image => {
            let scale = ((LONGEST_SIDE - around) / wide.max(tall)).min(1.0);
            (wide * scale + around, tall * scale + around)
        }
        Paper::A4 => upright(A4),
        Paper::Letter => upright(LETTER),
    };
    let scale = ((page.0 - around) / wide).min((page.1 - around) / tall);
    if !scale.is_finite() || scale <= 0.0 {
        return Err(EngineError::Invalid("the margins leave no room for the image".into()));
    }
    let (w, h) = (wide * scale, tall * scale);
    Ok((page, turn.matrix([(page.0 - w) / 2.0, (page.1 - h) / 2.0, w, h])))
}
