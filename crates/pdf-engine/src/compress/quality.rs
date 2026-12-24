/// Above the weakest pages of a package that was checked by eye and accepted. Look at the
/// worst areas before lowering it: verification alone does not notice blurred small text.
pub const READABLE_SCORE: f32 = 0.85;
/// Only for a size limit that is missed by far otherwise. Checked by eye as well: small text
/// in scans is softer but legible, and falls apart from 0.6 on.
pub const STRAINED_SCORE: f32 = 0.74;

/// How far scans and photos may go.
#[derive(Debug, Clone, Copy)]
pub struct Quality {
    pub score: f32,
    /// Finer scans are stored at this resolution.
    pub dpi: f32,
}

impl Quality {
    pub const READABLE: Self = Self { score: READABLE_SCORE, dpi: 150.0 };
}

/// A fixed quality for scans and photos. Everything else looks the same in each of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// For documents that are nearly all text: scans and photos get blurry.
    Hyper,
    Small,
    Medium,
}

impl Preset {
    pub fn quality(self) -> Quality {
        match self {
            Self::Hyper => Quality { score: 0.5, dpi: 96.0 },
            Self::Small => Quality::READABLE,
            Self::Medium => Quality { score: 0.95, ..Quality::READABLE },
        }
    }
}
