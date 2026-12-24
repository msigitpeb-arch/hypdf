use std::ops::Range;

use super::font::Font;
use super::matrix::Matrix;
use super::shown::{Glyph, Shown, Style};
use crate::{EngineError, Result};

/// Gaps and distances relative to the font size.
const SPACE_GAP: f64 = 0.2;
const TYPED_SPACE: f64 = 0.25;
/// A wider gap separates columns: text after it stays where it is.
const COLUMN_GAP: f64 = 1.0;
const OVERLAP: f64 = -0.3;
const SAME_BASELINE: f64 = 0.02;
/// In thousandths of the font size.
const SMALLEST_SHIFT: f64 = 0.001;
const TOP: f64 = 0.95;
const BOTTOM: f64 = -0.25;

/// Neighbouring letters that look alike, in reading order: what the user edits as one text.
pub struct Line {
    /// Indexes into the list of shown text.
    shown: Vec<usize>,
    units: Vec<Unit>,
    pub size: f64,
    /// From text units to the page.
    pub matrix: Matrix,
}

/// A letter, or a gap that looks like a space.
#[derive(Clone)]
struct Unit {
    /// Position in `Line::shown`.
    owner: usize,
    glyph: Option<Glyph>,
    /// Distance from the start of the line.
    x: f64,
    advance: f64,
}

impl Unit {
    fn text(&self) -> &str {
        self.glyph.as_ref().map_or(" ", |glyph| &glyph.letter.text)
    }

    fn end(&self) -> f64 {
        self.x + self.advance
    }
}

/// Which edge of the text stays in place when its width changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Anchor {
    #[default]
    Left,
    Centre,
    Right,
}

impl Anchor {
    fn share_before(self) -> f64 {
        match self {
            Self::Left => 0.0,
            Self::Centre => 0.5,
            Self::Right => 1.0,
        }
    }
}

/// New text for the instructions of a line, by index into the list of shown text.
pub struct Rewritten {
    pub instructions: Vec<(usize, String)>,
    /// Start and end of the line afterwards, in text units.
    pub extent: (f64, f64),
}

pub fn lines(shown: &[Shown]) -> Vec<Line> {
    let mut found: Vec<Line> = Vec::new();
    for (index, text) in shown.iter().enumerate() {
        let start = found.last().and_then(|line| line.offset_of(shown, text));
        match (start, found.last_mut()) {
            (Some(start), Some(line)) => line.append(index, text, start),
            _ => {
                let mut line = Line {
                    shown: Vec::new(),
                    units: Vec::new(),
                    size: text.style.size,
                    matrix: text.matrix,
                };
                line.append(index, text, 0.0);
                found.push(line);
            }
        }
    }
    found.retain(|line| line.units.iter().any(|unit| !unit.text().trim().is_empty()));
    found
}

impl Line {
    pub fn text(&self) -> String {
        self.units.iter().map(Unit::text).collect()
    }

    /// The name the page uses for the font of this line.
    pub fn font<'a>(&self, shown: &'a [Shown]) -> Option<&'a Vec<u8>> {
        self.shown.first().map(|index| &shown[*index].style.font)
    }

    pub fn extent(&self) -> (f64, f64) {
        extent(&self.units)
    }

    /// Corners around the given part of the line: top left, top right, bottom left, bottom
    /// right as the text reads.
    pub fn corners(&self, (start, end): (f64, f64)) -> [(f64, f64); 4] {
        let (top, bottom) = (TOP * self.size, BOTTOM * self.size);
        [(start, top), (end, top), (start, bottom), (end, bottom)]
            .map(|(x, y)| self.matrix.apply(x, y))
    }

    fn offset_of(&self, shown: &[Shown], text: &Shown) -> Option<f64> {
        let last = &shown[*self.shown.last()?];
        if !last.style.looks_like(&text.style) || last.matrix.0[..4] != text.matrix.0[..4] {
            return None;
        }
        let (x, y) = self.matrix.inverse()?.apply(text.matrix.0[4], text.matrix.0[5]);
        let unit = (self.size * last.style.stretch).abs();
        let first_letter = x + text.glyphs.first()?.x;
        let gap = (first_letter - self.extent().1) * self.size.signum() / unit;
        let follows = (OVERLAP..COLUMN_GAP).contains(&gap);
        (follows && y.abs() <= SAME_BASELINE * self.size.abs()).then_some(x)
    }

    fn append(&mut self, index: usize, text: &Shown, start: f64) {
        let owner = self.shown.len();
        self.shown.push(index);
        for glyph in &text.glyphs {
            let x = start + glyph.x;
            self.add_gap(owner, x, text);
            let advance = glyph.advance;
            self.units.push(Unit { owner, glyph: Some(glyph.clone()), x, advance });
        }
    }

    fn add_gap(&mut self, owner: usize, x: f64, text: &Shown) {
        let Some(last) = self.units.last() else {
            return;
        };
        let gap = x - last.end();
        let is_wide = gap / (self.size * text.style.stretch) > SPACE_GAP;
        if is_wide && last.text() != " " {
            self.units.push(Unit { owner, glyph: None, x: last.end(), advance: gap });
        }
    }

    pub fn rewrite(
        &self,
        shown: &[Shown],
        font: &Font,
        text: &str,
        anchor: Anchor,
    ) -> Result<Rewritten> {
        let (before, after) = self.unchanged(text);
        let length = |units: &[Unit]| units.iter().map(|unit| unit.text().len()).sum::<usize>();
        let (kept, following) = (&self.units[..before], &self.units[after..]);
        let typed = &text[length(kept)..text.len() - length(following)];
        let owner = kept.last().or(following.first()).map_or(0, |unit| unit.owner);
        let start = self.units.get(before).map_or(self.extent().1, |unit| unit.x);
        let old_end = if after > before { self.units[after - 1].end() } else { start };
        let style = &shown[self.shown[owner]].style;

        let mut units = kept.to_vec();
        let mut x = start;
        for (glyph, advance) in self.write(font, typed, style)? {
            units.push(Unit { owner, glyph, x, advance });
            x += advance;
        }
        let end = units.len();
        units.extend_from_slice(following);
        self.make_room(&mut units, before..end, x - old_end, anchor);
        Ok(Rewritten { instructions: self.write_all(shown, &units), extent: extent(&units) })
    }

    /// Moves the text around the new part, up to the next column on either side.
    fn make_room(&self, units: &mut [Unit], new: Range<usize>, growth: f64, anchor: Anchor) {
        let column = COLUMN_GAP * self.size.abs();
        let is_column_gap = |u: &Unit| u.text().trim().is_empty() && u.advance.abs() > column;
        let back = growth * anchor.share_before();
        let first = units[..new.start].iter().rposition(is_column_gap).map_or(0, |i| i + 1);
        let last = units[new.end..].iter().position(is_column_gap);
        let last = last.map_or(units.len(), |i| new.end + i);
        for unit in &mut units[first..new.end] {
            unit.x -= back;
        }
        for unit in &mut units[new.end..last] {
            unit.x += growth - back;
        }
    }

    /// How many units at the start stay, and where the units that stay at the end begin.
    fn unchanged(&self, text: &str) -> (usize, usize) {
        let mut rest = text;
        let mut before = 0;
        while let Some(shorter) =
            self.units.get(before).and_then(|unit| rest.strip_prefix(unit.text()))
        {
            rest = shorter;
            before += 1;
        }
        let mut after = self.units.len();
        while after > before {
            let Some(shorter) = rest.strip_suffix(self.units[after - 1].text()) else {
                break;
            };
            rest = shorter;
            after -= 1;
        }
        (before, after)
    }

    fn write(&self, font: &Font, typed: &str, style: &Style) -> Result<Vec<(Option<Glyph>, f64)>> {
        let mut written = Vec::new();
        let mut missing = String::new();
        for letter in typed.chars() {
            let on_line = self.units.iter().filter_map(|unit| unit.glyph.as_ref());
            let same = on_line
                .map(|glyph| (&glyph.code, &glyph.letter))
                .find(|(_, known)| known.text.chars().eq([letter]));
            match same.or_else(|| font.code_for(letter)) {
                Some((code, letter)) => {
                    let advance = style.advance(code, letter);
                    let (code, letter) = (code.clone(), letter.clone());
                    written.push((Some(Glyph { code, letter, x: 0.0, advance }), advance));
                }
                None if letter == ' ' => written.push((None, TYPED_SPACE * self.size)),
                None if missing.contains(letter) => {}
                None => missing.push(letter),
            }
        }
        if missing.is_empty() {
            Ok(written)
        } else {
            Err(EngineError::MissingLetters(missing))
        }
    }

    fn write_all(&self, shown: &[Shown], units: &[Unit]) -> Vec<(usize, String)> {
        let origin = |text: &Shown| {
            let inverse = self.matrix.inverse().unwrap_or(Matrix::IDENTITY);
            inverse.apply(text.matrix.0[4], text.matrix.0[5]).0
        };
        let of = |units: &[Unit], owner: usize| -> Vec<Unit> {
            units.iter().filter(|u| u.owner == owner && u.glyph.is_some()).cloned().collect()
        };
        let mut instructions = Vec::new();
        for (owner, index) in self.shown.iter().enumerate() {
            let (old, new) = (of(&self.units, owner), of(units, owner));
            let same = |(a, b): (&Unit, &Unit)| a.x == b.x && a.text() == b.text();
            if old.len() != new.len() || !old.iter().zip(&new).all(same) {
                let text = &shown[*index];
                instructions.push((*index, instruction(text, origin(text), &new)));
            }
        }
        instructions
    }
}

fn extent(units: &[Unit]) -> (f64, f64) {
    let visible = || units.iter().filter(|unit| unit.glyph.is_some());
    (visible().next().map_or(0.0, |unit| unit.x), visible().next_back().map_or(0.0, Unit::end))
}

/// Shows the letters at their positions and leaves the pen where the original left it, so
/// that everything after this instruction stays in place.
fn instruction(text: &Shown, origin: f64, units: &[Unit]) -> String {
    let unit = text.style.size * text.style.stretch / 1000.0;
    let mut parts = String::new();
    let mut pen = 0.0;
    let move_to = |parts: &mut String, x: f64, pen: f64| {
        let shift = (pen - x) / unit;
        if shift.abs() >= SMALLEST_SHIFT {
            parts.push_str(&format!("{shift:.3} "));
        }
    };
    for placed in units {
        let Some(glyph) = &placed.glyph else {
            continue;
        };
        let x = placed.x - origin;
        move_to(&mut parts, x, pen);
        let code: String = glyph.code.iter().map(|byte| format!("{byte:02X}")).collect();
        parts.push_str(&format!("<{code}>"));
        pen = x + placed.advance;
    }
    move_to(&mut parts, text.advance, pen);
    format!("{}[{}]TJ", text.before_text, parts.replace("><", ""))
}
