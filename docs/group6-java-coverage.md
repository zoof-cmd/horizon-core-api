# Группа 6: соответствие Java

Полная автоматическая инвентаризация методов и подтверждённые частичные
статусы — в `group6-java-methods.md`; непроверенные методы не считаются
перенесёнными только из-за совпадения имён.

| Java-класс | Статус |
| --- | --- |
| `ResearchListener`, `GlobalResearchTree`, `GlobalResearchFactory` | Вендорный разбор данных, подключён reload-listener; игровое применение пока не подключено. |
| `QuestJsonListener`, `QuestTemplate` | Вендорный разбор и reload-listener; шаблоны используются при тике квестов. |
| `LocalResearchFactory`, `LocalResearchTree` | Адаптер записей `NType`/`Data`, дерева и Java-полей; сохранение в колонии и миграция старых записей ещё не подключены. |
| `ResearchManager`, `ResearchEffectManager` | Прогресс назначенных исследователей подключён к 500-тиковому проходу и NBT колонии; эффекты вычисляются по завершённым исследованиям, но игровые модификаторы и автозапуск ещё не подключены. |
| `QuestManager`, обработчики заданий и наград | 500-тиковый проход, триггеры и Java NBT подключены; взаимодействие с гражданином открывает диалог BlockUI, ответы обрабатываются сервером. Часть событий целей ещё не подключена. |
| `GlobalResearch`, `GlobalResearchBranch`, `GlobalResearchEffect`, `ResearchEffectCategory` | Модели и разбор в вендорном `minecolonies-research::global`. |
| `LocalResearch` | Модель в `minecolonies-research::local`; Java-запись адаптируется в `research_nbt`. |
| `GlobalResearchTreeMessage` | Сетевой протокол глобального дерева не подключён. |
| `ColonyViewResearchManagerViewMessage` | Java-порядок id, dimension и NBT дерева; снимок отправляется подписанным игрокам, клиент хранит его до выгрузки мира. |
| `TryResearchMessage` | Проверяются колония, права, расстояние, университет и требования; оплата из инвентаря игрока и запись исследования объединены транзакцией. Java сначала использует инвентарь университета: это пока не подключено. Сброс и синхронизация интерфейса не подключены. |
| `QuestInstance`, `QuestParsingConstants` | Модели и разбор в `minecolonies-quests`; открытие, ответы и сохранение прогресса подключены. |
| `RandomQuestTriggerTemplate`, `StateQuestTriggerTemplate`, `CitizenQuestTriggerTemplate`, `UnlockQuestTriggerTemplate`, `QuestReputationTriggerTemplate`, `WorldDifficultyTriggerTemplate` | Вычисляются на тике через снимок колонии, граждан и генератор мира. TODO(Port) группа 5: обновление `colonyday` и обработка диалогов. |
| `BooleanTriggerReturnData`, `CitizenTriggerReturnData` | Представлены в модели результатов вендорного менеджера; игровой адаптер отсутствует. |
| `BreakBlockObjectiveTemplate`, `BuildBuildingObjectiveTemplate`, `DeliveryObjectiveTemplateTemplate`, `DialogueObjectiveTemplateTemplate`, `KillEntityObjectiveTemplateTemplate`, `PlaceBlockObjectiveTemplate`, `ResearchObjectiveTemplate` | Шаблоны в вендорном крейте; игровые события и сохранение прогресса не подключены. |
| `IBreakBlockObjectiveTemplate`, `IBuildingUpgradeObjectiveTemplate`, `IKillEntityObjectiveTemplate`, `IPlaceBlockObjectiveTemplate`, `IResearchObjectiveTemplate` | Java-интерфейсы отдельно не портированы; в Rust используются типизированные варианты целей. |
| `HappinessRewardTemplate`, `ItemRewardTemplate`, `QuestReputationRewardTemplate`, `RaidAdjustmentRewardTemplate`, `RelationshipRewardTemplate`, `ResearchCompleteRewardTemplate`, `SkillRewardTemplate`, `UnlockQuestRewardTemplate` | Модели наград, очередь и транзакционная выдача поддерживаемых предметов и навыков; неподключённые потребители сохраняются отложенно. |
| `ICitizenQuestSideEffect`, `IQuestSideEffect`, `WorkerIdleSideEffect` | Игровые побочные эффекты не подключены. |

Очередь `horizon:pending_quest_rewards` сохраняет адресата и параметры наград.
Предметы выдаются только полностью, транзакционно с удалением записи.
Все строки SNBT встроенных наград перечислены в `group6-quest-snbt.md` и
конвертируются при загрузке: зелье в `minecraft:potion_contents`, вложенные
нестандартные поля — в `minecraft:custom_data` по семантике Java `setTag`.
TODO(Port) группа 6: неизвестный SNBT сторонних датапаков остаётся в очереди;
публичный API не предоставляет полной миграции старых тегов в компоненты 26.3.
Навыки применяются к сохранённому жителю; счастье
и отношения жителей остаются в очереди: TODO(Port) группа 5; изменение рейдов — группа 7; завершение
исследования — группа 6. Репутация и разблокировка управляются QuestManager.
События уничтожения блока игроком, смерти моба и успешной установки предметов
для четырёх встроенных целей передаются квестам. TODO(Port) группа 6:
установка блоков из сторонних датапаков и завершение исследования
пока не передаются целям квестов. Для построек есть
`quest_runtime::on_building_level_changed`; TODO(Port) группа 4: вызывать его
после завершения строительства или улучшения здания, в той же транзакции.

Для доставки серверный `quest_runtime::respond_dialogue` формирует и целиком
проверяет план изъятия, затем списание и NBT колонии записываются в одной
транзакции. Окно диалога проверяет права, дистанцию, гражданина и актуальность
серверной сессии перед вызовом обработчика. Окно поддерживает до четырёх
ответов (максимум во встроенных квестах); сторонний диалог с большим числом
ответов не открывается. Полный сценарий в запущенной игре ещё не проверен.

## Потребители исследовательских эффектов

`research_effects::snapshot` регистрирует все категории из активных датапаков,
включая эффекты без завершённого исследования со значением 0; завершённые
исследования дают сильнейшее значение как `ResearchEffectManager`. Значения
пока не применяются автоматически к следующим подсистемам:

| Эффекты из `researches/effects` | Незавершённый потребитель |
| --- | --- |
| `blockhut*`, `buildermodeunlock`, `assistanthammerunlock` | TODO(Port) группа 4: доступность и режимы зданий/строителя. |
| `citizencapaddition`, `citizeninvslotsaddition`, `happinessmultiplier`, здоровье, насыщение, скорость и обучение жителей | TODO(Port) группа 5: модификаторы граждан и профессий. |
| добыча, фермерство, рыбалка, плантации, переработка и рабочие разблокировки | TODO(Port) группа 5: соответствующие профессии и рабочие операции. |
| броня, урон, стрелы, блокирование, лечение, отступление и способности стражи | TODO(Port) группа 7: стража и боевая система. |
| `recipemodeunlock`, `recipesmultiplier`, `minimumstockmultiplier` | TODO(Port) группа 6: рецепты и экономика. |
| прочие категории и категории сторонних датапаков | TODO(Port) группа 8: определить и подключить конкретного потребителя; значение остаётся доступным через реестр. |
