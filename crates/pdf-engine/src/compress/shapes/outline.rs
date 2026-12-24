pub enum Token {
    /// `m`, `l`, `c`, `h`, `f` or `f*`.
    Operator(&'static str),
    /// Alternates between x and y.
    Number(f64),
}

/// `q 1 0 0 1 X Y cm <colour> <path> f Q`: one filled outline at one position.
pub struct Outline {
    pub start: usize,
    pub end: usize,
    pub place: (f64, f64),
    pub colour: String,
    pub path: Vec<Token>,
}

pub fn find_all(content: &[u8]) -> Vec<Outline> {
    let mut found = Vec::new();
    let mut tokens = Tokens { content, position: 0 };
    while let Some(token) = tokens.next() {
        if token != b"q" {
            continue;
        }
        let after = tokens.position;
        match parse(&mut tokens, after - 1) {
            Some(outline) => found.push(outline),
            None => tokens.position = after,
        }
    }
    found
}

fn parse(tokens: &mut Tokens<'_>, start: usize) -> Option<Outline> {
    for expected in [1.0, 0.0, 0.0, 1.0] {
        if number(tokens.next()?)? != expected {
            return None;
        }
    }
    let place = (number(tokens.next()?)?, number(tokens.next()?)?);
    if tokens.next()? != b"cm" {
        return None;
    }
    let colour = colour(tokens)?;
    let path = path(tokens)?;
    (tokens.next()? == b"Q").then_some(Outline { start, end: tokens.position, place, colour, path })
}

fn colour(tokens: &mut Tokens<'_>) -> Option<String> {
    let mut colour = Vec::new();
    loop {
        let token = tokens.next()?;
        if let b"rg" | b"g" | b"k" = token {
            colour.push(std::str::from_utf8(token).ok()?.to_owned());
            return Some(colour.join(" "));
        }
        if colour.len() == 4 {
            return None;
        }
        number(token)?;
        colour.push(std::str::from_utf8(token).ok()?.to_owned());
    }
}

fn path(tokens: &mut Tokens<'_>) -> Option<Vec<Token>> {
    let mut path = Vec::new();
    loop {
        let operator = match tokens.next()? {
            b"m" => "m",
            b"l" => "l",
            b"c" => "c",
            b"h" => "h",
            b"f" => "f",
            b"f*" => "f*",
            other => {
                path.push(Token::Number(number(other)?));
                continue;
            }
        };
        path.push(Token::Operator(operator));
        if operator.starts_with('f') {
            return Some(path);
        }
    }
}

struct Tokens<'a> {
    content: &'a [u8],
    position: usize,
}

impl<'a> Iterator for Tokens<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<&'a [u8]> {
        let rest = &self.content[self.position..];
        let start = rest.iter().position(|b| !b.is_ascii_whitespace())?;
        let length =
            rest[start..].iter().position(u8::is_ascii_whitespace).unwrap_or(rest.len() - start);
        self.position += start + length;
        Some(&rest[start..start + length])
    }
}

fn number(token: &[u8]) -> Option<f64> {
    let value: f64 = std::str::from_utf8(token).ok()?.parse().ok()?;
    value.is_finite().then_some(value)
}

pub fn short(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    let text =
        if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { &text };
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}
