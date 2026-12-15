"""Manual review of the core/quests/triggers classes."""

P = "minecolonies-quests/src/template.rs::QuestTemplate::parse"
E = "minecolonies-quests/src/manager.rs::QuestManager::eval_trigger"
R = "minecolonies-quests/src/manager.rs::TriggerResult::positive"

REVIEWED = {}


def add(cls, method, status, evidence):
    REVIEWED[(cls, method)] = (status, evidence)


for cls in ("BooleanTriggerReturnData", "CitizenTriggerReturnData"):
    add(cls, "isPositive", "перенесено", R)
    add(cls, "getContent", "частично",
        "minecolonies-quests/src/manager.rs::QuestManager::try_triggers; данные хранятся в enum, а не в Java-обёртке")

for cls, factory in (
    ("CitizenQuestTriggerTemplate", "createStateTrigger"),
    ("QuestReputationTriggerTemplate", "createQuestReputationTrigger"),
    ("RandomQuestTriggerTemplate", "createStateTrigger"),
    ("StateQuestTriggerTemplate", "createStateTrigger"),
    ("UnlockQuestTriggerTemplate", "createUnlockTrigger"),
    ("WorldDifficultyTriggerTemplate", "createDifficultyTrigger"),
):
    add(cls, factory, "частично", f"{P}; JSON разбирается централизованно вместо Java-фабрики")

for cls, limitation in (
    ("CitizenQuestTriggerTemplate", "выбор и сериализация жителей зависят от QuestColony"),
    ("QuestReputationTriggerTemplate", "репутация берётся из Rust-модели колонии"),
    ("RandomQuestTriggerTemplate", "источник случайности предоставляется QuestColony"),
    ("StateQuestTriggerTemplate", "сопоставляется JSON-представление NBT"),
    ("UnlockQuestTriggerTemplate", "отдельная Java-перегрузка без questId не представлена"),
    ("WorldDifficultyTriggerTemplate", "сложность сравнивается строкой"),
):
    add(cls, "canTriggerQuest", "частично", f"{E}; {limitation}")
