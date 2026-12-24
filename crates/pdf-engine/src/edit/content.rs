use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Text(Vec<u8>),
    Name(Vec<u8>),
    Array(Vec<Value>),
    /// Dictionaries only matter for whether they replace the text they surround.
    Dict {
        replaces_text: bool,
    },
}

/// One drawing instruction and where it is in the page content.
#[derive(Debug)]
pub struct Operation<'a> {
    pub name: &'a [u8],
    pub values: Vec<Value>,
    pub place: Range<usize>,
}

const DEEPEST_ARRAY: usize = 32;

pub fn operations(content: &[u8]) -> Vec<Operation<'_>> {
    let mut reader = Reader { content, at: 0 };
    let mut found = Vec::new();
    let mut values = Vec::new();
    let mut start = None;
    while let Some(token) = reader.token(0) {
        let begin = *start.get_or_insert(token.start);
        match token.kind {
            Kind::Value(value) => values.push(value),
            Kind::Close => {}
            Kind::Operator(name) => {
                if name == b"ID" {
                    reader.skip_image_data();
                }
                let place = begin..reader.at;
                found.push(Operation { name, values: std::mem::take(&mut values), place });
                start = None;
            }
        }
    }
    found
}

enum Kind<'a> {
    Value(Value),
    Operator(&'a [u8]),
    Close,
}

struct Token<'a> {
    kind: Kind<'a>,
    start: usize,
}

struct Reader<'a> {
    content: &'a [u8],
    at: usize,
}

fn is_space(byte: u8) -> bool {
    matches!(byte, 0 | 9 | 10 | 12 | 13 | 32)
}

fn is_delimiter(byte: u8) -> bool {
    matches!(byte, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%')
}

impl<'a> Reader<'a> {
    fn peek(&self) -> Option<u8> {
        self.content.get(self.at).copied()
    }

    fn token(&mut self, depth: usize) -> Option<Token<'a>> {
        self.skip_space();
        let start = self.at;
        let kind = match self.peek()? {
            b'(' => Kind::Value(Value::Text(self.literal())),
            b'<' if self.content.get(start + 1) == Some(&b'<') => {
                Kind::Value(self.dictionary(depth))
            }
            b'<' => Kind::Value(Value::Text(self.hex())),
            b'[' => Kind::Value(Value::Array(self.array(depth))),
            b'/' => {
                self.at += 1;
                Kind::Value(Value::Name(unescape(self.word())))
            }
            b'>' if self.content.get(start + 1) == Some(&b'>') => {
                self.at += 2;
                Kind::Close
            }
            byte if is_delimiter(byte) => {
                self.at += 1;
                Kind::Close
            }
            _ => self.number_or_operator(),
        };
        Some(Token { kind, start })
    }

    fn number_or_operator(&mut self) -> Kind<'a> {
        let word = self.word();
        match std::str::from_utf8(word).ok().and_then(|text| text.parse().ok()) {
            Some(number) if !word[0].is_ascii_alphabetic() => Kind::Value(Value::Number(number)),
            _ => Kind::Operator(word),
        }
    }

    fn skip_space(&mut self) {
        while let Some(byte) = self.peek() {
            if byte == b'%' {
                while self.peek().is_some_and(|b| b != b'\n' && b != b'\r') {
                    self.at += 1;
                }
            } else if is_space(byte) {
                self.at += 1;
            } else {
                return;
            }
        }
    }

    fn word(&mut self) -> &'a [u8] {
        let start = self.at;
        while self.peek().is_some_and(|b| !is_space(b) && !is_delimiter(b)) {
            self.at += 1;
        }
        &self.content[start..self.at]
    }

    /// The next part of an array or dictionary, `None` at its end.
    fn inner(&mut self, depth: usize) -> Option<Kind<'a>> {
        if depth >= DEEPEST_ARRAY {
            return None;
        }
        self.token(depth + 1).map(|token| token.kind).filter(|kind| !matches!(kind, Kind::Close))
    }

    fn array(&mut self, depth: usize) -> Vec<Value> {
        self.at += 1;
        let mut values = Vec::new();
        while let Some(kind) = self.inner(depth) {
            if let Kind::Value(value) = kind {
                values.push(value);
            }
        }
        values
    }

    fn dictionary(&mut self, depth: usize) -> Value {
        self.at += 2;
        let mut replaces_text = false;
        while let Some(kind) = self.inner(depth) {
            if let Kind::Value(Value::Name(name)) = kind {
                replaces_text |= name == b"ActualText";
            }
        }
        Value::Dict { replaces_text }
    }

    fn hex(&mut self) -> Vec<u8> {
        self.at += 1;
        let start = self.at;
        while self.peek().is_some_and(|b| b != b'>') {
            self.at += 1;
        }
        let digits: Vec<u8> = self.content[start..self.at]
            .iter()
            .filter_map(|b| char::from(*b).to_digit(16).map(|d| d as u8))
            .collect();
        self.at = (self.at + 1).min(self.content.len());
        digits.chunks(2).map(|pair| pair[0] << 4 | pair.get(1).copied().unwrap_or(0)).collect()
    }

    fn literal(&mut self) -> Vec<u8> {
        self.at += 1;
        let mut text = Vec::new();
        let mut open = 1;
        while let Some(byte) = self.peek() {
            self.at += 1;
            match byte {
                b'\\' => self.escape(&mut text),
                b'(' => {
                    open += 1;
                    text.push(byte);
                }
                b')' => {
                    open -= 1;
                    if open == 0 {
                        break;
                    }
                    text.push(byte);
                }
                b'\r' => {
                    self.skip_line_feed();
                    text.push(b'\n');
                }
                _ => text.push(byte),
            }
        }
        text
    }

    fn escape(&mut self, text: &mut Vec<u8>) {
        let Some(byte) = self.peek() else {
            return;
        };
        self.at += 1;
        match byte {
            b'n' => text.push(b'\n'),
            b'r' => text.push(b'\r'),
            b't' => text.push(b'\t'),
            b'b' => text.push(8),
            b'f' => text.push(12),
            b'\n' => {}
            b'\r' => self.skip_line_feed(),
            b'0'..=b'7' => {
                let mut value = u32::from(byte - b'0');
                for _ in 0..2 {
                    let Some(digit @ b'0'..=b'7') = self.peek() else {
                        break;
                    };
                    value = value * 8 + u32::from(digit - b'0');
                    self.at += 1;
                }
                text.push(value as u8);
            }
            other => text.push(other),
        }
    }

    fn skip_line_feed(&mut self) {
        if self.peek() == Some(b'\n') {
            self.at += 1;
        }
    }

    /// Image data ends at a free-standing `EI` that is followed by readable content.
    fn skip_image_data(&mut self) {
        const LOOK_AHEAD: usize = 12;
        let rest = &self.content[self.at..];
        let end = rest.windows(3).enumerate().find(|(index, window)| {
            let after = &rest[index + 3..rest.len().min(index + 3 + LOOK_AHEAD)];
            is_space(window[0])
                && &window[1..] == b"EI"
                && after.first().is_none_or(|b| is_space(*b))
                && after.iter().all(|b| is_space(*b) && *b != 0 || (32..127).contains(b))
        });
        self.at = end.map_or(self.content.len(), |(index, _)| self.at + index + 3);
    }
}

fn unescape(name: &[u8]) -> Vec<u8> {
    let mut plain = Vec::with_capacity(name.len());
    let mut rest = name;
    while let Some((first, after)) = rest.split_first() {
        let code = after.get(..2).filter(|_| *first == b'#');
        let code = code.and_then(|digits| std::str::from_utf8(digits).ok());
        match code.and_then(|digits| u8::from_str_radix(digits, 16).ok()) {
            Some(byte) => {
                plain.push(byte);
                rest = &after[2..];
            }
            None => {
                plain.push(*first);
                rest = after;
            }
        }
    }
    plain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_strings_arrays_and_names() {
        let content = b"/F#31 12 Tf [(a\\(b\\051\\\nc) -20.5 <4 14>] TJ % note )\n(x)'";
        let found = operations(content);
        assert_eq!(found[0].values, [Value::Name(b"F1".to_vec()), Value::Number(12.0)]);
        let shown = [
            Value::Text(b"a(b)c".to_vec()),
            Value::Number(-20.5),
            Value::Text(b"\x41\x40".to_vec()),
        ];
        assert_eq!(found[1].values, [Value::Array(shown.to_vec())]);
        assert_eq!(&content[found[2].place.clone()], b"(x)'");
    }

    #[test]
    fn skips_image_data_and_unbalanced_brackets() {
        let content = b"BI /W 1 ID \xff EI\x00\x01 (Tj \nEI Q ] >> 1 0 0 rg";
        let names: Vec<_> = operations(content).iter().map(|o| o.name.to_vec()).collect();
        assert_eq!(names, [&b"BI"[..], b"ID", b"Q", b"rg"]);
    }
}
