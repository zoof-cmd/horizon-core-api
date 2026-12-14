# Группа 6: соответствие Java

| Java-класс | Статус |
| --- | --- |
| `ResearchListener`, `GlobalResearchTree`, `GlobalResearchFactory` | Вендорный разбор данных, подключён reload-listener; игровое применение пока не подключено. |
| `QuestJsonListener`, `QuestTemplate` | Вендорный разбор и reload-listener; игровой менеджер квестов пока не подключён. |
| `LocalResearchFactory`, `LocalResearchTree` | Адаптер записей `NType`/`Data`, дерева и Java-полей; сохранение в колонии и миграция старых записей ещё не подключены. |
| `ResearchManager`, `ResearchEffectManager` | Прогресс назначенных исследователей подключён к 500-тиковому проходу и NBT колонии; эффекты вычисляются по завершённым исследованиям, но игровые модификаторы и автозапуск ещё не подключены. |
| `QuestManager`, обработчики заданий и наград | Логика есть в вендорном крейте; интеграция с игроками, событиями и сохранением отсутствует. |
| `GlobalResearch`, `GlobalResearchBranch`, `GlobalResearchEffect`, `ResearchEffectCategory` | Модели и разбор в вендорном `minecolonies-research::global`. |
| `LocalResearch` | Модель в `minecolonies-research::local`; Java-запись адаптируется в `research_nbt`. |
| `GlobalResearchTreeMessage` | Сетевой протокол глобального дерева не подключён. |
| `ColonyViewResearchManagerViewMessage` | Java-порядок id, dimension и NBT дерева; снимок отправляется подписанным игрокам, клиент хранит его до выгрузки мира. |
| `TryResearchMessage` | Проверяются колония, права, расстояние, университет и требования; оплата из инвентаря игрока и запись исследования объединены транзакцией. Java сначала использует инвентарь университета: это пока не подключено. Сброс и синхронизация интерфейса не подключены. |
| `QuestInstance`, `QuestParsingConstants` | Модели и разбор в `minecolonies-quests`; жизненный цикл в игре не подключён. |
| `RandomQuestTriggerTemplate`, `StateQuestTriggerTemplate`, `CitizenQuestTriggerTemplate`, `UnlockQuestTriggerTemplate`, `QuestReputationTriggerTemplate`, `WorldDifficultyTriggerTemplate` | Разбор и логика в вендорном крейте; события игры не подключены. |
| `BooleanTriggerReturnData`, `CitizenTriggerReturnData` | Представлены в модели результатов вендорного менеджера; игровой адаптер отсутствует. |
| `BreakBlockObjectiveTemplate`, `BuildBuildingObjectiveTemplate`, `DeliveryObjectiveTemplateTemplate`, `DialogueObjectiveTemplateTemplate`, `KillEntityObjectiveTemplateTemplate`, `PlaceBlockObjectiveTemplate`, `ResearchObjectiveTemplate` | Шаблоны в вендорном крейте; игровые события и сохранение прогресса не подключены. |
| `IBreakBlockObjectiveTemplate`, `IBuildingUpgradeObjectiveTemplate`, `IKillEntityObjectiveTemplate`, `IPlaceBlockObjectiveTemplate`, `IResearchObjectiveTemplate` | Java-интерфейсы отдельно не портированы; в Rust используются типизированные варианты целей. |
| `HappinessRewardTemplate`, `ItemRewardTemplate`, `QuestReputationRewardTemplate`, `RaidAdjustmentRewardTemplate`, `RelationshipRewardTemplate`, `ResearchCompleteRewardTemplate`, `SkillRewardTemplate`, `UnlockQuestRewardTemplate` | Вендорные модели наград; применение к игре и защита от повторной выдачи не подключены. |
| `ICitizenQuestSideEffect`, `IQuestSideEffect`, `WorkerIdleSideEffect` | Игровые побочные эффекты не подключены. |
