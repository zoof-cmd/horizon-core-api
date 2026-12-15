#!/usr/bin/env python3
"""Inventory group 6 Java methods; never infer port status from a name match."""
import argparse
from collections import Counter
from pathlib import Path

from group5_methods import methods
from group6_review_research import REVIEWED as RESEARCH_REVIEWED
from group6_review_quest_triggers import REVIEWED as QUEST_TRIGGERS_REVIEWED

TREES = (
    "api/colony/requestsystem", "core/colony/requestsystem",
    "api/crafting", "core/colony/crafting", "core/recipes",
    "api/research", "core/research", "api/quests", "core/quests",
    "apiimp/initializer",
)
EXTRA = (
    "core/datalistener/ResearchListener.java",
    "core/datalistener/QuestJsonListener.java",
    "core/colony/managers/ResearchManager.java",
    "core/event/QuestObjectiveEventHandler.java",
    "core/network/messages/server/colony/InteractionResponse.java",
    "core/network/messages/server/colony/building/university/TryResearchMessage.java",
    "core/network/messages/client/colony/ColonyViewResearchManagerViewMessage.java",
)
# Explicitly reviewed connections only. Other methods are not claimed absent or
# complete: they require human verification, including overloads.
STATUS = {
    ("QuestManager", "onColonyTick"): ("частично", "quest_runtime.rs: tick/advance; диалоги и события частичны"),
    ("QuestManager", "serializeNBT"): ("частично", "quest_nbt.rs: save; неизвестные поля сохраняются"),
    ("QuestManager", "deserializeNBT"): ("частично", "quest_nbt.rs: load; повреждённые данные отклоняются"),
    ("QuestInstance", "serializeNBT"): ("частично", "quest_nbt.rs: save; представление целей ограничено"),
    ("QuestInstance", "deserializeNBT"): ("частично", "quest_nbt.rs: load; представление целей ограничено"),
    ("DeliveryObjectiveTemplateTemplate", "hasItem"): ("частично", "quest_delivery.rs: count; неподдерживаемый SNBT отклоняется"),
    ("DeliveryObjectiveTemplateTemplate", "tryDiscountItem"): ("частично", "quest_delivery.rs: take/extract; транзакция в respond_dialogue"),
    ("InteractionResponse", "onExecute"): ("частично", "quest_dialogue.rs: register; требуется игровая проверка"),
    ("InteractionResponse", "toBytesOverride"): ("частично", "quest_dialogue.rs: InteractionResponse; порядок полей"),
    ("InteractionResponse", "fromBytesOverride"): ("частично", "quest_dialogue.rs: InteractionResponse; порядок полей"),
    ("QuestObjectiveEventHandler", "on"): ("частично", "quest_runtime.rs: block_destroyed/mob_died/QuestPlacement; не все события подключены"),
}
STATUS.update(RESEARCH_REVIEWED)
STATUS.update(QUEST_TRIGGERS_REVIEWED)


def inventory(root):
    paths = set()
    for tree in TREES:
        paths.update((root / tree).rglob("*.java"))
    for name in EXTRA:
        path = root / name
        if path.is_file():
            paths.add(path)
    return sorted(paths)


def render(root):
    lines = [
        "# Группа 6: инвентаризация методов Java", "",
        "Создано `tools/group6_methods.py`; охват — пакеты запросов, рецептов, исследований,",
        "квестов, инициализаторов и перечисленные сетевые/событийные классы.", "",
        "**Не проверено** не означает отсутствие переноса: совпадение имён не доказывает",
        "совместимость. `частично` указывает на проверенный фрагмент, не на полную Java-паритетность.",
        "Пути Rust в основаниях относительны `examples/ports/minecolonies/src/`.",
        "Перегрузки с одинаковым именем объединены; вложенные классы и конструкторы не перечисляются.", "",
        "| Java-файл | Метод | Статус | Основание / ограничение |",
        "|---|---|---|---|",
    ]
    counts = Counter()
    for path in inventory(root):
        relative = path.relative_to(root).as_posix()
        for method in methods(path):
            status, evidence = STATUS.get((path.stem, method), ("не проверено", "требуется сверка реализации"))
            counts[status] += 1
            lines.append(f"| `{relative}` | `{method}` | {status} | {evidence} |")
    lines += ["", f"Итого: {sum(counts.values())}; сверено: {sum(counts.values()) - counts['не проверено']}; не проверено: {counts['не проверено']}.", ""]
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("java", type=Path, help="путь к src/main/java/com/minecolonies")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    if not (args.java / "core/quests/QuestManager.java").is_file():
        parser.error("java должен указывать на src/main/java/com/minecolonies")
    args.output.write_text(render(args.java), encoding="utf-8")


if __name__ == "__main__":
    main()
