#!/usr/bin/env python3
"""Inventory direct Java methods; a same-name Rust hit is not proof of parity."""
import argparse
from pathlib import Path
import re

CLASSES = [
    "CitizenData", "CitizenDataView", "CitizenManager", "ReproductionManager",
    "VisitorManager", "InventoryCitizen", "JobEntry", "IJob", "AbstractJob",
    "AbstractBuildingWorker", "WorkerBuildingModule", "IRequestManager",
    "StandardRequestManager", "WarehouseRequestResolver", "StandardPlayerRequestResolver",
]


def snake(name):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def methods(path):
    text = path.read_text(encoding="utf-8")
    text = re.sub(r"/\*.*?\*/|//[^\n]*|\"(?:\\.|[^\"\\])*\"", " ", text, flags=re.S)
    text = re.sub(r"@[\w.]+(?:\s*\([^()]*\))?", " ", text)
    depth = 0
    start = 0
    found = set()
    for match in re.finditer(r"[{};]", text):
        char = match.group()
        if depth == 1 and char in "{;":
            declaration = text[start:match.start()].strip()
            m = re.search(r"\b([A-Za-z_$][\w$]*)\s*\([^;{}]*\)\s*(?:throws\s+[\w.,\s]+)?$", declaration)
            prefix = declaration[:m.start()] if m else ""
            if m and prefix.strip() and "=" not in prefix and m.group(1) != path.stem and not re.search(r"\b(if|for|while|switch|catch|new)\b", declaration):
                found.add(m.group(1))
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
        if depth == 1 and char in "{};":
            start = match.end()
    return sorted(found)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("java", type=Path)
    parser.add_argument("rust", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    index = {}
    for path in args.java.rglob("*.java"):
        index.setdefault(path.stem, []).append(path)
    rust = "\n".join(p.read_text(encoding="utf-8", errors="replace") for p in args.rust.rglob("*.rs"))
    lines = ["# Группа 5: инвентаризация методов", "",
             "Автоматический список объявленных непосредственно методов. Совпадение имени — только ориентир, не доказательство переноса.", "",
             "| Java-класс | Методы | Совпадения имён в Rust |", "|---|---|---|"]
    total = hits = 0
    dynamic = sorted(name for name in index
                     if re.match(r"^(Job[A-Z]|EntityAIWork|.*RequestResolver$)", name))
    for name in dict.fromkeys(CLASSES + dynamic):
        paths = index.get(name, [])
        if len(paths) != 1:
            lines.append(f"| `{name}` | TODO: найдено файлов {len(paths)} | — |")
            continue
        found = methods(paths[0])
        matched = [method for method in found if re.search(r"\b" + re.escape(snake(method)) + r"\b", rust)]
        total += len(found)
        hits += len(matched)
        fmt = lambda values: ", ".join(f"`{v}`" for v in values) or "—"
        lines.append(f"| `{name}` | {fmt(found)} | {fmt(matched)} |")
    lines += ["", f"Всего: {total} имён методов; совпадений имён: {hits}. Семантика не подтверждена."]
    # EntityAIWork classes are explicitly outside the current port. Mark each
    # declared method as TODO, not as implemented merely because its name
    # happens to occur in another Rust module.
    lines += ["", "## Статусы методов EntityAIWork", "",
              "Методы перечислены по классу; сами рабочие AI пока не перенесены.", "",
              "| Java-класс | Метод | Статус |", "|---|---|---|"]
    ai_count = 0
    for name in sorted(n for n in index if n.startswith("EntityAIWork")):
        paths = index[name]
        if len(paths) != 1:
            continue
        for method in methods(paths[0]):
            ai_count += 1
            lines.append(f"| `{name}` | `{method}` | TODO(Port): `{name}` не перенесён |")
    lines += ["", f"Статусов AI-методов: {ai_count}."]
    args.output.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
