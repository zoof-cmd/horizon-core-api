# Аудит реестра MineColonies

## Группа 1: обнаруженное расхождение требований и Java

`AbstractColonyBlock::setPlacedBy` регистрирует здание в уже существующей
колонии; `CreateColonyMessage::onExecute` отдельно создаёт колонию после
проверок и запроса игрока. Автоматическое создание непосредственно при постановке
ратуши, предложенное в плане, отличается от Java. `CitizenManager::onColonyTick`
создаёт начальных жителей по таймеру, при `MOVE_IN` и зарегистрированной
ратуше; немедленный спавн при постановке также отличался бы от Java.
Реализация группы 1 пока отсутствует; сценарий будущей проверки —
`docs/manual-group1-minecolonies.md`.
Промежуточный шаг: `minecolonies:citizen` объявлен на шаблоне villager.
Это не Java `EntityCitizen`: внешний вид, размеры, brain, взаимодействия и
профессия пока ванильные; колония его ещё не создаёт. Требуется собственный
рендер и адаптер поведения; поведение шаблона нельзя считать эквивалентным.

## BlockEntity

Объявлены 14 типов из `TileEntityInitializer`. Движок хранит данные как NBT
compound: `decode_mod_block_entity` в `crates/horizon-client/src/save.rs`
сохраняет поля, кроме служебных `id/x/y/z` (особая обработка `Items`).
Новые `barrel`, `rack`, `colony_flag`, `namedgrave`, `scarecrow` получают
Java-поля по умолчанию; также `colonybuilding`, `enchanter`, `stash` и
`warehouse` инициализируются с унаследованными полями; `colonysign`,
`decorationcontroller`, `plantationfield`, `grave` — с собственными Java
дефолтами и наследованием. `composteddirt` не имеет сохраняемых Java-полей.
При `block_entity_on_load` отсутствующие поля дополняются Java-дефолтами;
неизвестные поля и поля неверного типа сохраняются, ошибка типа сообщается.
NBT движка — единственный источник состояния, изменения записываются сразу,
поэтому обычное сохранение чанка получает актуальные данные. TODO(Library):
`crates/horizon-mod-vocab/src/hooks/block_entity_on_load.rs::block_entity_on_load`
не предоставляет отдельного хука непосредственно перед сохранением BE.
Это не полная миграция Java-инвентарей; совместимость существующих Java NBT
и реальный round-trip необходимо проверить интеграционным тестом.

`blueprintDataProvider` содержит `schematicName`, `corner1`, `corner2`,
`posTagMap` (вложенные `tagPos`, `tagNameList`, `tagName`), `pack`, `path`.
Данные стойки: `tagSIze`, `Items` (слоты движка 26.3),
`inWarehouse`, `pos`, `version`. Позиции кодируются Java `BlockPosUtil`.
Ни ключи, ни незнакомые поля намеренно не переименовываются.

Двойные стойки: Java меняет соседа непосредственно в `updateShape`. В Horizon
`crates/horizon-mod-vocab/src/hooks/command.rs::update_shape` даёт только чтение,
поэтому обе стороны повторно проверяются и обновляются на следующем тике; видимое
расхождение — до одного тика. Неизвестный инвентарь не считается пустым.
Вид при изменении инвентаря обновляется по уведомлению `contents_changed`, а
записи NBT мода проходят через `rack::merge_data` с обновлением вида.
TODO(Library): `crates/horizon-mod-vocab/src/hooks/contents_changed.rs::contents_changed`
не сообщает о прямых записях хранилища сторонними модами. TODO(Library):
`crates/horizon-mod-vocab/src/menu/menu.rs::shown` — общее меню двух стоек;
пока открывается только инвентарь одной стойки.

| Тип | Блоки | Java NBT / невыполненное поведение |
| --- | --- | --- |
| `barrel` | `barrel_block` | `items`, `timer`, `done`; `blocks/barrel_be.rs`: взаимодействие, компостирование, тик и сохранение. API для компостера предоставлен, вызов рабочего здесь не подключён. |
| `colony_flag` | `colony_banner`, `colony_wall_banner` | Начальные `Patterns` и `colony = -1`; TODO(Port): `TileEntityColonyFlag::load`, `AbstractColonyFlagBanner::setPlacedBy`. |
| `colonybuilding` | `ModBlocks.getHuts()` | Начальные данные стойки и `blueprintDataProvider`, `version` как int (перезаписывает byte родителя), `colony`, `mirror`, `pack`, `path`. `blockpostbox`: 27 слотов 26.3 без автоматического меню; TODO(Port): `TileEntityColonyBuilding::load`, `tick`, составной инвентарь и расширение. Игровая проверка не выполнена. |
| `colonysign` | `colonysign` | Начальные Java-поля, без необязательного `pos`; TODO(Port): `TileEntityColonySign::load`, `tick`. |
| `composteddirt` | `composted_dirt` | Собственных полей save/load нет; TODO(Port): `TileEntityCompostedDirt::tick`. |
| `decorationcontroller` | `decorationcontroller` | Начальные `blueprintDataProvider`, `mirror`; устаревшие `path`, `pack`, `name` читаются Java. TODO(Port): `TileEntityDecorationController::load`, обновление blueprint. |
| `enchanter` | `blockhutenchanter` | Начальные данные `colonybuilding` и стойки; TODO(Port): `TileEntityColonyBuilding::load`, `TileEntityEnchanter::tick`, инвентарь. |
| `grave` | `blockminecoloniesgrave` | Начальные 54 слота стойки, `tagSIze = 3`, `decaytimer = 12000`, `decayed = 0`; TODO(Port): `TileEntityGrave::load`, инвентарь, логика могилы. |
| `namedgrave` | `blockminecoloniesnamedgrave` | Начальный `content = ["Unknown Citizen"]`; TODO(Port): `AbstractTileEntityNamedGrave::load`, отображение текста. |
| `plantationfield` | `blockhutplantationfield` | Начальные `blueprintDataProvider`, `rotation`, `mirror`, `name`, `path`, `pack`; TODO(Port): `TileEntityPlantationField::load`, логика blueprint. |
| `rack` | `blockminecoloniesrack` | 27 слотов 26.3 и меню 9×3; TODO(Port): `TileEntityRack::load`, расширение и объединение с соседней стойкой, точный заголовок Java. Игровая проверка не выполнена. |
| `scarecrow` | `blockhutfield` | Начальный `radius` — int array из четырёх 5; TODO(Port): `TileEntityScarecrow::load`, обработка поля. |
| `stash` | `blockstash` | Начальные данные `colonybuilding`, 27 слотов 26.3 и меню 9×3 (`BlockStash::use` открывает инвентарь через `OpenInventoryMessage`); проверяется `ACCESS_HUTS`. TODO(Port): `TileEntityColonyBuilding::load`, `tick`, уведомления доставщика, расширение и заголовок Java. Игровая проверка не выполнена. |
| `warehouse` | `blockhutwarehouse` | Начальные данные `colonybuilding` и стойки, `inWarehouse = 1`, 27 слотов 26.3 без автоматического меню; TODO(Port): `TileEntityColonyBuilding::load`, `TileEntityWareHouse::hasMatchingItemStackInWarehouse`, составной инвентарь и расширение. Игровая проверка не выполнена. |

Статус по каждому типу: `raw` — данные сохраняются движком, но Java-логика
чтения/миграции ещё не перенесена; `слоты` — зарегистрированы на 26.3, не
означает игровую проверку. Меню 9×3 — только первоначальный размер, не Java
соседние и расширенные стойки.

| Тип | NBT при создании | Save/load | Инвентарь | Меню |
| --- | --- | --- | --- | --- |
| `barrel` | Java дефолты | raw | компостер, не слоты | Java меню нет |
| `colony_flag` | Java дефолты | raw | нет | нет |
| `colonybuilding` | Java дефолты | raw | postbox: 27 слотов | TODO(Port): `OpenInventoryMessage::doHutInventory` |
| `colonysign` | Java дефолты | raw | нет | нет |
| `composteddirt` | пустой, как Java | raw | нет | нет |
| `decorationcontroller` | Java дефолты | raw | нет | нет |
| `enchanter` | Java дефолты | raw | TODO(Port): `TileEntityRack::getCapability` | TODO(Port): `OpenInventoryMessage::doHutInventory` |
| `grave` | Java дефолты | raw | TODO(Port): `TileEntityGrave::createInventory` | TODO(Port): `TileEntityRack::createMenu` |
| `namedgrave` | Java дефолты | raw | нет | нет |
| `plantationfield` | Java дефолты | raw | нет | нет |
| `rack` | 26.3 `Items`, остальные Java дефолты | raw и слоты | 27 слотов | 9×3, частично |
| `scarecrow` | Java дефолты | raw | нет | нет |
| `stash` | 26.3 `Items`, остальные Java дефолты | raw и слоты | 27 слотов | 9×3, частично |
| `warehouse` | 26.3 `Items`, остальные Java дефолты | raw и слоты | 27 слотов | TODO(Port): `OpenInventoryMessage::doHutInventory` |

В Java `colonybuilding` допускает также `blockhutenchanter`,
`blockhutwarehouse`, `blockstash`, но эти три блока создают специальные типы.
Фабрики зарегистрированы без пересечения; дополнительно расширяется validity
`colonybuilding`, не меняя выбранную фабрику.

На сохранении `crates/horizon-client/src/save/block_entity_encode.rs::encode`
копирует произвольный `m.nbt`, добавляет `id/x/y/z` и отдельно записывает SDK
слоты в `Items`. На загрузке `crates/horizon-client/src/save.rs::decode_mod_block_entity`
выделяет лишь совместимый `Items`; старый Java `inventory` не превращается
автоматически в слоты. Проверить в игре: заполнить
слоты предметами с данными, закрыть меню, выгрузить чанк, перезапустить мир,
сравнить содержимое, количество и NBT, включая незнакомые теги; отдельно
проверить отсутствие смешивания предметов соседних сущностей.
`BlockEntityPart::block_entity_update_tag` теперь отправляет клиенту копию raw
NBT для зарегистрированных частей (кроме `composteddirt`, у которой нет
сохраняемых Java-полей); слоты `Items` отдельно в этот tag не включены.
TODO(Port): сравнить с Java `getUpdateTag` для инвентарей и проверить передачу
при подключении и обновлении чанка в игре.

**Адаптация, владелец: порт MineColonies.** Предметы сохраняются в формате
движка Minecraft 26.3 (`Items`, `count`, `components`), а не Java 1.20.1
(`inventory`, `Count`, `tag`). Импорт старых миров и обратное преобразование не
требуются. TODO(Port): подключить слоты и меню к `Items`, не выдавать старый
список `inventory` за актуальное содержимое. API меню
`Registrar::block_container` используется для стойки, тайника, почтового ящика
и склада.

TODO(Library): `crates/horizon-client/src/game/modding/native_block_entity_refs.rs::mod_item_slots`
берёт размер из одной статической декларации блока, а Java
`TileEntityRack::load` задаёт размер конкретной сущности как `27 + tagSIze * 9`.
Нужен размер слотов по экземпляру с сохранением и проверкой пределов. Текущая
декларация намеренно ограничена исходными 27 слотами; увеличенные и двойные
стойки и их меню пока не эквивалентны Java.

Адаптация по решению пользователя: резервировать максимум и запрещать
неактивные слоты в моде. Добавлена проверка серверной вставки по `tagSIze`
(`BlockEntityPart::can_place_item`), но декларация пока остаётся 27: её нельзя
безопасно увеличить до подключения серверного запрета для меню. Конкретный
TODO(Library): `crates/horizon-mod-vocab/src/item/menu.rs::MenuSlotContext`
передаёт позицию без уровня и данных BlockEntity, а
`crates/horizon-client/src/game/modding/slot_rules_tests.rs::a_lan_hub_click_asks_the_same_questions_in_the_same_order`
показывает, что `Host::player` для гостя во время LAN-клика недоступен. Поэтому
`menu_slot_rules` не может надёжно определить `tagSIze` в нужном измерении;
нужен уровень/handle или снимок данных контейнера в контексте. До этого
открывать более 27 слотов небезопасно. Для двойных стоек Java
`TileEntityRack::getOtherChest` и `ContainerRack` требуют доступа к двум
отдельным инвентарям; это ещё не подключено.

TODO(Library), двойная стойка: `crates/horizon-client/src/lan/menu.rs::shown`
для mod-контейнера ограничивает выдачу фактической длиной `items`, а не
декларированным числом слотов; у нового контейнера они создаются лениво.
Поэтому `linked_slot_count`/`read_links` могут показать меньше пустых слотов
соседней стойки, чем заявлено. Перед подключением общего меню нужно обеспечить
показ всех объявленных пустых слотов и проверить запись в обе половины.

Для точного соединения Java `BlockMinecoloniesRack::updateShape` читает оба
BlockEntity и в том же вызове меняет состояние соседнего блока. TODO(Library):
`crates/horizon-mod-vocab/src/hooks/command.rs::update_shape` получает только
read-only `LevelHost`; `crates/horizon-mod-vocab/src/world/types.rs::LevelHost`
умеет читать BlockEntity только по готовому handle и не находит его по позиции.
Хук может вернуть состояние текущего блока и запланировать тик, но не выполнить
атомарно Java-проверку двух инвентарей и запись соседа. Отложенная обработка —
отдельная адаптация с отличающимся порядком событий, не реализация 1:1.
Соединение, разъединение и общий инвентарь пока не реализованы.

Postbox и warehouse при обычном клике открывают окно здания через
`AbstractColonyBlock::use`, а инвентарь вызывается отдельно через
`OpenInventoryMessage::doHutInventory`; считать отсутствие автоматического
контейнерного меню полным переносом нельзя.
TODO(Port), группы 4/5: `PostBox.View::getWindow` создаёт
`core/client/gui/WindowPostBoxMain`; `BuildingWareHouse.View::getWindow` —
`core/client/gui/WindowHutMinPlaceholder`, настройки —
`core/client/gui/modules/building/WarehouseOptionsModuleWindow`. Нужны окна,
данные здания и открытие инвентаря через `OpenInventoryMessage::doHutInventory`.
Для новых postbox, stash и warehouse записывается также Java `type`
(`minecolonies:postbox`, `minecolonies:stash`, `minecolonies:warehouse`).

## Блоки и предметы

Журнал охватывает 316 объявлений: **102 перенесено**, **33 перенесено, кроме TODO(Library)**, **7 перенесено, кроме окна и TODO(Library)**, **55 перенесено, кроме окна**, **1 перенесено, кроме TODO(Port) группы 4**, **1 перенесено, кроме TODO(Port) группы 5**, **15 перенесено, кроме TODO(Port) групп 5/6 и TODO(Library)**, **52 перенесено, кроме TODO(Port) групп 4/7 и TODO(Library)**, **50 частично**,
неразобранных строк со статусом `TODO` нет.
Явные пометки есть у 161 записей `TODO(Port)` и 104 записей `TODO(Library)`;
75 из них входят также в число `TODO(Port)`. Остальные частичные записи содержат
описания расхождений без этих пометок, поэтому числа не отражают все доработки.

| ID | Статус | Причина |
| --- | --- | --- |
| `minecolonies:large_empty_bottle` | перенесено, кроме TODO(Library) | Молоко от взрослых коров и коз, вода через `use_on`, расход, выдача/сброс и cooldown; вода доступна только при попадании по блоку. TODO(Library) `horizon-mod-vocab/src/host/levels.rs::level_clip`: луч не видит источники жидкостей; `horizon-mod-vocab/src/host/levels.rs`: нет `Level.mayInteract` (защита спавна); `horizon-mod-vocab/src/host/mobs.rs`: нет признака кричащей козы для звука. |
| `minecolonies:large_milk_bottle` | перенесено | `ItemLargeBottle::use` и `interactLivingEntity` для наполненной бутылки оставляют обычное поведение Item; `craftRemainder` перенесён. |
| `minecolonies:large_soy_milk_bottle` | перенесено | `ItemLargeBottle::use` и `interactLivingEntity` для наполненной бутылки оставляют обычное поведение Item; `craftRemainder` перенесён. |
| `minecolonies:large_water_bottle` | перенесено | `ItemLargeBottle::use` и `interactLivingEntity` для наполненной бутылки оставляют обычное поведение Item; `craftRemainder` перенесён. |

| `minecolonies:cheddar_cheese` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier в инвентаре жителя; `RestaurantMenuModuleWindow` — изображение ингредиентов рецепта в подсказке. |
| `minecolonies:feta_cheese` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier в инвентаре жителя; `RestaurantMenuModuleWindow` — изображение ингредиентов рецепта в подсказке. |
| `minecolonies:cooked_rice` | перенесено, кроме TODO(Library) | `ItemBowlFood::{finishUsingItem,getUseDuration,appendHoverText,getTier}`: еда 6, tier 1, миска через `use_remainder`, подсказка в `items/food.rs`. TODO(Library): `crates/horizon-world/src/item_after_use.rs::after_use` не задаёт по предмету исключение дополнительных мисок для неигроков с остатком стака. |
| `minecolonies:tofu` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier в инвентаре жителя; `RestaurantMenuModuleWindow` — изображение ингредиентов рецепта в подсказке. |
| `minecolonies:flatbread` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier в инвентаре жителя; `RestaurantMenuModuleWindow` — изображение ингредиентов рецепта в подсказке. |
| `minecolonies:cheese_ravioli` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 7, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier в инвентаре жителя; `RestaurantMenuModuleWindow` — изображение ингредиентов рецепта в подсказке. |
| `minecolonies:chicken_broth` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier в инвентаре жителя; `RestaurantMenuModuleWindow` — изображение ингредиентов рецепта в подсказке. |
| `minecolonies:meat_ravioli` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 7, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier в инвентаре жителя; `RestaurantMenuModuleWindow` — изображение ингредиентов рецепта в подсказке. |
| `minecolonies:mint_jelly` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 7, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier в инвентаре жителя; `RestaurantMenuModuleWindow` — изображение ингредиентов рецепта в подсказке. |
| `minecolonies:mint_tea` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 7, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier в инвентаре жителя; `RestaurantMenuModuleWindow` — изображение ингредиентов рецепта в подсказке. |
| `minecolonies:polenta` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier в инвентаре жителя; `RestaurantMenuModuleWindow` — изображение ингредиентов рецепта в подсказке. |
| `minecolonies:potato_soup` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:veggie_ravioli` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:yogurt` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:manchet_bread` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:lembas_scone` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 8, модификатор 0.25, tier 2; состояние и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:muffin` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 8, модификатор 0.25, tier 2; состояние и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:pottage` | перенесено, кроме TODO(Library) | `ItemBowlFood::{finishUsingItem,getUseDuration,appendHoverText,getTier}`: еда 9, tier 2, миска через `use_remainder`, подсказка в `items/food.rs`. TODO(Library): `crates/horizon-world/src/item_after_use.rs::after_use` не задаёт по предмету исключение дополнительных мисок для неигроков с остатком стака. |
| `minecolonies:pasta_plain` | перенесено, кроме TODO(Library) | `ItemBowlFood::{finishUsingItem,getUseDuration,appendHoverText,getTier}`: еда 11, tier 2, миска через `use_remainder`, подсказка в `items/food.rs`. TODO(Library): `crates/horizon-world/src/item_after_use.rs::after_use` не задаёт по предмету исключение дополнительных мисок для неигроков с остатком стака. |
| `minecolonies:apple_pie` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 7, модификатор 0.25, tier 2; состояние и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:plain_cheesecake` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 11, модификатор 0.25, tier 2; состояние и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:baked_salmon` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 9, модификатор 0.25, tier 2; состояние и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:eggdrop_soup` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 2; состояние и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:fish_n_chips` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 2; состояние и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:pierogi` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 11, модификатор 0.25, tier 2; состояние и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:veggie_soup` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 11, модификатор 0.25, tier 2; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:yogurt_with_berries` | перенесено, кроме TODO(Library) | `ItemBowlFood::{finishUsingItem,getUseDuration,appendHoverText,getTier}`: еда 9, tier 2, миска через `use_remainder`, подсказка в `items/food.rs`. TODO(Library): `crates/horizon-world/src/item_after_use.rs::after_use` не задаёт по предмету исключение дополнительных мисок для неигроков с остатком стака. |
| `minecolonies:borscht` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 9, модификатор 0.25, tier 2; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:hand_pie` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:mintchoco_cheesecake` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:schnitzel` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:steak_dinner` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 12, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:squash_soup` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:cabochis` | перенесено, кроме TODO(Library) | `ItemBowlFood::{finishUsingItem,getUseDuration,appendHoverText,getTier}`: еда 11, tier 2, миска через `use_remainder`, подсказка в `items/food.rs`. TODO(Library): `crates/horizon-world/src/item_after_use.rs::after_use` не задаёт по предмету исключение дополнительных мисок для неигроков с остатком стака. |
| `minecolonies:veggie_quiche` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 7, модификатор 0.25, tier 2; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:lamb_stew` | перенесено, кроме TODO(Library) | `ItemBowlFood::{finishUsingItem,getUseDuration,appendHoverText,getTier}`: еда 13, tier 3, миска через `use_remainder`, подсказка в `items/food.rs`. TODO(Library): `crates/horizon-world/src/item_after_use.rs::after_use` не задаёт по предмету исключение дополнительных мисок для неигроков с остатком стака. |
| `minecolonies:fish_dinner` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 12, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:pea_soup` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 7, модификатор 0.1, tier 1, подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:rice_ball` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 9, модификатор 0.25, tier 2; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:mutton_dinner` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 8, модификатор 0.25, tier 2; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:sushi_roll` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:ramen` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:fried_rice` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:corn_chowder` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 7, модификатор 0.1, tier 1, подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:tortillas` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 6, модификатор 0.1, tier 1, длительность и подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:pasta_tomato` | перенесено, кроме TODO(Library) | `ItemBowlFood::{finishUsingItem,getUseDuration,appendHoverText,getTier}`: еда 11, tier 2, миска через `use_remainder`, подсказка в `items/food.rs`. TODO(Library): `crates/horizon-world/src/item_after_use.rs::after_use` не задаёт по предмету исключение дополнительных мисок для неигроков с остатком стака. |
| `minecolonies:cheese_pizza` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 2; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:eggplant_dolma` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 12, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:stuffed_pita` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:mushroom_pizza` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 12, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:spicy_grilled_chicken` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 7, модификатор 0.1, tier 1, подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:pepper_hummus` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 9, модификатор 0.25, tier 2; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:kebab` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 8, модификатор 0.25, tier 2; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:pita_hummus` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 12, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:spicy_eggplant` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 12, модификатор 0.25, tier 3; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:congee` | перенесено, кроме TODO(Library) | `ItemBowlFood::{finishUsingItem,getUseDuration,appendHoverText,getTier}`: еда 9, tier 2, миска через `use_remainder`, подсказка в `items/food.rs`. TODO(Library): `crates/horizon-world/src/item_after_use.rs::after_use` не задаёт по предмету исключение дополнительных мисок для неигроков с остатком стака. |
| `minecolonies:kimchi` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 11, модификатор 0.25, tier 2; подсказка и tier в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:stew_trencher` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 3, подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:stuffed_pepper` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 3, подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:tacos` | перенесено, кроме окна | `ItemFood::{appendHoverText,getTooltipImage,getUseDuration,getTier}`: еда 13, модификатор 0.25, tier 3, подсказка в `items/food.rs`. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |

Все 18 яиц ниже: **частично разблокированы для клика по блоку** через `items/raider_eggs.rs`: создают соответствующий `camp*` и расходуют яйцо вне creative. Это временные сущности на шаблоне зомби, не Java-поведение; загрузка и игра не проверены. Клик по спавнеру, диспансер, вода, EntityTag, детёныши и точное положение по форме коллизии не перенесены. TODO(Library): `crates/horizon-mod-vocab/src/host/levels.rs::level_spawn_mob` создаёт моба, но не реализует применение яйца к спавнеру или его EntityTag. Модели сохраняют обе расцветки Java.

| `minecolonies:amazonchiefegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_AMAZONCHIEF, цвета green/yellow. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:amazonegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_AMAZON, цвета green/white. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:amazonspearmanegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_AMAZONSPEARMAN, цвета green/green. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:barbarcheregg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_ARCHERBARBARIAN, цвета orange/green. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:barbarianegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_BARBARIAN, цвета orange/black. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:barbchiefegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_CHIEFBARBARIAN, цвета orange/yellow. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:drownedpiratearcheregg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_DROWNED_ARCHERPIRATE, цвета blue/green. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:drownedpiratecaptainegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_DROWNED_CHIEFPIRATE, цвета blue/yellow. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:drownedpirateegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_DROWNED_PIRATE, цвета blue/white. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:mummyarcheregg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_ARCHERMUMMY, цвета yellow/green. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:mummyegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_MUMMY, цвета yellow/white. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:norsemenarcheregg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_NORSEMEN_ARCHER, цвета black/green. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:norsemenchiefegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_NORSEMEN_CHIEF, цвета black/yellow. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:pharaoegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_PHARAO, цвета yellow/yellow. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:piratearcheregg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_ARCHERPIRATE, цвета red/green. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:piratecaptainegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_CHIEFPIRATE, цвета red/yellow. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:pirateegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_PIRATE, цвета red/white. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |
| `minecolonies:shieldmaidenegg` | частично | Свойства по умолчанию; ForgeSpawnEggItem: CAMP_SHIELDMAIDEN, цвета black/white. Клик по блоку обрабатывает `items/raider_eggs.rs`; зомби-шаблон и ограничения указаны выше. |

| `minecolonies:butter` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:cornmeal` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:creamcheese` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:manchet_dough` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:muffin_dough` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:raw_noodle` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |
| `minecolonies:soysauce` | перенесено | `new Item(new Item.Properties())`: стандартный предмет, шаблон stick. |

| `minecolonies:blockhutalchemist` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutarchery` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutbaker` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutbarracks` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutbarrackstower` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutbeekeeper` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutblacksmith` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutbuilder` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutchickenherder` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutcitizen` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutcombatacademy` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutcomposter` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutconcretemixer` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutcook` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutcowboy` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutcrusher` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutdeliveryman` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutdyer` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutenchanter` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutfarmer` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutfisherman` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutfletcher` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutflorist` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutgatehouse` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutglassblower` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutgraveyard` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutguardtower` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhuthospital` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutkitchen` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutlibrary` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutlumberjack` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutmechanic` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutminer` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutmysticalsite` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutnetherworker` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutplantation` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutrabbithutch` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutsawmill` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutschool` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutshepherd` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutsifter` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutsmeltery` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutstable` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutstonemason` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutstonesmeltery` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutswineherder` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhuttavern` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhuttownhall` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutuniversity` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:blockhutwarehouse` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:mediumquarry` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |
| `minecolonies:simplequarry` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. |

| `minecolonies:bell_pepper` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:butternut_squash` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:cabbage` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:chickpea` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:corn` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:durum` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:eggplant` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:garlic` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:mint` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:nether_pepper` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:onion` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:peas` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:rice` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:soybean` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:tomato` (block) | перенесено, кроме TODO(Port) групп 5/6 и TODO(Library) | `MinecoloniesCropBlock`: возраст 0–6, hardness 0, CROP, без коллизии, DESTROY; `items/crop.rs`: почва, освещение, форма по возрасту, pick-block и запрет случайного роста wheat; таблицы добычи совпадают с Java; приближённые сбор мотыгой и рост от тика почвы перенесены; TODO(Port) группа 5: рост через AI фермера и компост не подключён; TODO(Port) группа 6: распространение через эффекты исследования не подключено; TODO(Library) `host/levels.rs::level_spawn_item`: разбиение и случайное движение добычи отличаются от Java; TODO(Library) `world/types.rs::LevelHost`: нет биома, canSeeSky, общего дождя и доступа к исследованию для распространения; `content_declarations.rs::Block::state_properties`: у шаблона сохраняется age 7. |
| `minecolonies:bell_pepper` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:butternut_squash` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:cabbage` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:chickpea` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:corn` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:durum` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:eggplant` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:garlic` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:mint` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:nether_pepper` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:onion` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:peas` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:rice` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:soybean` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |
| `minecolonies:tomato` (block item) | перенесено, кроме TODO(Library) | Питание, подсказки и запрет размещения: `items/crop.rs`; TODO(Library) `state_for_placement.rs::state_for_placement`: отсутствуют игрок и клиентская сторона, поэтому creative тоже запрещён и предупреждение не выводится. |

Для 52 блоков хижин ниже `blocks/hut.rs` задаёт форму и поворот при установке; кладбище использует повышенную форму. TODO(Library) `state_for_placement.rs::state_for_placement`: нет игрока для выбора направления установщика без игрока; `horizon-mod-package/src/content.rs::check_block`: бесконечная resistance отклоняется; `horizon-client/src/mod_content.rs::Plan::new`: шаблон barrel сохраняет лишнее состояние open.

Сверка `AbstractBlockHut`: TODO(Port) группа 4 — `onBlockPlacedByBuildTool`, `setup`, `isVisible`, `getLevel`, `getRequirements`, `areRequirementsMet`, `getDesc`, `getBlueprintDisplayName`, `getBlueprintName`, `getStructureHandler`, `canPaste` и специализированные переопределения `BlockHutBarracksTower::isVisible`, `BlockHutGateHouse::{use,canRightClickWithoutPermissions}`, `BlockHutTavern::canPlaceAt`, `BlockHutTownHall::{use,getRequirements,canPlaceAt}` в интеграции зданий и чертежей; окна `WindowHutMinPlaceholder`, `WindowHutWorkerModulePlaceholder`, `WindowTownHallColonyReactivate`, `ConnectionModuleWindow` и специализированные окна зданий. Регистрация и снос зданий учитываются группой 4, включая выброс инвентаря через `onRemove`. `playerWillDestroy` в Java-классах `AbstractBlockHut` и `AbstractColonyBlock` не переопределён; обычный `getDestroyProgress` перенесён через `player_break_speed`. TODO(Port) группа 7 — PvP-логика `getDestroyProgress` и `BlockHutTownHall::getValidBreak`.

| `minecolonies:blockhutalchemist` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutarchery` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutbaker` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutbarracks` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutbarrackstower` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutbeekeeper` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutblacksmith` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutbuilder` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutchickenherder` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutcitizen` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutcombatacademy` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutcomposter` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutconcretemixer` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutcook` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutcowboy` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutcrusher` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutdeliveryman` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutdyer` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutenchanter` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutfarmer` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutfisherman` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutfletcher` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutflorist` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutgatehouse` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutglassblower` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutgraveyard` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutguardtower` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhuthospital` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutkitchen` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutlibrary` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutlumberjack` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutmechanic` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutminer` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutmysticalsite` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutnetherworker` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutplantation` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutrabbithutch` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutsawmill` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutschool` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutshepherd` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutsifter` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutsmeltery` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutstable` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutstonemason` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutstonesmeltery` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutswineherder` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhuttavern` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhuttownhall` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutuniversity` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:blockhutwarehouse` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:mediumquarry` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |
| `minecolonies:simplequarry` (block) | перенесено, кроме TODO(Port) групп 4/7 и TODO(Library) | `blocks/hut.rs`; TODO(Port) группы 4/7 и TODO(Library) `horizon-mod-package/src/content.rs::check_block`, `state_for_placement.rs::state_for_placement` — см. общую сверку выше. |

| `minecolonies:sifter_mesh_string` | перенесено | `ItemSifterMesh`: durability 500, stack 1, setNoRepair; шаблон stick. |
| `minecolonies:sifter_mesh_flint` | перенесено | `ItemSifterMesh`: durability 1000, stack 1, setNoRepair; шаблон stick. |
| `minecolonies:sifter_mesh_iron` | перенесено | `ItemSifterMesh`: durability 1500, stack 1, setNoRepair; шаблон stick. |
| `minecolonies:sifter_mesh_diamond` | перенесено | `ItemSifterMesh`: durability 2000, stack 1, setNoRepair; шаблон stick. |

| `minecolonies:scroll_tp` | перенесено, кроме TODO(Library) | Привязка, проверки, телепортация, неудачный исход, частицы и порядок поиска точки. TODO(Library) `horizon-mod-vocab/src/host/mod_state.rs::attachment_query`: другая размерность; `horizon-mod-vocab/src/host/levels.rs::level_send_particles`: распределение частиц; `structurize/src/resource_rules.rs::ResourceRules::is_weak_solid`: опора в неудачном исходе приближённая. |
| `minecolonies:scroll_area_tp` | перенесено, кроме TODO(Library) | Привязка, проверки, групповой телепорт, неудачный исход, частицы и порядок поиска точки. TODO(Library) `horizon-mod-vocab/src/host/mod_state.rs::attachment_query`: другая размерность; `horizon-mod-vocab/src/host/levels.rs::level_send_particles`: распределение частиц. |
| `minecolonies:scroll_buff` | перенесено, кроме TODO(Library) | Stack 16, подсказка и использование; регенерация игрока и жителей, шанс неудачи со слепотой, звук и расход. TODO(Library) `horizon-mod-vocab/src/host/levels.rs::level_send_particles`: распределение частиц отличается от Java. |
| `minecolonies:scroll_guard_help` | частично | Stack 16, подсказка, использование 32 тика с анимацией лука; привязка к колонии и призыв стражи не перенесены. |
| `minecolonies:scroll_highlight` | частично | Stack 16, подсказка, использование 32 тика с анимацией лука; применение эффекта не перенесено. |

| `minecolonies:pirate_hat` | перенесено | Прочность 363, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:pirate_top` | перенесено | Прочность 528, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:pirate_leggins` | перенесено | Прочность 495, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:pirate_boots` | перенесено | Прочность 429, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:pirate_cap` | перенесено | Прочность 165, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:pirate_chest` | перенесено | Прочность 240, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:pirate_legs` | перенесено | Прочность 225, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:pirate_shoes` | перенесено | Прочность 195, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:plate_armor_helmet` | перенесено | Прочность 407, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:plate_armor_chest` | перенесено | Прочность 592, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:plate_armor_legs` | перенесено | Прочность 555, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:plate_armor_boots` | перенесено | Прочность 481, stack 1; материал, броня, ремонт, зачарование и экипировка в `items/armor.rs`. |
| `minecolonies:santa_hat` | перенесено | Прочность 5500, stack 1; материал, броня, отсутствие ремонта, зачарование и экипировка в `items/armor.rs`. |

| `minecolonies:barrel_block` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockconstructiontape` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockhutfield` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockhutplantationfield` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockminecoloniesgrave` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockminecoloniesnamedgrave` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockminecoloniesrack` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:blockpostbox` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. События блока учитываются в отдельной записи блока. |
| `minecolonies:blockstash` (block item) | перенесено | `ItemBlockHut::appendHoverText`: уровень и колония в `items/hut.rs`; регистрация BlockItem. События блока учитываются в отдельной записи блока. |
| `minecolonies:blockwaypoint` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:composted_dirt` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:decorationcontroller` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:farmland` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |
| `minecolonies:floodedfarmland` (block item) | перенесено | Java BlockItem с обычными Item.Properties: stack 64, без durability/food/rarity/fireResistant/remainder; регистрация предмета блока включена. |

| `minecolonies:barrel_block` (block) | перенесено, кроме TODO(Library) | `BlockBarrel::{getRegistryName,createBlockStateDefinition,newBlockEntity,use,getShape,rotate,mirror,getStateForPlacement,canSurvive}`; `TileEntityBarrel::{tick,updateTick,doBarrelCompostTick,useBarrel,consumeNeededItems,findCompostRecipe,updateBlock,saveAdditional,load,getUpdatePacket,getUpdateTag,onDataPacket,setChanged,handleUpdateTag,getItems,isDone,checkIfWorking,addItem,retrieveCompost}`: `blocks/barrel.rs`, `blocks/barrel_be.rs`, регистрация и NBT в `block_entities.rs`; рецепты компоста из data pack, пересечения по минимальной strength. Вызовы `addItem`/`retrieveCompost` рабочим пока не подключены. TODO(Library): `host/block_states.rs::item_block` не сообщает класс `CropBlock`/`StemBlock` для ингредиента `minecolonies:plant`; `host/items.rs::item_default_component` не предоставляет зависящие от стека свойства еды; `content/content_declarations.rs::Block::state_properties` не удаляет лишние состояния шаблона. |
| `minecolonies:blockconstructiontape` (block) | частично | WOOD, hardness/resistance 0, DESTROY, без коллизии; facing и соединения. TODO(Port): события `BlockConstructionTape::updateShape` и `onLand`; replaceable/forceSolidOff не перенесены. |
| `minecolonies:blockhutfield` (block) | частично | strength 10/10, WOOD; состояния facing/half/lantern. TODO(Port): события `BlockScarecrow::use`, `getLightEmission`, `neighborChanged` и block entity. |
| `minecolonies:blockhutplantationfield` (block) | частично | strength 5/1, WOOD; facing/mirror. TODO(Port): block entity и события `BlockPlantationField::use`, `setPlacedBy`. |
| `minecolonies:blockminecoloniesgrave` (block) | перенесено, кроме окна и TODO(Library) | `BlockMinecoloniesGrave::{newBlockEntity,getShape,getCollisionShape,getStateForPlacement,getPlacementState,setPlacedBy,rotate,mirror,use}`: регистрация, формы, состояние и проверка доступа; `blocks/grave.rs`. TODO(Port): `ContainerGrave`, `WindowGrave` — открытие и слоты. TODO(Library): `content/content_declarations.rs::Block::state_properties` не удаляет лишние состояния шаблона; `content/content_declarations.rs::BlockProperties` не задаёт `propagatesSkylightDown(false)`; `hooks/on_block_placed_by.rs::on_block_placed_by` не передаёт непользовательского LivingEntity. |
| `minecolonies:blockminecoloniesnamedgrave` (block) | перенесено, кроме TODO(Library) | `BlockMinecoloniesNamedGrave::{newBlockEntity,getShape,getStateForPlacement,setPlacedBy,canSurvive,rotate,mirror}`: регистрация block entity, форма, состояние, направление игрока и опора; пустая loot table. TODO(Library): `content/content_declarations.rs::Block::state_properties` не удаляет лишние состояния шаблона barrel; `hooks/on_block_placed_by.rs::on_block_placed_by` не передаёт непользовательского LivingEntity. |
| `minecolonies:blockminecoloniesrack` (block) | частично | WOOD, hardness 10, resistance бесконечна; facing/variant. TODO(Library): `crates/horizon-mod-package/src/content.rs::check_block` отклоняет бесконечность. TODO(Port): block entity и `BlockMinecoloniesRack::use`. |
| `minecolonies:blockpostbox` (block) | перенесено, кроме окна и TODO(Library) | `BlockPostBox::{getHutName,getBuildingEntry,getDestroyProgress,getShape}`: регистрация, повёрнутые формы; унаследованные обработчики колонии и контейнер в `hut_lifecycle.rs`, `permissions.rs`, `block_entities.rs`; направление в `blocks/half_hut.rs::Postbox`. TODO(Port): `WindowPostBoxMain`, `WindowPostBoxMinStock`. TODO(Library): `crates/horizon-mod-package/src/content.rs::check_block` отклоняет бесконечность; `hooks/player_break_speed.rs::player_break_speed` не переопределяет итоговый `getDestroyProgress`; `world/snapshots.rs::PlacementContext` не сообщает отсутствие игрока. |
| `minecolonies:blockstash` (block) | перенесено, кроме окна и TODO(Library) | `BlockStash::{getHutName,newBlockEntity,getBuildingEntry,getDestroyProgress,getShape,use}`: регистрация, формы, проверка колонии и доступа в `blocks/half_hut.rs`; доступен обычный инвентарь. TODO(Port): `ContainerBuildingInventory`, `WindowBuildingInventory` — составной инвентарь и окно. TODO(Library): `crates/horizon-mod-package/src/content.rs::check_block` отклоняет бесконечность; `hooks/player_break_speed.rs::player_break_speed` не переопределяет итоговый `getDestroyProgress`; `world/snapshots.rs::PlacementContext` не сообщает отсутствие игрока. |
| `minecolonies:blockwaypoint` (block) | перенесено, кроме TODO(Port) группы 5 | `BlockWaypoint` содержит только свойства блока: WOOD, hardness 0, resistance 1, без коллизии; навигация жителей через waypoint — TODO(Port) группа 5. |
| `minecolonies:colony_banner` (block) | частично | WOOD, hardness/resistance 1, без коллизии, rotation. TODO(Port): block entity `AbstractColonyFlagBanner::newBlockEntity` и `setPlacedBy`. |
| `minecolonies:colony_wall_banner` (block) | частично | WOOD, hardness/resistance 1, без коллизии, facing. TODO(Port): block entity `AbstractColonyFlagBanner::newBlockEntity` и `setPlacedBy`. |
| `minecolonies:colonysign` (block) | частично | WOOD, hardness 5, resistance 1, без коллизии, connected. TODO(Port): block entity `BlockColonySign::newBlockEntity` и `setPlacedBy`. |
| `minecolonies:composted_dirt` (block) | перенесено, кроме TODO(Library) | GRAVEL, hardness 5, resistance 1; block entity зарегистрирован в `block_entities.rs::register`; `blocks/composted_dirt.rs::CompostedDirt` разрешает растения в игре и worldgen. TODO(Library): `hooks/can_sustain_plant.rs::can_sustain_plant` спрашивает только растение над блоком, а Forge передаёт произвольную сторону. Тикание block entity учтено отдельно в разделе block entities. |
| `minecolonies:decorationcontroller` (block) | частично | WOOD, hardness 5, resistance 1, без коллизии, facing/mirror/waterlogged. TODO(Port): block entity и `BlockDecorationController::use`. |
| `minecolonies:farmland` (block) | частично | strength 0.6/0.6, GRAVEL, randomTicks, moisture/waterlogged=false. TODO(Port): события `MinecoloniesFarmland::randomTick`, `fallOn`, `updateShape`. |
| `minecolonies:floodedfarmland` (block) | частично | strength 0.6/0.6, GRAVEL, randomTicks, moisture/waterlogged=true. TODO(Port): события `MinecoloniesFarmland::randomTick`, `fallOn`, `updateShape`. |
| `minecolonies:gate_iron` (block) | перенесено, кроме TODO(Library) | WOOD, hardness 10, resistance 50, noOcclusion; `blocks/gates.rs::{configure,interact,Gate::on_destroyed_by_player,GateItem::on_block_placed_by}`: формы, переключение, удаление частей и заполнение при размещении. TODO(Library): `host/levels.rs::level_level_event` не исключает нажавшего игрока; `content/content_declarations.rs::BlockProperties::render_shape` не задаёт невидимость по состоянию open; `hooks/neighbor_changed.rs::neighbor_changed` не разрешает синхронные изменения блоков для redstone; `hooks/on_block_placed_by.rs::on_block_placed_by` не указывает руку, получает неизменяемый pre-shrink stack и не позволяет расход из раздатчика; `world/types.rs::LevelHost` не раскрывает isFaceSturdy для проверки опоры и canBeReplaced для контекста размещения; `host/levels.rs::level_destroy_block` не предоставляет отдельный `Block.dropResources` с исходной позицией и игроком для уже удалённых частей. |
| `minecolonies:gate_wood` (block) | перенесено, кроме TODO(Library) | WOOD, hardness 7, resistance 35, noOcclusion; `blocks/gates.rs::{configure,interact,Gate::on_destroyed_by_player,GateItem::on_block_placed_by}`: формы, переключение, удаление частей и заполнение при размещении. TODO(Library): `host/levels.rs::level_level_event` не исключает нажавшего игрока; `content/content_declarations.rs::BlockProperties::render_shape` не задаёт невидимость по состоянию open; `hooks/neighbor_changed.rs::neighbor_changed` не разрешает синхронные изменения блоков для redstone; `hooks/on_block_placed_by.rs::on_block_placed_by` не указывает руку, получает неизменяемый pre-shrink stack и не позволяет расход из раздатчика; `world/types.rs::LevelHost` не раскрывает isFaceSturdy для проверки опоры и canBeReplaced для контекста размещения; `host/levels.rs::level_destroy_block` не предоставляет отдельный `Block.dropResources` с исходной позицией и игроком для уже удалённых частей. |
| `minecolonies:colony_banner` (block item) | частично | BannerItem stack 16; TODO(Library): `crates/horizon-mod-package/src/content.rs::check_block` не принимает wall_block для флагов. TODO(Port): `ItemColonyFlagBanner::useOn`. |
| `minecolonies:colonysign` (block item) | частично | BlockItem stack 64. TODO(Port): `ItemColonySign::canPlace` и `useOn`. |
| `minecolonies:gate_iron` (block item) | перенесено | `ItemGate` использует обычные Item.Properties; `items/gates.rs::GateHint::tooltip`: подсказка размеров 6×8 и площади 48. |
| `minecolonies:gate_wood` (block item) | перенесено | `ItemGate` использует обычные Item.Properties; `items/gates.rs::GateHint::tooltip`: подсказка размеров 6×5 и площади 30. |
| `minecolonies:adventure_token` | перенесено, кроме TODO(Library) | Item.Properties по умолчанию; `items/tooltips.rs::Hint::tooltip`: подсказка `ItemAdventureToken::appendHoverText`; `items/adventure_token.rs::{TokenName::highlight_tip,item_tooltip}`: имя над панелью и в подсказке инвентаря. TODO(Library): `hooks/highlight_tip.rs::highlight_tip` и `hooks/item_tooltip.rs::item_tooltip` не заменяют `ItemStack.getHoverName` во всех остальных контекстах. |
| `minecolonies:ancienttome` | частично | stack 64; TODO(Port): событие `ItemAncientTome::inventoryTick` и `isFoil`. |
| `minecolonies:assistanthammer_diamond` | частично | durability 1000, stack 1; TODO(Port): событие использования молотка и радиус 3 (`ItemAssistantHammer::useOn`, `use`). |
| `minecolonies:assistanthammer_gold` | частично | durability 200, stack 1; TODO(Port): событие использования молотка и радиус 1 (`ItemAssistantHammer::useOn`, `use`). |
| `minecolonies:assistanthammer_iron` | частично | durability 400, stack 1; TODO(Port): событие использования молотка и радиус 2 (`ItemAssistantHammer::useOn`, `use`). |
| `minecolonies:banner_rally_guards` | частично | stack 1, durability 0. TODO(Port): события `ItemBannerRallyGuards::useOn` и `use`. |
| `minecolonies:bread_dough` | перенесено | `AbstractItemMinecolonies`: stack 64 (`Constants.STACKSIZE`), иных свойств и собственного поведения нет; шаблон stick. |
| `minecolonies:build_goggles` | перенесено, кроме TODO(Port) группы 4 | Stack 1, durability 22, rarity UNCOMMON, без ремонта; экипировка и обе строки подсказки. TODO(Port) группа 4: подключить состояние и горячую клавишу `ColonyBlueprintRenderer::willRenderBlueprints`; до этого показывается Java-значение по умолчанию. |
| `minecolonies:cake_batter` | перенесено | `AbstractItemMinecolonies`: stack 64 (`Constants.STACKSIZE`), иных свойств и собственного поведения нет; шаблон stick. |
| `minecolonies:chiefsword` | частично | шаблон diamond_sword, durability 1561, stack 1. TODO(Port): `ItemChiefSword::inventoryTick` и `hurtEnemy`. |
| `minecolonies:chorus_bread` | перенесено, кроме окна и TODO(Library) | Еда 5/20, alwaysEat, tier 2, подсказки и телепорт на поверхность в Overworld. TODO(Port) группа 4: скрытие tier в `WindowCitizenInventory`; TODO(Library) `structurize/src/resource_rules.rs::ResourceRules::is_weak_solid`: определение опоры приближённое. |
| `minecolonies:clipboard` | перенесено, кроме окна | Stack 64, привязка к хижине, сообщения и использование; TODO(Port) группа 4: `WindowClipBoard`. |
| `minecolonies:colonymap` | перенесено, кроме окна | Stack 64, привязка к хижине, сообщения и использование; TODO(Port) группа 4: `WindowColonyMap`. |
| `minecolonies:compost` | частично | stack 64; TODO(Port): событие `ItemCompost::useOn` (рост культур). |
| `minecolonies:cookie_dough` | перенесено | `AbstractItemMinecolonies`: stack 64 (`Constants.STACKSIZE`), иных свойств и собственного поведения нет; шаблон stick. |
| `minecolonies:firearrow` | частично | шаблон arrow, stack 64. TODO(Port): снаряд `ItemFireArrow::createArrow` и `createEntity`. |
| `minecolonies:golden_bread` | перенесено, кроме окна и TODO(Library) | `ItemGoldenBread::{finishUsingItem,appendHoverText}`, `ItemFood::{getTooltipImage,getUseDuration,getTier}`: еда 5/6, tier 1, подсказки и лечение на 4 в `items/{food,tooltips,bread}.rs`. TODO(Library): `hooks/living_entity_use_item_finish.rs::living_entity_use_item_finish` вызывается после стандартного употребления, а Java лечит до него. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:iron_scimitar` | перенесено | Iron SwordItem: шаблон iron_sword, stack 1, durability 250. |
| `minecolonies:magicpotion` | перенесено | `ItemMagicPotion`: stack 16, иных свойств и собственного поведения нет; шаблон stick. |
| `minecolonies:milky_bread` | перенесено, кроме окна и TODO(Library) | `ItemMilkyBread::{finishUsingItem,appendHoverText}`, `ItemFood::{getTooltipImage,getUseDuration,getTier}`: еда 5/6, tier 1 и подсказки в `items/{food,tooltips}.rs`. TODO(Library): `crates/horizon-mod-vocab/src/host/living.rs::living_effects` не предоставляет средства излечения эффектов для Forge `curePotionEffects(milk_bucket)`; лечение эффектов не выполняется. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:mistletoe` | перенесено | `AbstractItemMinecolonies`: stack 64 (`Constants.STACKSIZE`), иных свойств и собственного поведения нет; шаблон stick. |
| `minecolonies:pharaoscepter` | частично | шаблон bow, stack 1, durability 384. TODO(Port): снаряд и события `ItemPharaoScepter::releaseUsing`, `customArrow`. |
| `minecolonies:questlog` | перенесено, кроме окна | Stack 64, привязка к хижине, сообщения и использование; TODO(Port) группа 4: `WindowQuestLog`. |
| `minecolonies:raw_pumpkin_pie` | перенесено | `AbstractItemMinecolonies`: stack 64 (`Constants.STACKSIZE`), иных свойств и собственного поведения нет; шаблон stick. |
| `minecolonies:resourcescroll` | частично | stack 64. TODO(Port): меню и события `ItemResourceScroll::use`, `useOn`, `appendHoverText`. |
| `minecolonies:scan_analyzer` | частично | stack 1, rarity UNCOMMON, без ремонта, durability 0. TODO(Port): события `ItemScanAnalyzer::useOn`, `use`, `saveStructure`. |
| `minecolonies:scepterbeekeeper` | частично | stack 1. TODO(Port): события `ItemScepterBeekeeper::useOn` и `getOverlayBoxes`. |
| `minecolonies:scepterguard` | частично | stack 1, durability 2. TODO(Port): событие `ItemScepterGuard::useOn`. |
| `minecolonies:scepterlumberjack` | частично | stack 1. TODO(Port): события `ItemScepterLumberjack::useOn`, `getDestroySpeed` и `getOverlayBoxes`. |
| `minecolonies:scepterpermission` | частично | stack 1, durability 2. TODO(Port): события `ItemScepterPermission::useOn`, `use`, `getOverlayBoxes`. |
| `minecolonies:spear` | частично | шаблон trident, stack 1, durability 250. TODO(Port): снаряд `ItemSpear::releaseUsing`, `getDamage` и рендер. |
| `minecolonies:sugary_bread` | перенесено, кроме окна и TODO(Library) | `ItemSugaryBread::{finishUsingItem,appendHoverText}`, `ItemFood::{getTooltipImage,getUseDuration,getTier}`: еда 6/8.4, tier 1, скорость 600 тиков, подсказки и снятие яда в `items/{food,tooltips,bread}.rs`. TODO(Library): `hooks/living_entity_use_item_finish.rs::living_entity_use_item_finish` вызывается после стандартного употребления, а Java снимает яд до него. TODO(Port): `WindowCitizenInventory` — скрытие tier; `RestaurantMenuModuleWindow` — изображение ингредиентов. |
| `minecolonies:supplycampdeployer` | частично | stack 1. TODO(Port): меню и событие `ItemSupplyCampDeployer::useOn` и `use`. |
| `minecolonies:supplychestdeployer` | частично | stack 1. TODO(Port): меню и событие `ItemSupplyChestDeployer::useOn` и `use`. |

Источник: `ModItemsInitializer.java:241–244`, `ItemLargeBottle.java:37–40,44–120`.
