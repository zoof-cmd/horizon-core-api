"""Generate the Unicode tables used by the dependency-free NFKC implementation.

Uses Python's unicodedata (Unicode Character Database); data is subject to
https://www.unicode.org/license.txt. Run with the same Unicode version when
updating the checked-in table.
"""
import unicodedata as u
from pathlib import Path

out = Path(__file__).resolve().parents[1] / "examples/ports/borya_colors/src/companions/normalization_tables.rs"


def lit(value):
    return "".join(f"\\u{{{ord(ch):x}}}" for ch in value)


decomp, combining, compose = [], [], []
valid = []
for code in range(0x110000):
    if 0xD800 <= code <= 0xDFFF:
        continue
    ch = chr(code)
    if u.category(ch).startswith("L") or u.category(ch) == "Nd":
        if valid and valid[-1][1] + 1 == code:
            valid[-1] = (valid[-1][0], code)
        else:
            valid.append((code, code))
    cc = u.combining(ch)
    if cc:
        combining.append((code, cc))
    # Hangul is handled algorithmically.
    if not 0xAC00 <= code <= 0xD7A3:
        text = u.normalize("NFKD", ch)
        if text != ch:
            decomp.append((code, text))
    raw = u.decomposition(ch)
    if raw and not raw.startswith("<"):
        pair = [int(part, 16) for part in raw.split()]
        if len(pair) == 2 and u.normalize("NFC", "".join(map(chr, pair))) == ch:
            compose.append((pair[0], pair[1], code))

with out.open("w", encoding="utf8") as f:
    f.write(f"// Generated from Unicode {u.unidata_version}; see tools/pawbound-generate-normalization.py.\n")
    f.write("// Copyright Unicode, Inc.; see examples/ports/borya_colors/LICENSE-UNICODE.\n")
    f.write("pub(super) static DECOMP: &[(u32, &str)] = &[\n")
    for code, value in decomp:
        f.write(f'    (0x{code:x}, "{lit(value)}"),\n')
    f.write("];\npub(super) static COMBINING: &[(u32, u8)] = &[\n")
    for code, cc in combining:
        f.write(f"    (0x{code:x}, {cc}),\n")
    f.write("];\npub(super) static COMPOSE: &[((u32, u32), u32)] = &[\n")
    for a, b, result in sorted(compose):
        f.write(f"    ((0x{a:x}, 0x{b:x}), 0x{result:x}),\n")
    f.write("];\npub(super) static LETTER_OR_DIGIT: &[(u32, u32)] = &[\n")
    for start, end in valid:
        f.write(f"    (0x{start:x}, 0x{end:x}),\n")
    f.write("];\n")
