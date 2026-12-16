# Пробелы библиотеки Horizon по пометкам `TODO(Library)`

## Группа 7: рейдеры и яйца призыва

- `crates/horizon-mod-vocab/src/host/living.rs::living_set_attribute_base` меняет
  только уже существующий атрибут. Java `RaidMobUtils::MOB_ATTACK_DAMAGE`
  требует отдельный `minecolonies:mc_mob_damage`; на шаблоне зомби его нельзя
  добавить этим методом. Применение `minecraft:attack_damage` к лагерным
  существам — приближение, а не Java-боевой урон.
- `crates/horizon-mod-vocab/src/host/levels.rs::level_spawn_mob` создаёт моба,
  но не выполняет действия яйца с блоком спавнера и не применяет EntityTag
  предмета. Обработчик яиц группы 7 пока поддерживает только клик по блоку;
  остальные расхождения описаны в `docs/registry-audit-minecolonies.md`.
- `crates/horizon-mod-vocab/src/host/levels.rs::level_spawn_mob` всегда вызывает
  `finalize_spawn` и ванильную финализацию, тогда как Java
  `RaiderMobUtils::spawn` создаёт рейдера напрямую через `EntityType.create`.
  Для точного пути требуется создание моба без финализации.
- `crates/horizon-mod-vocab/src/host/block_states.rs::block_state_solid_render`
  сообщает непрозрачный полный куб, а Java `BlockPosUtil.SOLID_AIR_POS_SELECTOR`
  проверяет `BlockState.isSolid()`. Поиск места рейда поэтому консервативно
  отклоняет часть пригодных блоков (например стекло); нужен именно `isSolid`.
  Для неудачи `ItemScrollGuardHelp` нужен также вариант без `finalizeSpawn`:
  Java создаёт ламу через `EntityType.create`, тогда как `level_spawn_mob`
  выполняет инициализацию спавна.

Сводка собрана по `git grep -n "TODO(Library)" -- examples/ports docs` на ветке
`feature/port-minecolonies` (61 пометка в коде портов и 188 упоминаний в
документации; повторяющиеся строки таблиц реестра сведены в одну группу).

Источник SDK: `/tmp/hsrc/horizon-83fb8bb/crates`. Для каждой группы указан файл,
который существует в этом дереве, и чего в нём не хватает. Пометки, которые
указывают на файлы самого порта или на Java-классы вместо функции движка,
вынесены в раздел «Неверные пометки».

Групп: **17**.

| № | Группа | Ключевая функция движка |
|---|--------|--------------------------|
| 1 | Межизмеренческие вложения | `horizon-mod-vocab/src/host/mod_state.rs::attachment_query` |
| 2 | Состояние блока, формы и классы блоков | `horizon-mod-vocab/src/host/block_states.rs::item_block` |
| 3 | `state_for_placement`: игрок, клиент, установщик без игрока | `horizon-mod-vocab/src/hooks/state_for_placement.rs` |
| 4 | Навигация: `PathJobRandomPos` | `horizon-mod-vocab/src/host/mobs.rs::mob_goal`/`move_to` |
| 5 | Объявление контента: `BlockProperties`, `state_properties`, `check_block`, `Plan` | `horizon-mod-vocab/src/content/content_declarations.rs` |
| 6 | Операции уровня: `level_clip` (жидкости), `mayInteract`, `dimension_fluid`, `bone_meal` | `horizon-mod-vocab/src/host/levels.rs` |
| 7 | Погода, биом, небо и колония из `random_tick` | `horizon-mod-vocab/src/world/types.rs::LevelHost` |
| 8 | Еда и эффекты: `FoodProperties`, тара, лечение | `horizon-mod-vocab/src/host/items.rs::item_default_component` |
| 9 | `level_spawn_item`: раскладка дропа | `horizon-mod-vocab/src/host/levels.rs::level_spawn_item` |
| 10 | `level_level_event`: исключить нажавшего игрока | `horizon-mod-vocab/src/host/levels.rs::level_level_event` |
| 11 | `level_send_particles`: распределение частиц | `horizon-mod-vocab/src/host/levels.rs::level_send_particles` |
| 12 | Отменяемые throw/pickup | `horizon-mod-vocab/src/hooks/item_toss.rs`, `hooks/item_picked_up.rs` |
| 13 | Сущности и контейнеры: классы, поиск, слоты меню | `horizon-mod-vocab/src/item/menu.rs::MenuSlotContext` |
| 14 | Хуки блоков и уведомления модов | `horizon-mod-vocab/src/hooks/player_break_speed.rs` |
| 15 | Чертежи: пакеты, превью, обработчики | `horizon-mod-vocab/src/host/resources.rs` |
| 16 | Предметы: подсказки, спавн-яйца, прочее | `horizon-client/src/block_entity_item.rs::spawn_egg_type` |
| 17 | Исследования жителей: максимальный запас воздуха и настройки пути | `horizon-mod-vocab/src/host/entities.rs::entity_max_air_supply`, `host/mobs.rs::mob_move_to` |

## 17. Максимальный воздух и настройки навигации жителей

`host/entities.rs::entity_max_air_supply` позволяет прочитать максимум, но нет операции
его изменения для Java-эффекта `MORE_AIR` (`CitizenData.applyResearchEffects`).
`host/mobs.rs::mob_move_to` не предоставляет Java-настройки поиска пути для железных
дорог и продвинутого лазания (`RAILS`, `VINES`). Поэтому эти три эффекта не применяются.

---

## 1. Межизмеренческие вложения

**Движок.** `crates/horizon-mod-vocab/src/host/mod_state.rs:12` —
`ModStateHost::attachment_query(namespace, name)` возвращает батч по текущему
измерению хоста; `crates/horizon-mod-runtime/src/attachments.rs:364`
(`AttachmentType`), `:406` (`AttachmentType::get`) принимает только
`Holder::Level`. Клиент: `crates/horizon-client/src/game/modding/mod_api_host.rs:208`
(`Game::attachment_slot` берёт `self.world`), `crates/horizon-client/src/game/modding/attachment_index/mod.rs:33`
(`attachment_query` смотрит только `self.dim`). Список уровней есть:
`crates/horizon-mod-vocab/src/host/services.rs:303` (`list_levels`).

**Что добавить.** Чтение и запись scoped-вложения по явному `LevelRef`
(`AttachmentHolder::Level(LevelRef)`), а не по текущему измерению, чтобы колония
в Overworld была видна из Нижнего мира и Энда. Плюс чтение настройки мода
`allowOtherDimColonies` и типа измерения Overworld.

**Места порта.**
- `examples/ports/minecolonies/src/colony_creation.rs:5`
- `examples/ports/minecolonies/src/colony_manager.rs:471`
- `examples/ports/minecolonies/src/townhall_manage.rs:125`
- `examples/ports/minecolonies/src/items/scrolls.rs:65`
- `examples/ports/minecolonies/src/build_tool_placement.rs:93` (настройка и тип измерения)
- `docs/registry-audit-minecolonies.md:421`, `:422`

## 2. Состояние блока, формы и классы блоков

**Движок.** `crates/horizon-mod-vocab/src/host/block_states.rs:56`
(`item_block` — блок по предмету, без класса `CropBlock`/`StemBlock`), `:123`
(`block_state_replaceable` — без контекста размещения), `:128`
(`block_state_destroy_speed`), `crates/horizon-mod-vocab/src/host/levels.rs:747`
(`level_collision_boxes` — мировые боксы под пустым контекстом), `:540`
(`level_block_shape`, но interaction/visual/occlusion/support-формы не выдаются),
`crates/horizon-mod-vocab/src/world/types.rs:1549` (`LevelHost::block_state`/`state_block`).

**Что добавить.** Класс блока (`CropBlock`, `StemBlock`, `SlabBlock`, `FurnaceBlock`,
`FallingBlock`/`Fallable`, `BaseEntityBlock`, `FlowerPotBlock`, `BannerBlock`,
`IBuilderUndestroyable`, `IMateriallyTexturedBlock`) вместо вывода из имени;
`legacySolid` как свойство состояния и `Shapes.block()`-идентичность;
`isFaceSturdy` и `canBeReplaced(context)`; поддержка опорной формы
(`getBlockSupportShape`) и пустой collision-формы по условию (сканер в руке);
ингредиент рецепта, перечисляющий культуры/стебли.

**Места порта.**
- `examples/ports/minecolonies/src/building_modules/furnace.rs` — сейчас
  распознаётся только `minecraft:furnace`, а Java принимает все подклассы
  `FurnaceBlock`.
- `examples/ports/structurize/src/block_item_registry.rs:40`
- `examples/ports/structurize/src/structurize-placement/src/handlers.rs:346`, `:597`
- `examples/ports/structurize/src/structurize-placement/src/rules.rs:104`
- `examples/ports/structurize/src/resource_rules.rs:90`, `:97`, `:122`, `:128`
- `examples/ports/minecolonies/src/items/bread.rs:52`
- `examples/ports/minecolonies/src/items/scrolls.rs:133`
- `examples/ports/minecolonies/src/items/chief_sword.rs`: `entity_kind` даёт ID,
  но не проверку наследования от `AbstractEntityMinecoloniesRaider` для чужих типов.
- `examples/ports/minecolonies/src/build_request.rs:61` (`AbstractBlockHut`/`DirectionalBlock`)
- `examples/ports/minecolonies/src/construction_tape.rs:203`
- `examples/ports/minecolonies/src/blocks/gates.rs:222`, `:200`
- `examples/ports/minecolonies/src/blocks/barrel_be.rs:82`
- `docs/registry-audit-minecolonies.md:456`, `:469`, `:489`
- `docs/structurize-resource-discrepancies.md:51`, `:55`, `:59`, `:62`, `:65`, `:68`
- `docs/group4-java-coverage.md:46`, `:121`
- `docs/minecolonies-workorders-audit.md:18`

## 3. `state_for_placement`: игрок, клиент, установщик без игрока

**Движок.** `crates/horizon-mod-vocab/src/hooks/state_for_placement.rs:35` —
хук существует, но `crates/horizon-mod-vocab/src/world/snapshots.rs:9`
(`PlacementContext`) не содержит ни игрока, ни флага клиентской стороны, ни
признака «установщик без игрока»; `yaw` равен 0 для раздатчика и клиента.

**Что добавить.** В `PlacementContext`: `Option<PlayerRef>`, сторону
(клиент/сервер) и явный признак `DirectionalPlaceContext` (установка без
игрока), чтобы Java-ветки «игрок в creative → предупреждение» и «без игрока →
north» стали различимы.

**Места порта.**
- `examples/ports/minecolonies/src/blocks/hut.rs:76`
- `examples/ports/minecolonies/src/blocks/half_hut.rs:26`
- `examples/ports/minecolonies/src/items/crop.rs:164`
- `examples/ports/minecolonies/src/blocks/gates.rs:200`
- `docs/registry-audit-minecolonies.md:354`–`:357`, `:359`, `:363`–`:414`, `:463`, `:464`

## 4. Навигация: `PathJobRandomPos`

**Движок.** `crates/horizon-mod-vocab/src/host/mobs.rs` — есть
`mob_goal`/`mob_is_done`/`mob_navigation_speed`/`move_to` (`host/entities.rs`), но
нет пути, учитывающего здание, двери и проходимость, и нет выбора случайной
позиции в радиусе с проверкой достижимости.

**Что добавить.** Аналог `PathJobRandomPos` (случайная достижимая точка в
радиусе, с учётом постройки) и `walkToPos` с прибытием по пути, а не по прямой
точке.

**Места порта.**
- `examples/ports/minecolonies/src/citizen/worker_runtime.rs` — подход строителя
  к мастерской через `mob_move_to`; нужны границы здания и Java-проверка прибытия.
- `examples/ports/minecolonies/src/citizen/wander.rs:62`
- `examples/ports/minecolonies/src/citizen/sleep.rs:204`
- `docs/group5-java-coverage.md:42`, `:43`

## 5. Объявление контента: `BlockProperties`, `state_properties`, `check_block`, `Plan`

**Движок.** `crates/horizon-mod-vocab/src/content/content_declarations.rs:11`
(`BlockProperties`), `:94` (`BlockShapes`), `:197` (`Block`), `:218`
(`state_properties`); `crates/horizon-mod-package/src/content.rs:131`
(`BlockProperties` пакета), `:1738` (`check_block`); конвертация —
`crates/horizon-gameplay/src/api_values/content_declarations.rs::TryIntoEngine`;
план контента — `crates/horizon-client/src/mod_content.rs:1006` (`Plan`, `new`
отвергает переобъявление свойства шаблона с другим доменом).

**Что добавить.** Поля `is_redstone_conductor`, `is_valid_spawn`,
`force_solid_off`, `propagates_skylight_down`, `render_shape` (невидимость по
состоянию `open`) и их конвертацию в `TryIntoEngine`; удаление лишних
унаследованных состояний шаблона (wheat `age 7`); допуск `wall_block` для
`StandingAndWallBlockItem` (баннеры); допуск бесконечной `explosion_resistance`
в `check_block`; смена домена свойства в `Plan`.

**Места порта.**
- `examples/ports/minecolonies/src/registry.rs:426`, `:559`, `:628`, `:693`, `:729`
- `examples/ports/domum_ornamentum/src/registry.rs:599`, `:675`, `:682`, `:697`, `:735`
- `examples/ports/structurize/src/registry.rs:47`
- `examples/ports/minecolonies/src/items/crop.rs:83`
- `docs/registry-audit-minecolonies.md:460`, `:461`, `:462`, `:463`, `:464`, `:473`, `:474`, `:475`

## 6. Операции уровня: `level_clip` (жидкости), `mayInteract`, `dimension_fluid`, `bone_meal`

**Движок.** `crates/horizon-mod-vocab/src/host/levels.rs:559` (`level_clip`),
`crates/horizon-mod-vocab/src/world/types.rs:1227` (`ClipFluid` — единственный
вариант `None`), `crates/horizon-mod-vocab/src/host/levels.rs:1922`
(`level_bone_meal` — только логика раздатчика, без игрока и предмета).

**Что добавить.** `ClipFluid::Source`/`Any` и результат попадания в жидкость в
`ClipHit`; `Level.mayInteract(player, pos)` с защитой спавна; дефолтная
жидкость генератора (`NoiseBasedChunkGenerator`); `BoneMealItem.applyBonemeal`
от игрока с расходом и хуком. Компост временно использует `level_bone_meal`:
у него отсутствует игрок в контексте и результат сообщает о росте, а не о
допустимости применения; событие роста также использует параметры раздатчика.

**Места порта.**
- `examples/ports/minecolonies/src/items/bottle.rs:63`, `:65`
- `examples/ports/minecolonies/src/items/compost.rs` (ванильная ветка применения)
- `examples/ports/structurize/src/placement.rs:133`
- `docs/registry-audit-minecolonies.md:180`, `:492`
- `docs/structurize-resource-discrepancies.md:42`

## 7. Погода, биом, небо и колония из `random_tick`

**Движок.** `crates/horizon-mod-vocab/src/world/types.rs:1527` (`LevelHost`):
есть только `is_raining_at(pos)` (`:1625`), `raw_brightness`, `is_loaded`;
нет `Level.isRaining()` на весь уровень, нет биома и `canSeeSky`, нет доступа к
колонии/исследованиям из хука, которому дали только `&dyn LevelHost`.

**Что добавить.** `is_raining()` на уровень, `biome(pos)`/`can_see_sky(pos)` в
`LevelHost`, а также передачу серверного хоста (или снимка данных колонии) в
`random_tick`, чтобы читать исследования (`GREEN_REVOLUTION`).

**Места порта.**
- `examples/ports/minecolonies/src/items/crop.rs:48`, `:59`, `:172`
- `docs/registry-audit-minecolonies.md:354`–`:357`

## 8. Еда и эффекты: `FoodProperties`, тара, лечение

**Движок.** `crates/horizon-mod-vocab/src/host/items.rs:30`
(`item_default_component` — только компонент предмета, не зависящий от стека),
`crates/horizon-mod-vocab/src/host/living.rs:37` (`living_effects` — чтение
эффектов без операции снятия), `crates/horizon-world/src/item_after_use.rs:41`
(`after_use` — общий путь без исключений по предмету),
`crates/horizon-mod-vocab/src/hooks/living_entity_use_item_finish.rs` (хук после
стандартного употребления).

**Что добавить.** `getFoodProperties(stack, null)` по стеку;
`curePotionEffects(milk_bucket)`-эквивалент; порядок «эффекты до
`finishUsingItem`» для золотого/сладкого хлеба; исключение по предмету для
дополнительных мисок у неигроков с остатком стака; расход и возврат тары
(`consumeFood`).

**Места порта.**
- `examples/ports/minecolonies/src/citizen/eat.rs:172`
- `examples/ports/minecolonies/src/blocks/barrel_be.rs:78`
- `examples/ports/minecolonies/src/items/bottle.rs:49` (признак кричащей козы, `host/mobs.rs`)
- `docs/registry-audit-minecolonies.md:187`, `:202`, `:203`, `:211`, `:218`, `:220`, `:230`, `:240`, `:495`, `:498`, `:510`
- `docs/group5-java-coverage.md:44`

## 9. `level_spawn_item`: раскладка дропа

**Движок.** `crates/horizon-mod-vocab/src/host/levels.rs:1782`
(`level_spawn_item`) и `:1798` (`level_spawn_item_with_motion`) — спавн ровно в
точке с `pickup_delay`, без разбиения стака и без собственных смещений.

**Что добавить.** Операцию в духе `InventoryUtils.dropItemStackInWorld`:
свежий `Random`, разбиение стака, равномерные смещения и скорость, как в Java.

**Места порта.**
- `examples/ports/minecolonies/src/items/crop.rs:143`

В документации реестра на эту функцию ссылаются 15 строк таблицы
(`docs/registry-audit-minecolonies.md`, вхождения `host/levels.rs::level_spawn_item`).

## 10. `level_level_event`: исключить нажавшего игрока

**Движок.** `crates/horizon-mod-vocab/src/host/levels.rs:1578`
(`level_level_event`) — в документации прямо: «No player is left out, the acting
one included»; есть также `level_global_level_event`.

**Что добавить.** Вариант события с исключением игрока (`levelEvent(player, …)`,
как `Level.levelEvent(Player, int, BlockPos, int)`), чтобы звук/частицы не
дублировались у нажавшего.

**Места порта.**
- `examples/ports/minecolonies/src/blocks/gates.rs:117`
- `docs/registry-audit-minecolonies.md:473`, `:474`

## 11. `level_send_particles`: распределение частиц

**Движок.** `crates/horizon-mod-vocab/src/host/levels.rs:1543`
(`level_send_particles`), `:1560` (`level_send_particles_at`) — `spread`,
`speed` и `count` передаются как есть, выборка позиций и скоростей не
моделируется.

**Что добавить.** Клиентскую выборку Java: равномерные позиции в боксе и
независимые гауссовы скорости на частицу (сейчас клиент получает только
параметры распределения).

**Места порта.**
- `examples/ports/minecolonies/src/items/scrolls.rs:209`, `:329`
- `docs/registry-audit-minecolonies.md:421`, `:422`, `:423`

## 12. Отменяемые throw/pickup

**Движок.** `crates/horizon-mod-vocab/src/hooks/item_toss.rs::item_toss`
(отмена есть), `crates/horizon-mod-vocab/src/hooks/item_picked_up.rs::item_picked_up`
(запрет через `TriState::False`), `crates/horizon-client/src/game/items/item_entities.rs::tick_dropped_items`,
`crates/horizon-client/src/game/native_hooks/item_toss.rs::Game::toss_item`.

**Что добавить.** Атомарный возврат всего стека в инвентарь при отмене броска с
явным результатом при переполнении (без потери и дублирования) и передачу
доступного владельца предмета при подборе, с различением «владельца нет» и
«handle недоступен».

**Места порта.**
- `docs/group2-java-coverage.md:54`, `:71`, `:77` (единственное место: в коде порта пометки нет)

## 13. Сущности и контейнеры: классы, поиск, слоты меню

**Движок.** `crates/horizon-mod-vocab/src/item/menu.rs:262`
(`MenuSlotContext` — `player`, `pos`, `slots`, без уровня и данных block entity),
`crates/horizon-client/src/game/modding/native_block_entity_refs.rs::mod_item_slots`
(размер слотов из одной статической декларации), `crates/horizon-client/src/lan/menu.rs:547`
(`shown` ограничивает выдачу длиной `items`), `crates/horizon-mod-vocab/src/hooks/contents_changed.rs`,
`crates/horizon-mod-vocab/src/host/levels.rs:390` (`level_entities_in` — без
висячих сущностей).

**Что добавить.** Размер слотов по экземпляру block entity с сохранением и
проверкой пределов; в `MenuSlotContext` — уровень/handle или снимок данных
контейнера; выдачу слотов по декларированному числу, а не по `items.len()`;
поиск висячих сущностей (item frame, painting) и классы сущностей
(`armor_stand`, `minecart`, `boat` и подклассы) вместо реестровых ключей;
загрузку block entity вне мира для перечисления её предметов.

**Места порта.**
- `examples/ports/structurize/src/placement.rs:144`, `:181`
- `examples/ports/structurize/src/structurize-placement/src/rules.rs:84`
- `docs/registry-audit-minecolonies.md:47`–`:49`, `:120`, `:131`, `:141`
- `docs/structurize-resource-discrepancies.md:45`, `:48`, `:65`

## 14. Хуки блоков и уведомления модов

**Движок.** `crates/horizon-mod-vocab/src/hooks/player_break_speed.rs:12`,
`crates/horizon-mod-vocab/src/hooks/on_block_placed_by.rs:32`,
`crates/horizon-mod-vocab/src/hooks/neighbor_changed.rs`,
`crates/horizon-mod-vocab/src/hooks/can_sustain_plant.rs:41`,
`crates/horizon-mod-vocab/src/host/levels.rs:1136` (`level_destroy_block` —
один путь лута без контекста исходной позиции и игрока).

**Что добавить.** Переопределение итогового `getDestroyProgress` (сейчас есть
только `block_state_destroy_speed`); передачу руки и изменяемого стека в
`on_block_placed_by` (в том числе не-игрового `LivingEntity` и раздатчика);
разрешение синхронных изменений блоков для redstone в `neighbor_changed`;
вопрос о произвольной стороне в `can_sustain_plant`; отдельный
`Block.dropResources` с исходной позицией и игроком для уже удалённых частей;
событие `EntityPlaceEvent` для внешних модов.

**Места порта.**
- `examples/ports/minecolonies/src/blocks/gates.rs:238`
- `examples/ports/minecolonies/src/build_tool_creative.rs:308`
- `examples/ports/minecolonies/src/build_tool_placement.rs:171`
- `docs/registry-audit-minecolonies.md:460`, `:461`, `:463`, `:464`, `:469`, `:473`, `:474`
- `docs/structurize-build-tool.md:31`
- `docs/group4-java-coverage.md:56`

## 15. Чертежи: пакеты, превью, обработчики

**Движок.** `crates/horizon-mod-vocab/src/host/resources.rs:20` (`resource` —
единственный доступ к ресурсу по `PackType`/`Identifier`); поиска по каталогам,
категорий и приоритета пакетов, как у `StructurePacks`, нет.

**Что добавить.** Перечисление и поиск ресурсов по префиксу каталога (для
`blueprints/*`, `blueprints/clients/*/*`), категории и приоритет Java-пакетов;
клиентский рендер превью блоков чертежа (включая полупрозрачные блоки и block
entity); обработчик creative-установки с якорем хижины MineColonies.

**Места порта.**
- `examples/ports/structurize/src/build_tool.rs:302`
- `examples/ports/structurize/src/build_tool_client.rs:228`, `:473`
- `docs/structurize-pack-resources.md:13`, `:15`
- `docs/structurize-build-tool.md:12`

**Настройка итератора между модами.** `ConfigHost::setting` в
`crates/horizon-mod-vocab/src/host/config.rs:32` разрешает читать только
настройки вызывающего мода. Для Java `BuilderModeSetting` нужен выбранный
Structurize `iteratorType` и актуальный публичный реестр итераторов.
Добавить opt-in read-only межмодовый доступ к опубликованной настройке и
реестру либо публичный мост Structurize, отдающий оба значения; не открывать
чтение произвольных чужих конфигов. Место порта:
`examples/ports/minecolonies/src/building_modules/settings.rs`
(`SettingsModule::new`, чтение factory 56). Пока используется Java default и
неизвестные сохранённые итераторы сохраняются без изменений.

## 16. Предметы: подсказки, спавн-яйца, прочее

**Движок.** `crates/horizon-client/src/block_entity_item.rs:90`
(`spawn_egg_type` — распознаёт только ID с суффиксом `_spawn_egg`),
`crates/horizon-mod-vocab/src/hooks/highlight_tip.rs:21`,
`crates/horizon-mod-vocab/src/hooks/item_tooltip.rs:20`.

**Что добавить.** Определение типа спавна по компоненту/регистрации, а не по
суффиксу ID (Forge-яйца MineColonies); замену `ItemStack.getHoverName` во всех
контекстах (имя над панелью, подсказка, остальные места), а не только в двух
хуках. `horizon-mod-vocab/src/host/items.rs::item_resource_foil` предоставляет
чтение свечения, но не хук Java `Item.isFoil(stack)` для вычисления из NBT до
первого тика инвентаря (`items/ancient_tome.rs`).

**Места порта.**
- `examples/ports/minecolonies/src/registry.rs:226`
- `examples/ports/vertigoes/src/items.rs:23`
- `docs/registry-audit-minecolonies.md:479`

---

## Неверные пометки

Пометки ниже помечены `TODO(Library)`, но указывают не на функцию библиотеки.
Код не менялся — только перечисление.

### Указывают на файлы и функции порта

- `examples/ports/structurize/src/resource_rules.rs:90`, `:97`, `:122`, `:128` — `resource_rules.rs::ResourceRules::*`
- `examples/ports/structurize/src/placement.rs:133`, `:144`, `:181` — `placement.rs::ServerWorld::*`, `entity_class`
- `examples/ports/structurize/src/structurize-placement/src/handlers.rs:346`, `:597` — `handlers.rs::Handler::*`
- `examples/ports/structurize/src/structurize-placement/src/rules.rs:84`, `:104` — `rules.rs::BlockRules::*`
- `examples/ports/structurize/src/block_item_registry.rs:40` — `block_item_registry.rs::crop_item`
- `examples/ports/structurize/src/build_tool.rs:302` — `build_tool::register`
- `examples/ports/structurize/src/build_tool_client.rs:228`, `:473` — `build_tool_client::redraw`/`draw_preview`
- `examples/ports/minecolonies/src/items/bread.rs:52` — `structurize/src/resource_rules.rs::ResourceRules::is_weak_solid`
- `examples/ports/minecolonies/src/items/scrolls.rs:133` — то же
- `examples/ports/minecolonies/src/build_tool_placement.rs:93`, `:171` — `build_tool_placement::place`
- `examples/ports/minecolonies/src/build_tool_creative.rs:308` — `build_tool_creative::place`
- `docs/structurize-placement.md:11`, `:14`, `:17`, `:33` — `placement.rs::place`, `ServerWorld::has_entity_at`, `ServerWorld::set_block_entity`, `commands.rs::run`
- `docs/structurize-resource-discrepancies.md:7`, `:42`, `:45`, `:48`, `:51`, `:55`, `:59`, `:62`, `:65`, `:68` — `handlers.rs`, `placement.rs`, `block_item_registry.rs`, `resource_rules.rs`, `rules.rs`
- `docs/structurize-blueprint-26.3.md:87`, `:89`, `:91` — `migration.rs::upgrade`, `placement.rs::ServerWorld::set_block_entity`, `migration.rs::upgrade_rack_inventory`
- `docs/structurize-build-tool.md:12`, `:31` — `build_tool_client::draw_preview`, `build_tool_creative::place`
- `docs/structurize-pack-resources.md:13`, `:15` — `packs.rs::ResourcePacks::*`
- `docs/group4-java-coverage.md:46`, `:56`, `:121` — `block_item_registry.rs::crop_item`, `build_tool_creative::place`, `build_request::rotation_from_world`

### Указывают на Java-классы вместо функции движка

- `examples/ports/minecolonies/src/citizen/eat.rs:172` — `ItemStackUtils.java::consumeFood`
- `examples/ports/minecolonies/src/citizen/sleep.rs:204` — `EntityNavigationUtils.java::walkToPos`
- `examples/ports/minecolonies/src/citizen/wander.rs:62` — `EntityNavigationUtils.java::walkToRandomPos`
- `docs/group5-java-coverage.md:42`, `:43`, `:44` — те же Java-классы

### Устаревшие или частично неверные

- `examples/ports/minecolonies/src/blocks/gates.rs:222` — «`LevelHost` does not expose
  `isFaceSturdy(UP)`»: в движке есть `level_block_face_sturdy`
  (`crates/horizon-mod-vocab/src/host/levels.rs:571`), но на `LevelsBackend`, а хук
  получает `&dyn LevelHost`. Пометку надо переформулировать: нужен доступ к
  операциям уровня из `LevelHost`, а не новая операция.
- `examples/ports/minecolonies/src/blocks/gates.rs:200` — `canBeReplaced` без
  контекста: `block_state_replaceable` (`host/block_states.rs:123`) есть, не
  хватает именно контекстной формы; формулировка «cannot ask» завышена.

## Не подтвердилось

- Группа «точка спавна мира»: `level_respawn_data` и запись respawn-данных уже
  есть в `crates/horizon-mod-vocab/src/host/levels.rs` (документация прямо
  описывает `LevelData.getRespawnData`/`setRespawnData`), пометок `TODO(Library)`
  по ней в `examples/ports` и `docs` нет.
- Пометки `docs/port-plan-minecolonies.md:77`, `:105`, `:128`, `:163`, `:184`,
  `:208`, `:228`, `:248`, `:274` — плановые, не привязаны к конкретной функции
  движка, в группы не вошли.
