"""Expand the upstream gzip captions for dependency-free embedding.

Run after updating the checked-in native_dialogue/native_ui assets.
"""
from pathlib import Path
import gzip

root = Path(__file__).resolve().parents[1] / "examples/ports/borya_colors"
for folder in ("native_dialogue", "native_ui"):
    for locale in ("en_us", "uk_ua"):
        src = root / "assets" / "borya_colors" / folder / f"{locale}.json.gz"
        out = root / "assets" / "borya_colors" / folder / f"{locale}.json"
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(gzip.decompress(src.read_bytes()))
