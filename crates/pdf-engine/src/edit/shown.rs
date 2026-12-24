use std::collections::HashMap;
use std::ops::Range;

use super::content::{Operation, Value};
use super::font::{Code, Font, Letter};
use super::matrix::Matrix;

/// Everything that decides how letters look, apart from their position.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    pub font: Vec<u8>,
    pub size: f64,
    letter_space: f64,
    word_space: f64,
    /// Horizontal stretch, 1 for none.
    pub stretch: f64,
    line_height: f64,
    rise: f64,
    mode: f64,
    /// Fill colour space, fill, stroke colour space, stroke, and transparency.
    colours: [Vec<u8>; 5],
}

impl Style {
    /// How far the pen moves after a letter.
    pub fn advance(&self, code: &Code, letter: &Letter) -> f64 {
        let word_space = if code[..] == *b" " { self.word_space } else { 0.0 };
        (letter.width * self.size + self.letter_space + word_space) * self.stretch
    }

    pub fn looks_like(&self, other: &Self) -> bool {
        let spacing = |style: &Self| Self {
            letter_space: 0.0,
            word_space: 0.0,
            line_height: 0.0,
            ..style.clone()
        };
        spacing(self) == spacing(other)
    }

    fn is_visible(&self) -> bool {
        self.mode != 3.0 && self.mode != 7.0
    }
}

#[derive(Debug, Clone)]
pub struct Glyph {
    pub code: Code,
    pub letter: Letter,
    /// Distance from the start of the instruction, in text units.
    pub x: f64,
    pub advance: f64,
}

/// One instruction that shows text.
#[derive(Debug)]
pub struct Shown {
    pub place: Range<usize>,
    /// What has to stay in front of the text when the instruction is rewritten.
    pub before_text: String,
    pub style: Style,
    /// From text units to the page.
    pub matrix: Matrix,
    pub glyphs: Vec<Glyph>,
    /// How far the instruction moves the pen in total.
    pub advance: f64,
}

#[derive(Clone)]
struct State {
    ctm: Matrix,
    style: Style,
}

struct Reader<'a> {
    fonts: &'a HashMap<Vec<u8>, Font>,
    content: &'a [u8],
    state: State,
    saved: Vec<State>,
    pen: Matrix,
    line_start: Matrix,
    /// For each open marked section, whether it states its own text.
    sections: Vec<bool>,
    found: Vec<Shown>,
}

/// Lists the visible text of a page that can be explained letter by letter.
pub fn shown_text(
    content: &[u8],
    operations: &[Operation<'_>],
    fonts: &HashMap<Vec<u8>, Font>,
    page: Matrix,
) -> Vec<Shown> {
    let style = Style {
        font: Vec::new(),
        size: 0.0,
        letter_space: 0.0,
        word_space: 0.0,
        stretch: 1.0,
        line_height: 0.0,
        rise: 0.0,
        mode: 0.0,
        colours: Default::default(),
    };
    let mut reader = Reader {
        fonts,
        content,
        state: State { ctm: page, style },
        saved: Vec::new(),
        pen: Matrix::IDENTITY,
        line_start: Matrix::IDENTITY,
        sections: Vec::new(),
        found: Vec::new(),
    };
    for operation in operations {
        reader.follow(operation);
    }
    reader.found
}

fn numbers<const N: usize>(values: &[Value]) -> Option<[f64; N]> {
    let last = values.len().checked_sub(N)?;
    let mut found = [0.0; N];
    for (slot, value) in found.iter_mut().zip(&values[last..]) {
        let Value::Number(number) = value else {
            return None;
        };
        *slot = *number;
    }
    Some(found)
}

impl Reader<'_> {
    fn follow(&mut self, operation: &Operation<'_>) {
        match operation.name {
            b"q" => self.saved.push(self.state.clone()),
            b"Q" => self.state = self.saved.pop().unwrap_or_else(|| self.state.clone()),
            b"cm" => {
                if let Some(matrix) = numbers(&operation.values) {
                    self.state.ctm = Matrix(matrix).then(self.state.ctm);
                }
            }
            b"g" | b"rg" | b"k" | b"cs" | b"sc" | b"scn" | b"G" | b"RG" | b"K" | b"CS" | b"SC"
            | b"SCN" | b"gs" => self.note_colour(operation),
            b"BDC" | b"BMC" => {
                let stated = |v: &Value| matches!(v, Value::Dict { replaces_text: true });
                self.sections.push(operation.values.iter().any(stated));
            }
            b"EMC" => {
                self.sections.pop();
            }
            b"Tj" | b"TJ" | b"'" | b"\"" => self.show(operation),
            _ => {
                self.set_style(operation);
                self.move_pen(operation);
            }
        }
    }

    /// Colours are only compared, so the instruction that sets one is enough.
    fn note_colour(&mut self, operation: &Operation<'_>) {
        let colours = &mut self.state.style.colours;
        let slot = match operation.name {
            b"cs" => 0,
            b"g" | b"rg" | b"k" | b"sc" | b"scn" => 1,
            b"CS" => 2,
            b"G" | b"RG" | b"K" | b"SC" | b"SCN" => 3,
            _ => 4,
        };
        colours[slot] = self.content[operation.place.clone()].to_vec();
    }

    fn set_style(&mut self, operation: &Operation<'_>) {
        let style = &mut self.state.style;
        if operation.name == b"Tf" {
            if let [.., Value::Name(font), Value::Number(size)] = &operation.values[..] {
                style.font.clone_from(font);
                style.size = *size;
            }
            return;
        }
        let Some([value]) = numbers(&operation.values) else {
            return;
        };
        match operation.name {
            b"Tc" => style.letter_space = value,
            b"Tw" => style.word_space = value,
            b"Tz" => style.stretch = value / 100.0,
            b"TL" => style.line_height = value,
            b"Ts" => style.rise = value,
            b"Tr" => style.mode = value,
            _ => {}
        }
    }

    fn move_pen(&mut self, operation: &Operation<'_>) {
        match operation.name {
            b"BT" => self.start_line(Matrix::IDENTITY),
            b"Tm" => {
                if let Some(matrix) = numbers(&operation.values) {
                    self.start_line(Matrix(matrix));
                }
            }
            b"Td" | b"TD" => {
                if let Some([x, y]) = numbers(&operation.values) {
                    if operation.name == b"TD" {
                        self.state.style.line_height = -y;
                    }
                    self.start_line(Matrix::moved(x, y).then(self.line_start));
                }
            }
            b"T*" => self.next_line(),
            _ => {}
        }
    }

    fn start_line(&mut self, matrix: Matrix) {
        self.line_start = matrix;
        self.pen = matrix;
    }

    fn next_line(&mut self) {
        let down = Matrix::moved(0.0, -self.state.style.line_height);
        self.start_line(down.then(self.line_start));
    }

    fn show(&mut self, operation: &Operation<'_>) {
        let mut before_text = String::new();
        if operation.name == b"\"" {
            if let [Value::Number(word), Value::Number(letter), _] = operation.values[..] {
                self.state.style.word_space = word;
                self.state.style.letter_space = letter;
                before_text = format!("{word} Tw {letter} Tc ");
            }
        }
        if matches!(operation.name, b"'" | b"\"") {
            self.next_line();
            before_text.push_str("T* ");
        }
        let single;
        let parts = match operation.values.last() {
            Some(Value::Array(parts)) => &parts[..],
            Some(text @ Value::Text(_)) => {
                single = [text.clone()];
                &single
            }
            _ => return,
        };
        let style = &self.state.style;
        let font = self.fonts.get(&style.font).filter(|font| !font.vertical);
        let Some((glyphs, advance)) = font.and_then(|font| lay_out(parts, font, style)) else {
            // The pen position after unreadable text is unknown until it is set again.
            self.pen = Matrix([f64::NAN; 6]);
            return;
        };
        let matrix = Matrix::moved(0.0, style.rise).then(self.pen).then(self.state.ctm);
        let editable = style.is_visible()
            && !self.sections.contains(&true)
            && matrix.inverse().is_some()
            && style.size * style.stretch != 0.0;
        self.pen = Matrix::moved(advance, 0.0).then(self.pen);
        if editable && !glyphs.is_empty() {
            let (place, style) = (operation.place.clone(), style.clone());
            self.found.push(Shown { place, before_text, style, matrix, glyphs, advance });
        }
    }
}

fn lay_out(parts: &[Value], font: &Font, style: &Style) -> Option<(Vec<Glyph>, f64)> {
    let mut x = 0.0;
    let mut glyphs = Vec::new();
    for part in parts {
        match part {
            Value::Number(shift) => x -= shift / 1000.0 * style.size * style.stretch,
            Value::Text(text) => {
                for (code, letter) in font.read(text)? {
                    let advance = style.advance(&code, &letter);
                    glyphs.push(Glyph { code, letter, x, advance });
                    x += advance;
                }
            }
            _ => {}
        }
    }
    Some((glyphs, x))
}
