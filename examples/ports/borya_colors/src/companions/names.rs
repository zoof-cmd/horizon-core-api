//! Names — NFKC normalization and validation for companion names.
use unicode_normalization::UnicodeNormalization;

/// Normalize a name: NFKC, strip, collapse spaces, max 96 chars.
pub fn normalize(name: &str) -> String {
    if name.is_empty() || name.len() > 96 {
        return String::new();
    }
    let normalized: String = name.nfkc().collect::<String>();
    let trimmed = normalized.trim();
    // Collapse multiple spaces into one
    let mut result = String::new();
    let mut prev_space = false;
    for c in trimmed.chars() {
        if c.is_whitespace() {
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
        .all(|c| c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' || c == '\'')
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
    }
}
