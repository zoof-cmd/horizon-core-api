//! Strict JSON parsing with bounded nesting and source positions.

use std::fmt;

/// A JSON value. Object entries retain their original order.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

/// A syntax error with a one-based line and Unicode-character column.
#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}

impl std::error::Error for Error {}

/// Parse one JSON document. The caller is responsible for limiting input size.
pub fn parse(input: &str) -> Result<Value, Error> {
    let mut parser = Parser { input, pos: 0, line: 1, column: 1 };
    parser.whitespace();
    let value = parser.value(0)?;
    parser.whitespace();
    if parser.peek().is_some() {
        return Err(parser.error("trailing characters"));
    }
    Ok(value)
}

struct Parser<'a> {
    input: &'a str,
    pos: usize,
    line: usize,
    column: usize,
}

impl Parser<'_> {
    fn error(&self, message: &str) -> Error {
        Error { line: self.line, column: self.column, message: message.to_owned() }
    }

    fn peek(&self) -> Option<char> {
        self.input[self.pos..].chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
            self.next();
        }
    }

    fn consume(&mut self, expected: char) -> Result<(), Error> {
        if self.peek() != Some(expected) {
            return Err(self.error(&format!("expected '{expected}'")));
        }
        self.next();
        Ok(())
    }

    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        match self.peek() {
            Some('n') => { self.literal("null")?; Ok(Value::Null) }
            Some('t') => { self.literal("true")?; Ok(Value::Bool(true)) }
            Some('f') => { self.literal("false")?; Ok(Value::Bool(false)) }
            Some('"') => Ok(Value::String(self.string()?)),
            Some('[' | '{') if depth >= 64 => Err(self.error("maximum nesting depth exceeded")),
            Some('[') => self.array(depth + 1),
            Some('{') => self.object(depth + 1),
            Some('-' | '0'..='9') => self.number(),
            _ => Err(self.error("expected JSON value")),
        }
    }

    fn literal(&mut self, text: &str) -> Result<(), Error> {
        for ch in text.chars() {
            if self.peek() != Some(ch) {
                return Err(self.error("invalid literal"));
            }
            self.next();
        }
        Ok(())
    }

    fn hex4(&mut self) -> Result<u16, Error> {
        let mut value = 0u16;
        for _ in 0..4 {
            let digit = self.peek().and_then(|c| c.to_digit(16))
                .ok_or_else(|| self.error("expected hexadecimal digit"))?;
            self.next();
            value = value * 16 + digit as u16;
        }
        Ok(value)
    }

    fn string(&mut self) -> Result<String, Error> {
        self.consume('"')?;
        let mut result = String::new();
        loop {
            match self.peek() {
                None => return Err(self.error("unterminated string")),
                Some('"') => { self.next(); return Ok(result); }
                Some('\0'..='\u{1f}') => return Err(self.error("unescaped control character")),
                Some('\\') => {
                    self.next();
                    let ch = match self.peek() {
                        Some('"') => '"', Some('\\') => '\\', Some('/') => '/',
                        Some('b') => '\u{8}', Some('f') => '\u{c}', Some('n') => '\n',
                        Some('r') => '\r', Some('t') => '\t',
                        Some('u') => {
                            self.next();
                            let first = self.hex4()?;
                            let scalar = if (0xd800..=0xdbff).contains(&first) {
                                self.consume('\\')?;
                                self.consume('u')?;
                                let second = self.hex4()?;
                                if !(0xdc00..=0xdfff).contains(&second) {
                                    return Err(self.error("expected low surrogate"));
                                }
                                0x10000 + (((first as u32) - 0xd800) << 10) + (second as u32 - 0xdc00)
                            } else if (0xdc00..=0xdfff).contains(&first) {
                                return Err(self.error("unexpected low surrogate"));
                            } else { first as u32 };
                            let ch = char::from_u32(scalar).ok_or_else(|| self.error("invalid Unicode scalar"))?;
                            result.push(ch);
                            continue;
                        }
                        _ => return Err(self.error("invalid escape")),
                    };
                    self.next();
                    result.push(ch);
                }
                Some(ch) => { self.next(); result.push(ch); }
            }
        }
    }

    fn number(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        if self.peek() == Some('-') { self.next(); }
        match self.peek() {
            Some('0') => { self.next(); }
            Some('1'..='9') => {
                self.next();
                while matches!(self.peek(), Some('0'..='9')) { self.next(); }
            }
            _ => return Err(self.error("expected digit")),
        }
        if self.peek() == Some('.') {
            self.next();
            if !matches!(self.peek(), Some('0'..='9')) { return Err(self.error("expected fractional digit")); }
            while matches!(self.peek(), Some('0'..='9')) { self.next(); }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.next();
            if matches!(self.peek(), Some('+' | '-')) { self.next(); }
            if !matches!(self.peek(), Some('0'..='9')) { return Err(self.error("expected exponent digit")); }
            while matches!(self.peek(), Some('0'..='9')) { self.next(); }
        }
        let number: f64 = self.input[start..self.pos].parse().map_err(|_| self.error("invalid number"))?;
        if !number.is_finite() { return Err(self.error("number outside finite f64 range")); }
        Ok(Value::Number(number))
    }

    fn array(&mut self, depth: usize) -> Result<Value, Error> {
        self.consume('[')?;
        self.whitespace();
        let mut values = Vec::new();
        if self.peek() == Some(']') { self.next(); return Ok(Value::Array(values)); }
        loop {
            values.push(self.value(depth)?);
            self.whitespace();
            match self.peek() {
                Some(']') => { self.next(); return Ok(Value::Array(values)); }
                Some(',') => { self.next(); self.whitespace(); }
                _ => return Err(self.error("expected ',' or ']'")),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, Error> {
        self.consume('{')?;
        self.whitespace();
        let mut values = Vec::new();
        if self.peek() == Some('}') { self.next(); return Ok(Value::Object(values)); }
        loop {
            if self.peek() != Some('"') { return Err(self.error("expected object key")); }
            let key = self.string()?;
            self.whitespace();
            self.consume(':')?;
            self.whitespace();
            let value = self.value(depth)?;
            values.push((key, value));
            self.whitespace();
            match self.peek() {
                Some('}') => { self.next(); return Ok(Value::Object(values)); }
                Some(',') => { self.next(); self.whitespace(); }
                _ => return Err(self.error("expected ',' or '}'")),
            }
        }
    }
}
