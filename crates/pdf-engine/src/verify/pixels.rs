use std::ops::Range;

use crate::edit::{Area, EditedPage};

/// Limits for pages with re-encoded scans, in 0-255 colour steps.
#[derive(Debug, Clone, Copy)]
pub struct Allowance {
    rms: f32,
    shift: f32,
}

impl Allowance {
    pub const READABLE: Self = Self { rms: 10.0, shift: 1.5 };
    pub const BLURRY: Self = Self { rms: 30.0, shift: 4.0 };
}

/// A see-through mark makes a renderer blend the whole page, which can round every colour.
pub const BLEND_ROUNDING: u8 = 1;

/// Paints over the edited parts of a drawn page, so that comparing it leaves them out.
pub fn blank(pixels: &mut [u8], width: usize, height: usize, edited: &EditedPage, scale: f32) {
    for area in edited.text.iter().chain(&edited.marks) {
        for row in rows(pixels.len(), (width, height), area, scale) {
            pixels[row].fill(0);
        }
    }
}

/// Whether an area of a drawn page has one colour, so that nothing is there.
pub fn is_plain(pixels: &[u8], size: (usize, usize), area: &Area, scale: f32) -> bool {
    let pixel = pixels.len() / (size.0 * size.1).max(1);
    let mut colours = rows(pixels.len(), size, area, scale)
        .flat_map(|row| pixels[row].chunks_exact(pixel.max(1)));
    let first = colours.next();
    colours.all(|colour| Some(colour) == first)
}

/// Where the lines of an area are in the pixels of a page.
fn rows(
    length: usize,
    (width, height): (usize, usize),
    area: &Area,
    scale: f32,
) -> impl Iterator<Item = Range<usize>> {
    let row = length / height.max(1);
    let pixel = row / width.max(1);
    let places = |from: f32, to: f32, most: usize| {
        let (first, last) = ((from * scale).floor(), (to * scale).ceil());
        (first.max(0.0) as usize).min(most)..(last.max(0.0) as usize).min(most)
    };
    let columns = places(area.left, area.right, width);
    places(area.top, area.bottom, height)
        .map(move |y| y * row + columns.start * pixel..y * row + columns.end * pixel)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Difference {
    pub rms: f32,
    /// Overall brightness or colour change.
    pub shift: f32,
}

impl Difference {
    const DIFFERENT_SIZE: Self = Self { rms: f32::INFINITY, shift: f32::INFINITY };

    /// Compares what is left of two drawings of an edited page after `blank`.
    pub fn outside_edits(a: &[u8], b: &[u8], rounding: u8) -> Self {
        let is_rounding = |(x, y): (&u8, &u8)| x.abs_diff(*y) <= rounding;
        if a.len() == b.len() && a.iter().zip(b).all(is_rounding) {
            return Self { rms: 0.0, shift: 0.0 };
        }
        Self::between(a, b)
    }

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

    pub fn is_within(self, most: Allowance) -> bool {
        self.rms <= most.rms && self.shift <= most.shift
    }

    pub fn max(self, other: Self) -> Self {
        Self { rms: self.rms.max(other.rms), shift: self.shift.max(other.shift) }
    }
}

#[cfg(test)]
mod tests {
    use super::Difference;

    #[test]
    fn only_rounding_is_ignored_around_edits() {
        let page = [100, 100, 100, 255];
        assert!(Difference::outside_edits(&page, &[101, 99, 100, 255], 1).is_identical());
        assert!(!Difference::outside_edits(&page, &[102, 100, 100, 255], 1).is_identical());
        assert!(!Difference::between(&page, &[101, 100, 100, 255]).is_identical());
    }
}
