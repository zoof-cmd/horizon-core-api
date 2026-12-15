# Различия расчёта ресурсов Structurize

- По явному требованию порта двойная плита требует две плиты. Java
  `BlockUtils.getItemStackFromBlockState` возвращает один предмет независимо
  от `type=double`. Распознавание пока основано на имени блока (`*_slab` или
  `slab`) и свойстве `type`; нестандартные имена модовых плит не распознаются.
  `TODO(Library) handlers.rs::Handler::required_items`: SDK не раскрывает
  принадлежность произвольного блока к классу `SlabBlock`.

## Проверенные примеры `getRequiredItems`

Таблица отражает только проверенные сценарии, а не полную эквивалентность
для произвольных модов и данных NBT.

| Обработчик | Проверенный сценарий |
|---|---|
| Air | совпадает: без предметов |
| SolidSubstitution | совпадает: замещающий блок |
| Substitution | совпадает: бесплатно при fancy, иначе маркер |
| BlockTagSubstitution | совпадает: отсутствующая замена |
| BlackListedBlock | совпадает: без предметов |
| FluidSubstitution | совпадает: бесплатная вода |
| Fire | совпадает: огниво |
| BlockGrassPath | совпадает: земля |
| Grass | совпадает: земля при fancy |
| Door | совпадает: нижняя и верхняя половины |
| Bed | совпадает: изножье и изголовье |
| DoublePlant | совпадает: предмет для верхней половины |
| SpecialBlockPlacementAttempt | совпадает: без предметов |
| FlowerPot | совпадает: горшок и папоротник |
| HopperClientLag | совпадает: предмет воронки |
| DripStoneBlock | совпадает: предмет |
| FallingBlock | совпадает: предмет при наличии опоры |
| Banner | совпадает: отсутствующий в мире флаг |
| DoBlock | совпадает: без NBT |
| DoDoorBlock | совпадает: верхняя половина без NBT |
| Container | совпадает: предмет и содержимое NBT |
| GeneralBlock | совпадает для обычного блока; двойная плита изменена по требованию |

## Окно ресурсов

- `TODO(Library) placement.rs::ServerWorld::dimension_fluid`: Java сначала
  берёт default fluid шумового генератора; SDK не предоставляет эту настройку.
  Используется запасной вариант по `water_evaporates` (вода или лава).
- `TODO(Library) placement.rs::ServerWorld::has_entity_at`: `level_entities_in`
  SDK не возвращает рамки и картины, поэтому нельзя надёжно проверить, есть
  ли уже такая сущность на позиции в мире.
- `TODO(Library) placement.rs::entity_class`: Java сравнивает runtime-классы
  сущностей с учётом наследования; SDK выдаёт только registry key, поэтому
  неизвестные модовые типы не классифицируются наугад.
- `TODO(Library) block_item_registry.rs::crop_item`: SDK предоставляет hook
  clone-item, но не вызов `CropBlock.getCloneItemStack` для произвольного
  состояния; неизвестные культуры используют зарегистрированный block item.
  Сканер окна использует таблицу для известных ванильных культур.
- `TODO(Library) handlers.rs::Handler::for_state` и
  `resource_rules.rs::ResourceRules::{is_falling,is_container,is_materially_textured}`:
  SDK не раскрывает принадлежность к Java-классам и интерфейсам обработчиков;
  свойства и теги не определяют все сторонние реализации.
- `TODO(Library) resource_rules.rs::ResourceRules::{can_float_in_air,is_weak_solid,is_good_floor}`:
  Java проверяет `canSurvive` с null-world, случайные тики и идентичность
  `Shapes.block()`; API outline с пустым getter не эквивалентно этим вызовам.
- `TODO(Library) resource_rules.rs::ResourceRules::{is_liquid_only,is_builder_undestroyable}`:
  состояние жидкости не отличает waterlogged-блок от `LiquidBlock`; SDK также
  не раскрывает интерфейс `IBuilderUndestroyable`.
- `TODO(Library) rules.rs::BlockRules::items_in_block_entity`: Java создаёт
  block entity вне мира и перечисляет его item capabilities, чего SDK не
  предоставляет; обрабатывается только NBT-список `Items`.
- `TODO(Library) rules.rs::BlockRules::flower_pot_content`: SDK не раскрывает
  `FlowerPotBlock.getContent` для произвольных модовых горшков.
- `TODO(Port) rules.rs::BlockRules::materialized_item`: фабрика предметов
  Domum Ornamentum не подключена; копирование `textureData` не является
  полноценной заменой.
- Распознавание классов блоков пока использует `HeuristicRules`; предметы
  обычных блоков и теги `structurize:blueprint_blacklist`, `minecraft:dirt`,
  `minecolonies:decoblocks` разрешаются через
  реестр и загруженные теги, наличие жидкости и её источник — через состояние
  жидкости SDK. Для модовых блоков всё ещё
  возможны отличия. NBT предметов учитывается при суммировании, но
  в значках окна пока не отображается. Имя выводится через `getHoverName`
  для базового предмета; имя и внешний вид из компонентов пока не сохранены.
- Чертежи со стойками, вагонетками и лодками проверяют сущности мира и
  учитывают их содержимое. Для рамок SDK не предоставляет поиск; сканер
  сообщает об ошибке вместо неполного или удвоенного списка ресурсов.
- Список запрашивается при открытии окна и не пересчитывается автоматически
  при изменении мира или стиля.
- Порт списка BlockUI создаёт и переиспользует строки шаблона, поддерживает
  обрезку и колесо мыши; Java-возможности `shouldUpdate`, `modifyRowSize`,
  перетаскивание полосы прокрутки и обновление поставщика каждый тик ещё не
  перенесены. Поставщик здесь заполняет снимок списка.
