//! Unicode compatibility decomposition, canonical ordering and composition.
#[path = "normalization_tables.rs"]
mod tables;

fn combining(ch: char) -> u8 {
    tables::COMBINING.binary_search_by_key(&(ch as u32), |&(key, _)| key)
        .ok().map(|i| tables::COMBINING[i].1).unwrap_or(0)
}

fn compose(a: char, b: char) -> Option<char> {
    let (a, b) = (a as u32, b as u32);
    const S_BASE: u32 = 0xac00;
    const L_BASE: u32 = 0x1100;
    const V_BASE: u32 = 0x1161;
    const T_BASE: u32 = 0x11a7;
    const L_COUNT: u32 = 19;
    const V_COUNT: u32 = 21;
    const T_COUNT: u32 = 28;
    const N_COUNT: u32 = V_COUNT * T_COUNT;
    const S_COUNT: u32 = L_COUNT * N_COUNT;
    if (L_BASE..L_BASE + L_COUNT).contains(&a) && (V_BASE..V_BASE + V_COUNT).contains(&b) {
        return char::from_u32(S_BASE + (a - L_BASE) * N_COUNT + (b - V_BASE) * T_COUNT);
    }
    if (S_BASE..S_BASE + S_COUNT).contains(&a) && (a - S_BASE) % T_COUNT == 0
        && (T_BASE + 1..T_BASE + T_COUNT).contains(&b)
    {
        return char::from_u32(a + b - T_BASE);
    }
    let i = tables::COMPOSE.binary_search_by_key(&(a, b), |&(key, _)| key).ok()?;
    char::from_u32(tables::COMPOSE[i].1)
}

fn decompose(ch: char, output: &mut Vec<char>) {
    let code = ch as u32;
    if (0xac00..=0xd7a3).contains(&code) {
        let n = code - 0xac00;
        output.push(char::from_u32(0x1100 + n / 588).unwrap());
        output.push(char::from_u32(0x1161 + (n % 588) / 28).unwrap());
        if n % 28 != 0 {
            output.push(char::from_u32(0x11a7 + n % 28).unwrap());
        }
    } else if let Ok(i) = tables::DECOMP.binary_search_by_key(&code, |&(key, _)| key) {
        output.extend(tables::DECOMP[i].1.chars());
    } else {
        output.push(ch);
    }
}

pub fn nfkc(input: &str) -> String {
    let mut decomposed = Vec::new();
    for ch in input.chars() {
        let start = decomposed.len();
        decompose(ch, &mut decomposed);
        for i in start..decomposed.len() {
            let cc = combining(decomposed[i]);
            if cc == 0 { continue; }
            let mut j = i;
            while j > 0 {
                let previous = combining(decomposed[j - 1]);
                if previous == 0 || previous <= cc { break; }
                decomposed.swap(j - 1, j);
                j -= 1;
            }
        }
    }
    let mut output: Vec<char> = Vec::new();
    let mut starter: Option<usize> = None;
    let mut previous_cc = 0;
    for ch in decomposed {
        let cc = combining(ch);
        if let Some(index) = starter {
            if (previous_cc == 0 || previous_cc < cc)
                && let Some(combined) = compose(output[index], ch)
            {
                output[index] = combined;
                continue;
            }
        }
        if cc == 0 { starter = Some(output.len()); }
        output.push(ch);
        previous_cc = cc;
    }
    output.into_iter().collect()
}

pub fn is_letter_or_digit(ch: char) -> bool {
    let code = ch as u32;
    let index = tables::LETTER_OR_DIGIT.partition_point(|&(_, end)| end < code);
    tables::LETTER_OR_DIGIT.get(index).is_some_and(|&(start, end)| start <= code && code <= end)
}

#[cfg(test)]
mod tests {
    use super::nfkc;

    #[test]
    fn compatibility_ordering_and_hangul() {
        assert_eq!(nfkc("Ｂｏｒｙａ"), "Borya");
        assert_eq!(nfkc("e\u{301}"), "é");
        assert_eq!(nfkc("\u{1100}\u{1161}"), "가");
        assert_eq!(nfkc("각"), "각");
        assert_eq!(nfkc("a\u{315}\u{300}"), "à\u{315}");
    }
}
