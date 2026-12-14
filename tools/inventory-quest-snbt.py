#!/usr/bin/env python3
"""Inventory every SNBT string in MineColonies quest datapacks."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
QUESTS = ROOT / "examples/ports/minecolonies/data/minecolonies/colony/quests"


def walk(value, path="$"):
    if isinstance(value, dict):
        for key, child in value.items():
            child_path = f"{path}.{key}"
            if key == "nbt" and isinstance(child, str):
                yield child_path, child
            yield from walk(child, child_path)
    elif isinstance(value, list):
        for i, child in enumerate(value):
            yield from walk(child, f"{path}[{i}]")


def main():
    print("| Файл | Поле | SNBT |")
    print("| --- | --- | --- |")
    for file in sorted(QUESTS.rglob("*.json")):
        with file.open(encoding="utf-8") as source:
            data = json.load(source)
        for path, snbt in walk(data):
            escaped = snbt.replace("|", "\\|").replace("`", "\\`")
            print(f"| `{file.relative_to(QUESTS)}` | `{path}` | `{escaped}` |")


if __name__ == "__main__":
    main()
