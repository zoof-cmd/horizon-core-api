# Группа 5: статус порта жителей

| Java | Статус |
|---|---|
| `CitizenManager.read/write` | Список `citizens` в attachment колонии читается и записывается как список compound; неизвестные теги сохраняются. |
| `CitizenData.serializeNBT/deserializeNBT` | Частично: добавлен адаптер чтения полей имеющейся модели, UUID и инвентаря с сохранением исходного NBT. Он ещё не подключён к жизненному циклу и не восстанавливает обработчики чата, старые навыки или неизвестные болезни; обратная запись изменений модели не реализована. |
| `InventoryCitizen.read/write` | Частично: чтение и запись текущего формата NBT сохраняют непустые стеки и их компоненты; семантика слотов, старый формат и подключение к сущности не реализованы. |
| `CitizenData.serializeViewNetworkData` / `CitizenDataView` | Не перенесены. |
| `CitizenData.generateName` / `CitizenNameFile` | Выбор встроенного набора по NBT `namestyle`, fallback на `default`, генерация через `minecolonies-data::names`. Перезагрузка datapack и пользовательские наборы не подключены; полное соответствие генератора не проверено. |
| `CitizenManager` лимиты, спавн и респавн | Начальный спавн реализован частично; интервал учитывает `buildingLevel` ратуши. Настройка MOVE_IN, респавн и лимиты не перенесены. |
| `EntityCitizen` связь с `CitizenData` | Есть attachment с идентификаторами колонии и жителя; восстановление связи при загрузке сущности не реализовано. |
| `EntityAIWork*` | Вне текущего объёма. |
| Базовые sleep/food/wander goals | Не перенесены; `horizon-mod-vocab/src/entity/goals.rs` предоставляет `EntityPart::register_goals` и `GoalContext`. |
