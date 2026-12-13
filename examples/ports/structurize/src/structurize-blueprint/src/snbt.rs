//! `TagParser`: Minecraft's string NBT (`{type:"FULL"}`) into [`fastnbt::Value`].

use std::collections::HashMap;

use fastnbt::{ByteArray, IntArray, LongArray, Value};

/// A parse failure: what went wrong, where, in which text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("snbt: {0}")]
pub struct Error(pub String);

/// Parses one SNBT compound, as `TagParser.parseTag` does (trailing text is an error).
pub fn parse_compound(s: &str) -> Result<HashMap<String, Value>, Error> {
    let mut p = Parser {
        s: s.as_bytes(),
        i: 0,
        src: s,
    };
    let v = p.compound()?;
    p.ws();
    if p.i != p.s.len() {
        return Err(p.err("trailing data"));
    }
    Ok(v)
}

/// Parses any SNBT value (`TagParser.readValue`).
pub fn parse_value(s: &str) -> Result<Value, Error> {
    let mut p = Parser {
        s: s.as_bytes(),
        i: 0,
        src: s,
    };
    let v = p.value()?;
    p.ws();
    if p.i != p.s.len() {
        return Err(p.err("trailing data"));
    }
    Ok(v)
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
    src: &'a str,
}

fn unquoted_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b'+')
}

impl Parser<'_> {
    fn err(&self, what: &str) -> Error {
        Error(format!("{what} at {} in {}", self.i, self.src))
    }

    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn expect(&mut self, c: u8) -> Result<(), Error> {
        self.ws();
        if self.peek() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(self.err(&format!("expected '{}'", c as char)))
        }
    }

    fn string(&mut self) -> Result<String, Error> {
        self.ws();
        match self.peek() {
            Some(q @ (b'"' | b'\'')) => {
                self.i += 1;
                let mut out = Vec::new();
                loop {
                    let Some(c) = self.peek() else {
                        return Err(self.err("unterminated string"));
                    };
                    self.i += 1;
                    if c == b'\\' {
                        let Some(n) = self.peek() else {
                            return Err(self.err("unterminated string"));
                        };
                        if n != q && n != b'\\' {
                            return Err(self.err("invalid escape"));
                        }
                        out.push(n);
                        self.i += 1;
                    } else if c == q {
                        break;
                    } else {
                        out.push(c);
                    }
                }
                String::from_utf8(out).map_err(|_| self.err("bad utf-8"))
            }
            _ => Ok(self.unquoted().to_owned()),
        }
    }

    fn unquoted(&mut self) -> &str {
        let start = self.i;
        while self.peek().is_some_and(unquoted_char) {
            self.i += 1;
        }
        &self.src[start..self.i]
    }

    fn key(&mut self) -> Result<String, Error> {
        let k = self.string()?;
        if k.is_empty() {
            return Err(self.err("expected key"));
        }
        Ok(k)
    }

    fn compound(&mut self) -> Result<HashMap<String, Value>, Error> {
        self.expect(b'{')?;
        let mut map = HashMap::new();
        self.ws();
        while self.peek() != Some(b'}') {
            let k = self.key()?;
            self.expect(b':')?;
            let v = self.value()?;
            map.insert(k, v);
            if !self.separator()? {
                break;
            }
        }
        self.expect(b'}')?;
        Ok(map)
    }

    /// Consumes a `,` if present; errors on a dangling one before the closer.
    fn separator(&mut self) -> Result<bool, Error> {
        self.ws();
        if self.peek() == Some(b',') {
            self.i += 1;
            self.ws();
            if matches!(self.peek(), Some(b'}' | b']') | None) {
                return Err(self.err("expected value"));
            }
            return Ok(true);
        }
        Ok(false)
    }

    fn value(&mut self) -> Result<Value, Error> {
        self.ws();
        match self.peek() {
            Some(b'{') => Ok(Value::Compound(self.compound()?)),
            Some(b'[') => self.list_or_array(),
            Some(b'"' | b'\'') => Ok(Value::String(self.string()?)),
            _ => {
                let start = self.i;
                let raw = self.unquoted().to_owned();
                if raw.is_empty() {
                    self.i = start;
                    return Err(self.err("expected value"));
                }
                Ok(typed(&raw))
            }
        }
    }

    fn list_or_array(&mut self) -> Result<Value, Error> {
        // `[B;`, `[I;`, `[L;`
        if self.s.len() >= self.i + 3
            && self.s[self.i + 2] == b';'
            && matches!(self.s[self.i + 1], b'B' | b'I' | b'L')
        {
            let kind = self.s[self.i + 1];
            self.i += 3;
            let mut vals: Vec<i64> = Vec::new();
            self.ws();
            while self.peek() != Some(b']') {
                let v = self.value()?;
                let n = match (kind, v) {
                    (b'B', Value::Byte(b)) => b as i64,
                    (b'I', Value::Int(i)) => i as i64,
                    (b'L', Value::Long(l)) => l,
                    _ => return Err(self.err("mixed array")),
                };
                vals.push(n);
                if !self.separator()? {
                    break;
                }
            }
            self.expect(b']')?;
            return Ok(match kind {
                b'B' => Value::ByteArray(ByteArray::new(vals.iter().map(|&v| v as i8).collect())),
                b'I' => Value::IntArray(IntArray::new(vals.iter().map(|&v| v as i32).collect())),
                _ => Value::LongArray(LongArray::new(vals)),
            });
        }
        self.expect(b'[')?;
        let mut items: Vec<Value> = Vec::new();
        self.ws();
        while self.peek() != Some(b']') {
            let v = self.value()?;
            if let Some(first) = items.first()
                && std::mem::discriminant(first) != std::mem::discriminant(&v)
            {
                return Err(self.err("mixed list"));
            }
            items.push(v);
            if !self.separator()? {
                break;
            }
        }
        self.expect(b']')?;
        Ok(Value::List(items))
    }
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

/// `[-+]?(?:0|[1-9][0-9]*)`
fn is_int(s: &str) -> bool {
    let s = s.strip_prefix(['-', '+']).unwrap_or(s);
    digits(s) && (s == "0" || !s.starts_with('0'))
}

/// `[-+]?(?:[0-9]+[.]|[0-9]*[.][0-9]+)(?:e[-+]?[0-9]+)?`, case-insensitive.
fn is_decimal(s: &str, need_dot: bool) -> bool {
    let s = s.strip_prefix(['-', '+']).unwrap_or(s);
    let (mant, exp) = match s.find(['e', 'E']) {
        Some(i) => (&s[..i], Some(&s[i + 1..])),
        None => (s, None),
    };
    if let Some(e) = exp {
        let e = e.strip_prefix(['-', '+']).unwrap_or(e);
        if !digits(e) {
            return false;
        }
    }
    match mant.split_once('.') {
        Some((a, b)) => (digits(a) && (b.is_empty() || digits(b))) || (a.is_empty() && digits(b)),
        None => !need_dot && digits(mant),
    }
}

/// `TagParser.type`: an unquoted word as a number or boolean, else a string. Numbers that
/// overflow their type stay strings, as Java's `NumberFormatException` fallback does.
fn typed(raw: &str) -> Value {
    let lower = raw.to_ascii_lowercase();
    let (body, suffix) = match lower.char_indices().last() {
        Some((i, c)) if c.is_ascii_alphabetic() => (&raw[..i], Some(c)),
        _ => (raw, None),
    };
    let parsed = match suffix {
        Some('f') if is_decimal(body, false) => body.parse::<f32>().ok().map(Value::Float),
        Some('d') if is_decimal(body, false) => body.parse::<f64>().ok().map(Value::Double),
        Some('b') if is_int(body) => body.parse::<i8>().ok().map(Value::Byte),
        Some('s') if is_int(body) => body.parse::<i16>().ok().map(Value::Short),
        Some('l') if is_int(body) => body.parse::<i64>().ok().map(Value::Long),
        _ if is_int(raw) => raw.parse::<i32>().ok().map(Value::Int),
        _ if is_decimal(raw, true) => raw.parse::<f64>().ok().map(Value::Double),
        _ => None,
    };
    if let Some(v) = parsed {
        return v;
    }
    match lower.as_str() {
        "true" => Value::Byte(1),
        "false" => Value::Byte(0),
        _ => Value::String(raw.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_values() {
        let c = parse_compound(r#"{type:"FULL", n: 3, b: 1b, s: 2s, l: 5L, f: 1.5f, d: .5, e: 1e3d, t: true, w: abc, q:'it\'s', o:{x:1}, li:[1,2], a:[I;1,2]}"#).unwrap();
        assert_eq!(c["type"], Value::String("FULL".into()));
        assert_eq!(c["n"], Value::Int(3));
        assert_eq!(c["b"], Value::Byte(1));
        assert_eq!(c["s"], Value::Short(2));
        assert_eq!(c["l"], Value::Long(5));
        assert_eq!(c["f"], Value::Float(1.5));
        assert_eq!(c["d"], Value::Double(0.5));
        assert_eq!(c["e"], Value::Double(1000.0));
        assert_eq!(c["t"], Value::Byte(1));
        assert_eq!(c["w"], Value::String("abc".into()));
        assert_eq!(c["q"], Value::String("it's".into()));
        assert_eq!(c["li"], Value::List(vec![Value::Int(1), Value::Int(2)]));
        assert_eq!(c["a"], Value::IntArray(IntArray::new(vec![1, 2])));
        // overflow falls back to a string, leading zeros aren't ints
        assert_eq!(parse_value("300b").unwrap(), Value::String("300b".into()));
        assert_eq!(parse_value("012").unwrap(), Value::String("012".into()));
        // JSON as Gson prints it parses too
        let j = parse_compound("{\n  \"type\": \"FULL\"\n}").unwrap();
        assert_eq!(j["type"], Value::String("FULL".into()));
        for bad in ["{", "{a:}", "{a:1,}", "{a:1} x", "[1,a]", "{:1}"] {
            assert!(parse_value(bad).is_err(), "{bad}");
        }
    }
}
