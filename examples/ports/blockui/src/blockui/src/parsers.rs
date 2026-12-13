//! `Parsers`, `Color` and `Alignment`: how BlockUI reads attribute values.
//!
//! Where Java throws (a bad number, a bad resource location), these return an error: in Java the
//! exception aborts loading the window.

use crate::Error;

/// `Parsers.BOOLEAN`: true only for "true" (any case); empty and "disabled" are false.
pub fn boolean(v: &str) -> bool {
    !v.is_empty() && v != "disabled" && v.eq_ignore_ascii_case("true")
}

/// `Integer.parseInt`: an optional sign and decimal digits, nothing else.
pub fn int(v: &str) -> Result<i32, Error> {
    java_int(v, 10).ok_or_else(|| Error::Number(v.to_owned()))
}

fn java_int(v: &str, radix: u32) -> Option<i32> {
    let (neg, digits) = match v.as_bytes().first()? {
        b'-' => (true, &v[1..]),
        b'+' => (false, &v[1..]),
        _ => (false, v),
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    let n = i64::from_str_radix(digits, radix).ok()?;
    i32::try_from(if neg { -n } else { n }).ok()
}

/// `Float.parseFloat` / `Double.parseDouble`: surrounding blanks and a type suffix are allowed.
pub fn double(v: &str) -> Result<f64, Error> {
    let t = v.trim_matches(|c: char| c <= ' ');
    let t = t.strip_suffix(['d', 'D', 'f', 'F']).unwrap_or(t);
    let ok = !t.is_empty()
        && t.chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'));
    match t {
        "Infinity" | "+Infinity" => Ok(f64::INFINITY),
        "-Infinity" => Ok(f64::NEG_INFINITY),
        "NaN" => Ok(f64::NAN),
        _ if ok => t.parse().map_err(|_| Error::Number(v.to_owned())),
        _ => Err(Error::Number(v.to_owned())),
    }
}

/// `new ResourceLocation(v)`: `namespace:path`, `minecraft` by default.
pub fn resource(v: &str) -> Result<String, Error> {
    let (ns, path) = match v.split_once(':') {
        Some((ns, path)) => (if ns.is_empty() { "minecraft" } else { ns }, path),
        None => ("minecraft", v),
    };
    let ns_ok = ns
        .chars()
        .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '-' | '.'));
    let path_ok = path
        .chars()
        .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '-' | '.' | '/'));
    if ns_ok && path_ok {
        Ok(format!("{ns}:{path}"))
    } else {
        Err(Error::Resource(v.to_owned()))
    }
}

/// `RAW_TEXT`: replaces each `$(key)` or `${key}` with its translation, or `MISSING: key`.
/// `translate` returns `None` for unknown keys (`I18n.get` returns the key itself then).
pub fn raw_text(v: &str, translate: &dyn Fn(&str) -> Option<String>) -> String {
    let mut result = v.to_owned();
    for (whole, key) in text_keys(v) {
        let t = match translate(key) {
            Some(t) if t != key => t,
            _ => format!("MISSING: {key}"),
        };
        result = result.replace(whole, &t);
    }
    result
}

/// The matches of `\$[({](\S+)[})]` in `v`, as `(whole match, key)`.
fn text_keys(v: &str) -> Vec<(&str, &str)> {
    let b = v.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b'$' && matches!(b[i + 1], b'(' | b'{') {
            let start = i + 2;
            // `\S+` takes the longest run of non-blanks, then gives back until `[})]` follows.
            let mut end = start;
            while end < b.len() && !(b[end] as char).is_ascii_whitespace() {
                end += 1;
            }
            let close = (start + 1..end)
                .rev()
                .find(|&j| matches!(b[j], b')' | b'}'));
            if let Some(j) = close {
                out.push((&v[i..=j], &v[start..j]));
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// `String.split` with Java's rule: trailing empty strings are dropped (unless nothing matched).
fn java_split<'a>(v: &'a str, is_sep: &dyn Fn(&str) -> Option<usize>) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let mut last = 0;
    let mut i = 0;
    let mut matched = false;
    while i < v.len() {
        if let Some(n) = is_sep(&v[i..])
            && n > 0
        {
            matched = true;
            parts.push(&v[last..i]);
            i += n;
            last = i;
            continue;
        }
        i += v[i..].chars().next().map_or(1, char::len_utf8);
    }
    parts.push(&v[last..]);
    if matched {
        while parts.last() == Some(&"") {
            parts.pop();
        }
    }
    parts
}

/// `Parsers.MULTILINE`: translated text split at newlines or a literal `\n`.
pub fn multiline(v: &str, translate: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let t = raw_text(v, translate);
    java_split(&t, &|s| {
        if s.starts_with("\\n") {
            Some(2)
        } else if s.starts_with('\n') {
            Some(1)
        } else {
            None
        }
    })
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// The separator of size and shorthand lists: `\s*[,\s]\s*`.
fn list_sep(s: &str) -> Option<usize> {
    let ws = |c: char| matches!(c, ' ' | '\t' | '\n' | '\x0B' | '\x0C' | '\r');
    let lead = s.len() - s.trim_start_matches(ws).len();
    let rest = &s[lead..];
    let (mid, rest) = match rest.chars().next() {
        Some(',') => (1, &rest[1..]),
        _ if lead > 0 => (0, rest),
        _ => return None,
    };
    let trail = rest.len() - rest.trim_start_matches(ws).len();
    Some(lead + mid + trail)
}

fn split_list(v: &str) -> Vec<&str> {
    java_split(v, &list_sep)
}

/// A size or position value: pixels or a percentage of the parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scaled {
    pub value: i32,
    pub percent: bool,
}

impl Scaled {
    /// `SCALED(total)`: a percentage is clamped to 0..=100.
    pub fn resolve(self, total: i32) -> i32 {
        if self.percent {
            total.wrapping_mul(self.value.clamp(0, 100)) / 100
        } else {
            self.value
        }
    }
}

/// `PERCENTAGE_PATTERN.find`: the first `[-+]?\d+(%|px)?` in `v`, `None` if there is none or the
/// number doesn't fit an int.
pub fn scaled(v: &str) -> Option<Scaled> {
    let b = v.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let sign = matches!(b[i], b'-' | b'+');
        let start = if sign { i + 1 } else { i };
        let mut end = start;
        while end < b.len() && b[end].is_ascii_digit() {
            end += 1;
        }
        if end > start {
            let value = java_int(&v[i..end], 10)?;
            let rest = &v[end..];
            let percent = rest.starts_with('%');
            return Some(Scaled { value, percent });
        }
        i += 1;
    }
    None
}

/// `SCALED(totals...)` before resolving: two values, the second repeating the first when it's
/// missing. An empty part reads as `None` (Java's `null`); no part at all is an error.
pub fn scaled_pair(v: &str) -> Result<[Option<Scaled>; 2], Error> {
    let values = split_list(v);
    if values.is_empty() {
        return Err(Error::Value(v.to_owned()));
    }
    let pick = |i: usize| {
        let index = if values.len() > i {
            i
        } else {
            (i % 2).min(values.len() - 1)
        };
        scaled(values[index])
    };
    Ok([pick(0), pick(1)])
}

/// `Parsers.shorthand(INT, 2)`: each part parsed, padded to two by repeating.
pub fn int_shorthand(v: &str) -> Result<Vec<i32>, Error> {
    let mut out = split_list(v)
        .into_iter()
        .map(int)
        .collect::<Result<Vec<_>, _>>()?;
    while out.len() < 2 {
        let i = out.len().saturating_sub(2);
        let Some(&x) = out.get(i) else {
            return Err(Error::Value(v.to_owned()));
        };
        out.push(x);
    }
    Ok(out)
}

/// `Color`'s named colors (opaque).
const NAMED_COLORS: &[(&str, u32)] = &[
    ("aqua", 0x00FFFF),
    ("black", 0x000000),
    ("blue", 0x0000FF),
    ("cyan", 0x00FFFF),
    ("fuchsia", 0xFF00FF),
    ("green", 0x008000),
    ("ivory", 0xFFFFF0),
    ("lime", 0x00FF00),
    ("magenta", 0xFF00FF),
    ("orange", 0xFFA500),
    ("orangered", 0xFF4500),
    ("purple", 0x800080),
    ("red", 0xFF0000),
    ("white", 0xFFFFFF),
    ("yellow", 0xFFFF00),
    ("gray", 0x808080),
    ("darkgray", 0xA9A9A9),
    ("dimgray", 0x696969),
    ("lightgray", 0xD3D3D3),
    ("slategray", 0x708090),
    ("darkgreen", 0x006400),
];

/// `Parsers.COLOR`: `#RRGGBB[AA]` (no alpha added, and eight digits over `7FFFFFFF` fail as in
/// Java), `rgb(r, g, b)` / `rgba(…)` (always opaque: Java's alpha check never passes), an unsigned
/// decimal, or a color name. `Ok(None)` for an unknown name (the default is used).
pub fn color(v: &str) -> Result<Option<i32>, Error> {
    if let Some(hex) = find_hex(v) {
        return java_int(hex, 16)
            .map(Some)
            .ok_or_else(|| Error::Number(v.to_owned()));
    }
    if let Some((r, g, b)) = find_rgb(v) {
        return Ok(Some(
            (0xFFu32 << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32) as i32,
        ));
    }
    if !v.is_empty() && v.chars().all(|c| c.is_ascii_digit()) {
        if let Ok(n) = v.parse::<u32>() {
            return Ok(Some(n as i32));
        }
        return Err(Error::Number(v.to_owned()));
    }
    if v.starts_with('+') && v.len() > 1 && v[1..].chars().all(|c| c.is_ascii_digit()) {
        return v[1..]
            .parse::<u32>()
            .map(|n| Some(n as i32))
            .map_err(|_| Error::Number(v.to_owned()));
    }
    let lower = v.to_lowercase();
    Ok(NAMED_COLORS
        .iter()
        .find(|(n, _)| *n == lower)
        .map(|(_, c)| (0xFF00_0000 | c) as i32))
}

/// `#([0-9A-F]{6,8})`, case-insensitive, anywhere in the string.
fn find_hex(v: &str) -> Option<&str> {
    let b = v.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if c != b'#' {
            continue;
        }
        let n = b[i + 1..]
            .iter()
            .take(8)
            .take_while(|c| c.is_ascii_hexdigit())
            .count();
        if n >= 6 {
            return Some(&v[i + 1..i + 1 + n]);
        }
    }
    None
}

/// `rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*(?:,\s*([01]\.\d+)\s*)?\)`, case-insensitive.
fn find_rgb(v: &str) -> Option<(u8, u8, u8)> {
    let lower = v.to_ascii_lowercase();
    let mut from = 0;
    while let Some(p) = lower[from..].find("rgb") {
        let start = from + p;
        from = start + 1;
        let mut s = &lower[start + 3..];
        s = s.strip_prefix('a').unwrap_or(s);
        let Some(mut s) = s.strip_prefix('(') else {
            continue;
        };
        let mut nums = [0i64; 3];
        let mut ok = true;
        for (k, n) in nums.iter_mut().enumerate() {
            s = s.trim_start();
            let d = s.chars().take_while(char::is_ascii_digit).count();
            if d == 0 {
                ok = false;
                break;
            }
            // `Integer.parseInt` on a huge number throws in Java.
            *n = s[..d].parse().unwrap_or(i64::MAX);
            s = s[d..].trim_start();
            if k < 2 {
                match s.strip_prefix(',') {
                    Some(r) => s = r,
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
        }
        if !ok {
            continue;
        }
        if let Some(r) = s.strip_prefix(',') {
            let r = r.trim_start();
            if let Some(x) = r.strip_prefix(['0', '1']).and_then(|x| x.strip_prefix('.')) {
                let d = x.chars().take_while(char::is_ascii_digit).count();
                if d > 0 {
                    s = x[d..].trim_start();
                }
            }
        }
        if s.starts_with(')') {
            let c = |n: i64| n.clamp(0, 255) as u8;
            return Some((c(nums[0]), c(nums[1]), c(nums[2])));
        }
    }
    None
}

/// `Alignment`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alignment {
    #[default]
    TopLeft,
    TopMiddle,
    TopRight,
    MiddleLeft,
    Middle,
    MiddleRight,
    BottomLeft,
    BottomMiddle,
    BottomRight,
}

impl Alignment {
    /// `Enum.valueOf`: the exact Java name.
    pub fn from_name(n: &str) -> Option<Self> {
        Some(match n {
            "TOP_LEFT" => Self::TopLeft,
            "TOP_MIDDLE" => Self::TopMiddle,
            "TOP_RIGHT" => Self::TopRight,
            "MIDDLE_LEFT" => Self::MiddleLeft,
            "MIDDLE" => Self::Middle,
            "MIDDLE_RIGHT" => Self::MiddleRight,
            "BOTTOM_LEFT" => Self::BottomLeft,
            "BOTTOM_MIDDLE" => Self::BottomMiddle,
            "BOTTOM_RIGHT" => Self::BottomRight,
            _ => return None,
        })
    }
    pub fn is_right_aligned(self) -> bool {
        matches!(self, Self::TopRight | Self::MiddleRight | Self::BottomRight)
    }
    pub fn is_bottom_aligned(self) -> bool {
        matches!(
            self,
            Self::BottomLeft | Self::BottomMiddle | Self::BottomRight
        )
    }
    pub fn is_horizontal_centered(self) -> bool {
        matches!(self, Self::TopMiddle | Self::Middle | Self::BottomMiddle)
    }
    pub fn is_vertical_centered(self) -> bool {
        matches!(self, Self::MiddleLeft | Self::Middle | Self::MiddleRight)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr(k: &str) -> Option<String> {
        match k {
            "a.b" => Some("Hello".into()),
            "two" => Some("one\\ntwo".into()),
            _ => None,
        }
    }

    #[test]
    fn numbers_and_booleans() {
        assert_eq!(int("+12").unwrap(), 12);
        assert_eq!(int("-3").unwrap(), -3);
        assert!(int(" 1").is_err() && int("").is_err() && int("2147483648").is_err());
        assert!(boolean("TRUE") && !boolean("yes") && !boolean("disabled") && !boolean(""));
        assert_eq!(double(" 1.5f ").unwrap(), 1.5);
        assert!(double("abc").is_err());
        assert_eq!(
            resource("textures/a.png").unwrap(),
            "minecraft:textures/a.png"
        );
        assert!(resource("minecolonies:Textures/a.png").is_err());
    }

    #[test]
    fn text_and_lines() {
        assert_eq!(raw_text("$(a.b), ${x.y}!", &tr), "Hello, MISSING: x.y!");
        // `\S+` is greedy: two keys without a blank between them make one.
        assert_eq!(raw_text("$(a.b)$(a.b)", &tr), "MISSING: a.b)$(a.b");
        assert_eq!(multiline("$(two)\nthree\\n", &tr), ["one", "two", "three"]);
        assert_eq!(multiline("", &tr), [""]);
        assert!(multiline("\n", &tr).is_empty());
    }

    #[test]
    fn sizes_and_shorthands() {
        let s = scaled_pair("100% 11").unwrap();
        assert_eq!(s[0].unwrap().resolve(200), 200);
        assert_eq!(s[1].unwrap().resolve(200), 11);
        let s = scaled_pair("16").unwrap();
        assert_eq!(s[1].unwrap().resolve(0), 16);
        assert_eq!(scaled("150%").unwrap().resolve(10), 10);
        assert_eq!(scaled("x-5px").unwrap().resolve(10), -5);
        assert_eq!(scaled_pair("10,20").unwrap()[1].unwrap().value, 20);
        assert_eq!(scaled_pair(" 10 20").unwrap()[0], None);
        assert!(scaled_pair(" ").is_err());
        assert_eq!(int_shorthand("4").unwrap(), [4, 4]);
        assert_eq!(int_shorthand("1, 2 3").unwrap(), [1, 2, 3]);
        assert!(int_shorthand("a").is_err());
    }

    #[test]
    fn colors() {
        assert_eq!(color("black").unwrap(), Some(0xFF000000u32 as i32));
        assert_eq!(color("DarkGray").unwrap(), Some(0xFFA9A9A9u32 as i32));
        assert_eq!(color("#FF0000").unwrap(), Some(0xFF0000));
        assert!(color("#FF000080").is_err());
        assert_eq!(color("#7F000080").unwrap(), Some(0x7F000080));
        assert_eq!(
            color("rgb(160, 160,160)").unwrap(),
            Some(0xFFA0A0A0u32 as i32)
        );
        assert_eq!(
            color("rgba(1,2,300,0.5)").unwrap(),
            Some(0xFF0102FFu32 as i32)
        );
        assert_eq!(color("4292072403").unwrap(), Some(4292072403u32 as i32));
        assert_eq!(color("nope").unwrap(), None);
        assert!(color("99999999999").is_err());
    }
}
