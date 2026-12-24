/// Limits for pages with re-encoded scans, in 0-255 colour steps.
const MAX_SCAN_RMS: f32 = 10.0;
const MAX_SCAN_SHIFT: f32 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Difference {
    pub rms: f32,
    /// Overall brightness or colour change.
    pub shift: f32,
}

impl Difference {
    const DIFFERENT_SIZE: Self = Self { rms: f32::INFINITY, shift: f32::INFINITY };

    pub fn between(a: &[u8], b: &[u8]) -> Self {
        if a.len() != b.len() || a.is_empty() {
            return Self::DIFFERENT_SIZE;
        }
        if a == b {
            return Self { rms: 0.0, shift: 0.0 };
        }
        let (mut squares, mut sum) = (0_u64, 0_i64);
        for (x, y) in a.iter().zip(b) {
            let delta = i64::from(*x) - i64::from(*y);
            sum += delta;
            squares += (delta * delta) as u64;
        }
        let count = a.len() as f64;
        Self {
            rms: (squares as f64 / count).sqrt() as f32,
            shift: (sum as f64 / count).abs() as f32,
        }
    }

    pub fn is_identical(self) -> bool {
        self.rms == 0.0
    }

    pub fn is_small(self) -> bool {
        self.rms <= MAX_SCAN_RMS && self.shift <= MAX_SCAN_SHIFT
    }

    pub fn max(self, other: Self) -> Self {
        Self { rms: self.rms.max(other.rms), shift: self.shift.max(other.shift) }
    }
}
