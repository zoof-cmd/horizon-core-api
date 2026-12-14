#!/usr/bin/env python3
"""Inventory Java job NBT call sites, including inherited serializers.

This is an audit aid, not a Java parser or a generator of executable codecs.
Run: python3 tools/group5_job_nbt.py JAVA_SOURCE_ROOT
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REGISTRY = ROOT / "examples/ports/minecolonies/src/citizen/job_registry.rs"


def method_body(source, method):
    match = re.search(r"\bpublic\s+(?:final\s+)?(?:CompoundTag|void)\s+" + method + r"\s*\([^)]*\)\s*\{", source)
    if not match:
        return ""
    start = match.end()
    depth = 1
    for index in range(start, len(source)):
        if source[index] == "{":
            depth += 1
        elif source[index] == "}":
            depth -= 1
            if depth == 0:
                return source[start:index]
    raise ValueError(f"unclosed {method}")


def main(root):
    jobs_dir = root / "com/minecolonies/core/colony/jobs"
    files = {p.stem: p for p in jobs_dir.rglob("*.java")}
    sources = {name: path.read_text(encoding="utf-8") for name, path in files.items()}
    constants_file = root / "com/minecolonies/api/util/constant/NbtTagConstants.java"
    constants_text = constants_file.read_text(encoding="utf-8")
    pattern = r'\b(?:String)\s+(\w+)\s*=\s*"([^"]*)"'
    common = dict(re.findall(pattern, constants_text))
    entries = re.findall(r'JobEntry \{ id: "([^"]+)", java_class: "([^"]+)"', REGISTRY.read_text())
    if len(entries) != 51 or len({job for job, _ in entries}) != 51:
        raise ValueError("expected 51 distinct registered jobs")

    rows = []
    for job, cls in entries:
        ancestry = []
        seen = set()
        while cls in sources:
            if cls in seen:
                raise ValueError(f"cyclic inheritance for {job}")
            seen.add(cls)
            text = sources[cls]
            ancestry.append((cls, text))
            declaration = re.search(r"\bclass\s+" + re.escape(cls) + r"\b([^{}]*)\{", text)
            header = declaration.group(1) if declaration else ""
            depth = 0
            outside = []
            for char in header:
                if char == "<":
                    depth += 1
                elif char == ">":
                    depth -= 1
                elif depth == 0:
                    outside.append(char)
            parents = re.findall(r"\bextends\s+(\w+)", "".join(outside))
            if not parents:
                break
            cls = parents[-1]
        if not ancestry or ancestry[-1][0] != "AbstractJob":
            raise ValueError(f"unresolved Java job ancestry: {job}: {cls}")
        local = dict(common)
        for _, text in reversed(ancestry):
            local.update(re.findall(pattern, text))
        found = []
        for name, text in reversed(ancestry):
            for method in ("serializeNBT", "deserializeNBT"):
                body = method_body(text, method)
                # Keep the receiver and access method: e.g. a nested waterTag
                # must not be mistaken for a field of the job's root compound.
                calls = re.findall(
                    r'\b(\w+)\.(put\w*|get(?:String|Int|Long|Boolean|Double|Float|List|Compound|Byte|IntArray)|contains)\s*\(\s*'
                    r'(?:NbtTagConstants\.)?(\w+|"[^"]*")', body)
                calls += [(receiver, f"BlockPosUtil.{op}", key) for op, receiver, key in re.findall(
                    r'\bBlockPosUtil\.(read|write)\s*\(\s*(\w+)\s*,\s*(\w+)', body)]
                for receiver, operation, key in calls:
                    value = key.strip('"') if key.startswith('"') else local.get(key)
                    rendered = f"{name}.{method}: {receiver}.{operation}({key}"
                    if value is not None and value != key:
                        rendered += f' = "{value}"'
                    rendered += ")"
                    if rendered not in found:
                        found.append(rendered)
        rows.append((job, " → ".join(name for name, _ in ancestry), found))

    out = [
        "# Java job NBT: инвентаризация вызовов",
        "",
        "Автоматический список вызовов внутри `serializeNBT` / `deserializeNBT`, включая наследование.",
        "Это кандидаты, не схема NBT: условность, вложенность, конструкторы, фабрики и семантика требуют проверки Java.",
        "Идентификаторы без раскрытого значения и динамические выражения нужно проверять вручную.",
        "",
        "| Регистрация | Наследование | Найденные вызовы |",
        "|---|---|---|",
    ]
    for job, ancestry, found in rows:
        calls = "<br>".join(f"`{v}`" for v in found) or "—"
        out.append(f"| `{job}` | {ancestry} | {calls} |")
    out += ["", f"Регистраций: {len(rows)}.", ""]
    print("\n".join(out), end="")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: group5_job_nbt.py JAVA_SOURCE_ROOT")
    main(Path(sys.argv[1]))
