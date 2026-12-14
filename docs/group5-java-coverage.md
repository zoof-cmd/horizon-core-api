# Группа 5: статус порта жителей

| Java | Статус |
|---|---|
| `CitizenManager.read/write` | Список `citizens` в attachment колонии читается и записывается как список compound; неизвестные теги сохраняются. |
| `CitizenData.serializeNBT/deserializeNBT` | Частично: для нового жителя создаётся NBT из модели; ID, имя и пол читаются из NBT. Полное чтение модели и работа с неизвестными полями не перенесены. Соответствие всех типов требует проверки. |
| `InventoryCitizen.read/write` | Частично: чтение и запись текущего формата NBT сохраняют непустые стеки и их компоненты; семантика слотов, старый формат и подключение к сущности не реализованы. |
| `CitizenData.serializeViewNetworkData` / `CitizenDataView` | Не перенесены. |
| `CitizenData.generateName` / `CitizenNameFile` | Используется существующий `minecolonies-data::names`, но выбирается только английский набор; полное соответствие не проверено. |
| `CitizenManager` лимиты, спавн и респавн | Начальный спавн реализован частично; респавн и лимиты от ратуши не перенесены. |
| `EntityCitizen` связь с `CitizenData` | Есть attachment с идентификаторами колонии и жителя; восстановление связи при загрузке сущности не реализовано. |
| `EntityAIWork*` | Вне текущего объёма. |
| Базовые sleep/food/wander goals | Не перенесены; `horizon-mod-vocab/src/entity/goals.rs` предоставляет `EntityPart::register_goals` и `GoalContext`. |
