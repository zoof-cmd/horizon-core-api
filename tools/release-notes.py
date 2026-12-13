#!/usr/bin/env python3
"""Validate a release tag and print exactly its changelog section."""
import re
import sys
from pathlib import Path


def version_in_section(path: str, section: str) -> str:
    text = Path(path).read_text(encoding="utf-8")
    match = re.search(rf"(?ms)^\[{re.escape(section)}\]\s*$\n(.*?)(?=^\[|\Z)", text)
    if not match:
        raise ValueError(f"{path}: missing [{section}]")
    versions = re.findall(r'(?m)^version\s*=\s*"([^"]+)"\s*(?:#.*)?$', match.group(1))
    if len(versions) != 1:
        raise ValueError(f"{path}: expected exactly one version in [{section}]")
    return versions[0]


def main() -> None:
    if len(sys.argv) != 2:
        raise ValueError("expected a vX.Y.Z tag")
    tag = sys.argv[1]
    match = re.fullmatch(r"v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)", tag)
    if not match:
        raise ValueError(f"invalid release tag: {tag}")
    version = tag[1:]
    for path, section in (("mod/horizon-mod.toml", None), ("mod/Cargo.toml", "package")):
        if section is None:
            text = Path(path).read_text(encoding="utf-8")
            first = text.split("[", 1)[0]
            found = re.findall(r'(?m)^version\s*=\s*"([^"]+)"\s*(?:#.*)?$', first)
            if len(found) != 1:
                raise ValueError(f"{path}: expected exactly one top-level version")
            actual = found[0]
        else:
            actual = version_in_section(path, section)
        if actual != version:
            raise ValueError(f"{path}: version {actual} does not match {tag}")
    changelog = Path("CHANGELOG.md").read_text(encoding="utf-8")
    heading = re.compile(rf"(?m)^## \[{re.escape(version)}\] - \d{{4}}-\d{{2}}-\d{{2}}\s*$")
    matches = list(heading.finditer(changelog))
    if len(matches) != 1:
        raise ValueError(f"CHANGELOG.md: expected exactly one section for {version}")
    start = matches[0].start()
    following = re.search(r"(?m)^## ", changelog[matches[0].end():])
    end = matches[0].end() + following.start() if following else len(changelog)
    section = changelog[start:end].strip()
    if not section[len(matches[0].group(0)):].strip():
        raise ValueError("release notes section is empty")
    print(section)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        sys.exit(1)
