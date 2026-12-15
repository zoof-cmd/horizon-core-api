#!/usr/bin/env python3
"""Audit Java SettingsModule producers against the port's building registry."""
import argparse
import json
import re
from pathlib import Path


PRODUCER = re.compile(
    r'new\s+BuildingEntry\.ModuleProducer<>\(\s*"([^"]+)"\s*,'
    r'(?:(?!;).)*?new\s+SettingsModule\(\)(?P<body>(?:(?!;).)*?);',
    re.DOTALL,
)
SETTING = re.compile(
    r"\.with\(\s*([\w.]+)\s*,\s*new\s+(\w+)\s*\(", re.DOTALL
)
FACTORIES = {
    "BoolSetting": 43,
    "StringSetting": 46,
    "BlockSetting": 47,
    "IntSetting": 48,
    "StringSettingWithDesc": 50,
    "GuardPatrolModeSetting": 51,
    "GuardTaskSetting": 52,
    "GuardFollowModeSetting": 53,
    "BeekeeperCollectionSetting": 54,
    "CrafterRecipeSetting": 55,
    "BuilderModeSetting": 56,
    "DynamicTreesSetting": 57,
    "RecipeSetting": 59,
}


def registry(path: Path) -> dict:
    text = path.read_text()
    start = text.index('r##"') + 4
    end = text.rindex('"##')
    return json.loads(text[start:end])


def java_key(java_root: Path, reference: str, cls: str) -> str:
    owner, field = reference.rsplit(".", 1)
    candidates = list(java_root.rglob(f"{owner}.java"))
    if len(candidates) != 1:
        raise ValueError(f"{reference}: expected one Java class, got {len(candidates)}")
    text = candidates[0].read_text()
    match = re.search(
        rf"\b{re.escape(field)}\s*=\s*new\s+SettingKey<>\(\s*(\w+)\.class\s*,"
        r'\s*new\s+ResourceLocation\([^,]+,\s*"([^"]+)"\s*\)',
        text,
    )
    if match is None:
        raise ValueError(f"{reference}: cannot resolve SettingKey")
    if match.group(1) != cls:
        raise ValueError(f"{reference}: Java key expects {match.group(1)}, producer uses {cls}")
    return "minecolonies:" + match.group(2)


def extract(java: Path, definitions: Path, java_root: Path) -> dict[str, list[dict]]:
    source = java.read_text()
    entries = {entry["key"]: entry for entry in registry(definitions)["modules"]}
    result = {}
    for match in PRODUCER.finditer(source):
        name = match.group(1)
        java_settings = SETTING.findall(match.group("body"))
        data = entries.get(name)
        if data is None or data.get("kind") != "SettingsModule":
            raise ValueError(f"{name}: missing or wrong registry module")
        definitions_for_module = data.get("settings", [])
        if len(java_settings) != len(definitions_for_module):
            raise ValueError(
                f"{name}: Java has {len(java_settings)} settings; "
                f"registry has {len(definitions_for_module)}"
            )
        settings = []
        for (reference, cls), definition in zip(java_settings, definitions_for_module):
            if cls not in FACTORIES:
                raise ValueError(f"{name}: unsupported Java setting {cls}")
            resolved = java_key(java_root, reference, cls)
            if definition["key"] != resolved:
                raise ValueError(f"{name}: {reference} is {resolved}, not {definition['key']}")
            settings.append({
                "key": definition["key"],
                "java_key": reference,
                "java_class": cls,
                "factory_id": FACTORIES[cls],
                "default": {k: v for k, v in definition.items() if k != "key"},
            })
        result[name] = settings
    expected = {
        name for name, entry in entries.items() if entry.get("kind") == "SettingsModule"
    }
    if result.keys() != expected:
        raise ValueError(f"producer mismatch: missing={sorted(expected - result.keys())}")
    return result


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("java", type=Path, help="Java BuildingModules.java")
    parser.add_argument("registry", type=Path, help="generated buildings_json.rs")
    parser.add_argument("java_root", type=Path, help="Java source root")
    args = parser.parse_args()
    print(json.dumps(extract(args.java, args.registry, args.java_root), ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
