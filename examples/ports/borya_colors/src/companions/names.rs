//! Names — NFKC normalization and validation for companion names.
use super::normalization;

/// Normalize a name: NFKC, strip, collapse spaces, max 96 chars.
pub fn normalize(name: &str) -> String {
    if name.encode_utf16().count() > 96 {
        return String::new();
    }
    let normalized = normalization::nfkc(name);
    let trimmed = normalized.trim_matches(|c: char| {
        (c.is_whitespace() && !matches!(c, '\u{0085}' | '\u{00a0}' | '\u{2007}' | '\u{202f}'))
            || matches!(c, '\u{001c}'..='\u{001f}')
    });
    // Collapse multiple spaces into one
    let mut result = String::new();
    let mut prev_space = false;
    for c in trimmed.chars() {
        if c == ' ' {
            if !prev_space {
                result.push(' ');
                prev_space = true;
            }
        } else {
            result.push(c);
            prev_space = false;
        }
    }
    result
}

/// Validate a name: 2-24 codepoints, only letters, digits, space, hyphen, underscore, apostrophe.
pub fn valid(value: &str) -> bool {
    let name = normalize(value);
    let len = name.chars().count();
    if len < 2 || len > 24 {
        return false;
    }
    name.chars()
        .all(|c| normalization::is_letter_or_digit(c) || c == ' ' || c == '-' || c == '_' || c == '\'')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize() {
        assert_eq!(normalize("  Боря  "), "Боря");
        assert_eq!(normalize("Bo  rya"), "Bo rya");
        assert_eq!(normalize(""), "");
        assert_eq!(normalize(&"a".repeat(100)), "");
    }

    #[test]
    fn test_valid() {
        assert!(valid("Боря"));
        assert!(valid("Borya"));
        assert!(valid("Bo-rya"));
        assert!(valid("Bo_rya"));
        assert!(valid("Bo'rya"));
        assert!(valid("Bo rya"));
        assert!(!valid("B")); // too short
        assert!(!valid(&"a".repeat(25))); // too long
        assert!(!valid("Bo@rya")); // invalid char
        assert!(!valid("")); // empty
        assert!(valid("Ｂｏｒｙａ"));
        assert!(!valid("Bo²½"));
    }
}
