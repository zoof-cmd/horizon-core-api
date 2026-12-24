# Отдельные символы HCA на официальном SDK `fe2aeab`

Сверка HCA `86fa19451ae9124356b90685eaae18276ca37c5f` с
`horizon-rust/horizon@fe2aeab55844548807f4d4569ef6d4eae54906b1`.
Это приложение, не замена основной матрицы. Индекс строк — `docs/api-index.md`
в указанном срезе HCA. Индекс содержит **155 строк**, каждая учтена в реестре
ниже. В составной строке наличие проверенного отдельного символа не означает
сверки всех остальных символов этой строки.

Пути:

* `H/...` — HCA `mod/src/...`.
* `V/...` — исходники upstream `crates/horizon-mod-vocab/src/...` в
  `/home/zoofpc/horizon-official-fe2aeab/source/horizon-fe2aeab/`.
* `G/...` — официальное сгенерированное API из проверенного release
  `api-source.tar.xz`, каталог
  `/home/zoofpc/horizon-official-fe2aeab/sdk-source/crates/horizon-mod-vocab/generated/`.
  Оно важно: объявление hook в `V` само по себе не показывает все поля события.
* `R/...` — upstream `crates/horizon-mod-runtime/src/...`.
* `K/...` — upstream `crates/horizon-core/src/...`.

Номера строк относятся только к этому SHA / архиву; проверка релиза и его
контрольных сумм — в `official-release.md`. Статусы:

* **ОБЪЯВЛЕН** — совпадающий по назначению элемент найден в публичном
  исходнике или сгенерированном API; указанные параметры прочитаны.
  Это не утверждение об успешной компиляции всего HCA или семантике в игре.
* **РАСХОЖДЕНИЕ** — в проверенном интерфейсе отсутствует конкретный
  используемый HCA метод/поле, либо HCA явно реализует заглушку; подробности
  даны в строке. Поиск имени не исключает иного решения.
* **ЧАСТИЧНО** — найден только примитив или ограниченная семантика.
* **НЕ ПРОВЕРЕНО** — нет достаточных данных для заключения о заявленном
  поведении. Это не PASS и не FAIL.

**Runtime и сборка:** ничего не запускалось; ни один статус не является
результатом сборки, игрового теста, Cargo.lock или проверки платформы.
Тесты далее — план. Сохранения, сетевую доставку и поведение нескольких
клиентов необходимо проверять отдельно.

## Точные исключения и устаревшие формулировки

| Символ HCA и строка индекса | Сверка при `fe2aeab` | Последствие и проверка |
| --- | --- | --- |
| `interaction::USE_ENTITY.register_with_player`, индекс 149 | **РАСХОЖДЕНИЕ:** HCA `H/interaction.rs:70-74` обращается к `event.player`; официальный `G/mod_api_generated.rs:14810-14821` перечисляет только `dimension`, `hand`, `entity`, `kind`, `stack`. Поля `player` нет. `entity` — цель, а не кликнувший. | Историческое утверждение индекса о передаче кликнувшего не применимо к этому SDK; ожидается ошибка обращения к полю, но компиляция не выполнялась. Нужен проверенный hook/mixin или upstream API, без догадки по ближайшему игроку. Два игрока, обе стороны и руки; `tools/interact-test.sh` дополнить. |
| `forge::PlayerInteractEvent::EntityInteract`, индекс 149 | **ЧАСТИЧНО:** HCA `H/lib.rs:820-829`, `H/forge/event.rs:721-729`; официальный `G/mod_api_generated.rs:3781,14813-14821` передаёт цель и прочие поля, но не clicker. Сам Forge-адаптер не пробрасывает кликнувшего. | Нельзя распространить утверждение индекса о clicker на этот символ; отдельно тестировать Forge/Fabric и не сводить их к одному контракту. |
| `fabric::FabricLoader::is_mod_loaded`, `forge::ModList::is_loaded`, индекс 83 | **РАСХОЖДЕНИЕ / заглушка HCA:** `H/loader.rs:13-14,42-46` безусловно `false`. На выбранном SDK уже есть `V/host/config.rs:14-20` `loaded_mod_ids()` и `:21-26` `mods()`: загруженные при старте пакеты, а не пользовательский переключатель `on()` (`:43-48`). | Историческое объяснение «SDK не предоставляет запрос» устарело. Для использования API требуется решить передачу `Host`: нынешняя публичная сигнатура его не принимает. Не менять её без согласования. Тесты: присутствующий/отсутствующий ID и выключенный toggle, до/после старта. |
| `fabric::PlayerBlockBreakEvents::AFTER`, индекс 146 | **РАСХОЖДЕНИЕ / заглушка HCA:** слушатели `H/interaction.rs:95-103` не вызываются. В выбранном SDK есть `V/hooks/player_destroyed_block.rs:3-15,19-24`: блок уже удалён, но callback до дропов; saved BE — снимок, не живой объект. | Старое обоснование индекса об отсутствии любой post-removal фазы устарело. Это **кандидат** для AFTER, не доказательство полного совпадения Fabric-фазы. Тест: успешное разрушение, creative, запрет и порядок дропа; не запускался. |
| `fabric::PlayerBlockBreakEvents::CANCELED`, индекс 146 | **РАСХОЖДЕНИЕ / заглушка HCA:** `H/interaction.rs:95-103`; найденный выше post-removal hook прямо исключает отменённое разрушение (`V/hooks/player_destroyed_block.rs:13-15`). | Его нельзя использовать как CANCELED. Требуется отдельно исследовать все исходы отказа и соответствующий официальный hook; тестировать отмену до и после иных проверок. |
| `world::Level::play_level_event_except`, индекс 48 | **РАСХОЖДЕНИЕ:** HCA `H/world/mod.rs:169-176` вызывает `level_event_except`; сгенерированный публичный `LevelRef::level_event` `G/mod_api_generated_host.rs:3623` принимает только host/id/pos/data, а `V/host/levels.rs:2090-2098` явно описывает рассылку всем. Исключающий одноимённый публичный метод в выбранном SDK не найден. | Не заменять broadcast или успешным no-op. Нужна точная адресация и отдельная проверка mixin/запрос upstream; `tools/level-event-test.sh` дополнить наблюдением владельца и гостя. |
| `world::Level::spawn_mob_unfinalized`, индекс 47 | **РАСХОЖДЕНИЕ:** HCA `H/world/mod.rs:203-214` вызывает одноимённый fork-метод. Публичный `G/mod_api_generated_host.rs:3084` / `V/host/levels.rs:1174-1196` — `spawn_mob` с `reason` и финализацией. Одноимённый unfinalized метод не найден. | Обычный spawn не эквивалентен. `tools/spawn-unfinalized-test.sh`: сравнить finalize hook, join и отказ. |
| `world::LivingEntity::set_max_air_supply`, индекс 45 | **РАСХОЖДЕНИЕ:** HCA `H/world/living.rs:19-25` вызывает setter максимума. `V/host/entities.rs:697-703,1478` имеет чтение текущего/максимального воздуха и запись **текущего**, а одноимённый setter максимума не найден. | Нельзя подменить восстановлением текущего воздуха. `tools/max-air-test.sh`: дыхание, clamp, рестарт, два игрока и отдельно клиентская полоса. |
| Дополнительно к индексу 149: `UseBlockCallback`, `UseItemCallback` — не `UseEntityCallback` | **ОБЪЯВЛЕН / ограничено:** `H/interaction.rs:9-26` передаёт исходное SDK event; `V/built.rs:164-170,197-205` содержит UUID `player` для item/block. Forge `RightClickArgs` в `H/forge/event.rs:736-743` его не содержит. | Callback события и Forge-обёртка имеют разный набор полей; клиентский `PlayerRef` и корректность UUID проверить в игре. |
| `forge::LivingHealEvent`, индекс 35 | **ЧАСТИЧНО:** `H/lib.rs:371` реализует hook; `G/mod_api_generated.rs:18203-18216` теперь содержит `living: &dyn LivingEntityView` наряду с ID и amount. Это read-only view, не `&mut ServerHost`. | Историческое описание «только loop context и ID» неполно для выбранного SDK. Проверить, какие поля view доступны и как использовать без смены публичного API. |
| `forge::EntityLeaveLevelEvent`, индекс 38 | **ЧАСТИЧНО:** HCA hook `H/lib.rs:437`; `G/mod_api_generated.rs:14888-14898` дополнительно содержит `reason` и `stack`. | Наличие полей не доказывает, что HCA уже их транслирует в публичное событие; проверить адаптер и политику совместимости отдельно. |

## Объявленные примитивы: каждый символ отдельно

Во всех строках статус «объявлен» относится **только к указанному примитиву**,
не к полному контракту строки индекса. Отказы, области видимости и обратная
совместимость старого consumer-пакета требуют проверки.

| Символ HCA (индекс) | Проверенный официальный символ / статус и граница |
| --- | --- |
| `Level::biome_at` (46), `H/world/mod.rs:110-112` | **ОБЪЯВЛЕН:** `LevelRef::biome_at`, `G/mod_api_generated_host.rs:2384`; результат `Option<String>`, без обещания доступности чанка. |
| `Level::is_raining` (46), `H/world/mod.rs:114` | **ОБЪЯВЛЕН:** `LevelRef::is_raining`, `G/mod_api_generated_host.rs:2842`, результат `Option<bool>`. |
| `Level::can_see_sky` (46), `H/world/mod.rs:117-119` | **ОБЪЯВЛЕН:** `LevelRef::can_see_sky`, `G/mod_api_generated_host.rs:2917`, результат `Option<bool>`. |
| `Level::has_water_ticket` (46), `H/world/mod.rs:122-124` | **ОБЪЯВЛЕН:** `LevelRef::has_water_ticket`, `G/mod_api_generated_host.rs:2281`; при отсутствии backend возвращает `false`. |
| `Level::add_water_ticket` (46), `H/world/mod.rs:129-132` | **ОБЪЯВЛЕН:** `LevelRef::add_water_ticket`, `G/mod_api_generated_host.rs:3068`; возвращает `Option<WaterTicket>`. |
| `Level::remove_water_ticket` (46), `H/world/mod.rs:135-137` | **ОБЪЯВЛЕН:** `WaterTicket::remove`, `G/mod_api_generated_host.rs:7177`; возвращает `bool`. |
| `Level::play_level_event` (48), `H/world/mod.rs:165-168` | **ОБЪЯВЛЕН:** `LevelRef::level_event`, `G/mod_api_generated_host.rs:3623`. Только broadcast; отдельный except — исключение выше. |
| `Level::spawn_item_with_motion` (10), `H/world/mod.rs:230-233` | **ОБЪЯВЛЕН:** `LevelRef::spawn_item_with_motion`, `G/mod_api_generated_host.rs:3764`, с вложенным `Result<Option<EntityRef>, StackWriteError>`. |
| `Level::drop_item_stack` (10), `H/world/mod.rs:243-260` | **ЧАСТИЧНО:** собственное разбиение HCA поверх предыдущего SDK spawn; общий атомарный drop не предоставляется этим вызовом. Ошибки после уже созданных частей сохраняются в результате. |
| `Player::get_inventory` (49), `H/world/player.rs:19-21` | **ОБЪЯВЛЕН:** `PlayerRef::inventory_slots`, `G/mod_api_generated_host.rs:5813`; возвращает snapshot, не live inventory. |
| `Player::add_item` (49), `H/world/player.rs:44-46` | **ОБЪЯВЛЕН:** `PlayerRef::give_stack`, `G/mod_api_generated_host.rs:6844`; семантику overflow проверить. |
| `Player::drop` (49), `H/world/player.rs:48-50` | **ОБЪЯВЛЕН:** `PlayerRef::drop_stack`, `G/mod_api_generated_host.rs:6521`; `Option<ItemStack>` в результате не является entity handle. |
| `Player::give_experience_points` (49), `H/world/player.rs:51-53` | **ОБЪЯВЛЕН:** `PlayerRef::give_experience_points`, `G/mod_api_generated_host.rs:6553`; аргумент `u32`, результат `bool`. |
| `Player::give_experience_levels` (дополнение к 49), `H/world/player.rs:54-56` | **ОБЪЯВЛЕН:** `PlayerRef::give_levels`, `G/mod_api_generated_host.rs:6558`; аргумент `i32`. |
| `Navigation::move_to` (118), `H/mob_ai.rs:63-67` | **ОБЪЯВЛЕН:** `V/host/mobs.rs:328` `mob_move_to`; `true` не доказывает достижения цели. |
| `Navigation::is_done` (118), `H/mob_ai.rs:68-70` | **ОБЪЯВЛЕН:** `V/host/mobs.rs:64` `mob_is_done` возвращает `Option<bool>`; отсутствие пути не означает прибытие. |
| `Navigation::position` (9), `H/mob_ai.rs:71-75` | **ОБЪЯВЛЕН:** `V/host/entities.rs:217` `entity_position`; отсутствие entity означает `None`. |
| `Navigation::distance_to` (9), `H/mob_ai.rs:76-81` | **ЧАСТИЧНО:** расстояние вычисляется библиотекой по `entity_position` (`V/host/entities.rs:217`), а не готовым SDK path-distance API. |
| `Navigation::arrived_at` (9), `H/mob_ai.rs:82-87` | **ЧАСТИЧНО:** локальное сравнение расстояния и tolerance, не сигнал планировщика пути (`V/host/mobs.rs:64`). |
| `ItemStackExt::food_properties` (8), `H/items.rs:232-242,261-265` | **ОБЪЯВЛЕН примитив:** `ItemResource::value`, `V/content/resource.rs:189`; компонент food разбирает HCA, cure и тара не следуют из чтения. |
| `items::FoodInfo::saturation_modifier` (8), `H/items.rs:198-224` | **ЧАСТИЧНО:** формула HCA поверх результата предыдущего примитива; эквивалентность Java при всех значениях не проверена. |
| `nbt_hash::java_hash_code` (7), `H/nbt_hash.rs:66` | **ЧАСТИЧНО:** библиотечная формула над SDK `Tag`; соответствующий базовый тип `K/nbt.rs:80`. Это не готовый upstream Java hash. |
| `nbt_hash::compound_hash_code` (7), `H/nbt_hash.rs:69` | **ЧАСТИЧНО:** библиотечная формула для `Compound`; `K/nbt.rs:73`. JVM oracle не запускался, наличие исходного legacy NBT отдельно не доказано. |
| `fabric::AttachmentRegistry` (21), `H/attachments.rs:5` | **ЧАСТИЧНО:** persistent descriptors/get/set предоставляет `R/attachments.rs:143,479,505,542`. Владельца, гостя и восстановление после рестарта отдельно проверить. |
| `ResourceManager::get_resource` (зависимость 161), `H/resources.rs:22-24` | **ЧАСТИЧНО:** читает snapshot reload context; публичный live lookup по полному ID отдельно `V/host/resources.rs:20`. Не смешивать ID без расширения и полный путь. |
| `ResourceManager::list_resources` (зависимость 161), `H/resources.rs:25-27` | **ЧАСТИЧНО:** список converter snapshot; `V/host/resources.rs:39-48` — отдельный публичный listing по directory/suffix вне этой обёртки. |
| `ResourceIndexHandle::current` (161), `H/resources.rs:76-84` | **ЧАСТИЧНО:** snapshot после успешного reload, не live pack history; исходный reload hook `V/hooks/add_server_reload_listeners.rs:17`. |
| `transfer::simulate_insert` (82), `H/transfer.rs:75-78` | **ЧАСТИЧНО:** HCA прерывает пробную транзакцию; контракт `ResourceHandler` — `V/content/resource.rs:532`, lifecycle — `V/host/mod_state.rs:35-41`. Вложенные и сторонние handlers не испытаны. |
| `transfer::move_exact` (82), `H/transfer.rs:80-85` | **ЧАСТИЧНО:** использует тот же journal handler; атомарность при вложенной транзакции и независимых handlers требует игрового теста. |
| `FabricLoader::get_game_dir` (86), `H/loader.rs:16-17` | **ОБЪЯВЛЕН:** `Host::instance_dir`, `V/host/config.rs:92-103`; только World phase. |
| `FabricLoader::get_config_dir` (85), `H/loader.rs:19-22` | **ЧАСТИЧНО:** HCA добавляет `config` к `instance_dir`; это не доказательство расположения конфигурации другого мода (`V/host/config.rs:60-71`). |
| `FabricLoader::get_environment_type` (86), `H/loader.rs:24-25` | **ОБЪЯВЛЕН:** `Host::dist`, `V/host/config.rs:8-10`; физический процесс, не logical side. |
| `FabricLoader::is_development_environment` (84), `H/loader.rs:27-28` | **РАСХОЖДЕНИЕ / заглушка HCA:** всегда `false`; точный официальный эквивалент не установлен. Не считать `dist` признаком dev. |
| `fabric::ServerTickEvents::*` (157), `H/lib.rs:1030` | **ЧАСТИЧНО:** SDK hook `G/mod_api_generated.rs:3476` принимает `&mut dyn ServerHost` и event; соответствие всех HCA фаз и порядка отдельно не установлено. |
| `fabric::ClientTickEvents::*` (158) | **ЧАСТИЧНО:** `G/mod_api_generated.rs:7492,7497` содержит отдельные pre/post client hooks. Сопоставление регистрации HCA и исполнения на title screen отдельно не тестировалось. |
| `items::Item::get_use_animation` (101), `H/items.rs:50,73-75` | **ОБЪЯВЛЕН:** `ItemPart::use_animation`, `G/mod_api_generated.rs:13366` — `&dyn ClientHost`, mutable event. Порядок Parts и фактическая анимация не проверены. |
| `items::Item::get_use_duration` (101), `H/items.rs:49,70-72` | **ОБЪЯВЛЕН:** `ItemPart::use_duration`, `G/mod_api_generated.rs:13358` — `&dyn Host`, mutable event. |
| `fabric::DataComponentType` (154), `H/components.rs` | **ЧАСТИЧНО:** SDK `ItemStack::get`/`set` (`V/item/item_stack.rs:495,509`) и `components` (`:572`) — составляющие, не подтверждение полной Java codec/network parity. |
| `fabric::AttackBlockCallback` (148), `H/interaction.rs:77-83` | **ОБЪЯВЛЕН ограниченный hook:** `V/hooks/left_click_block.rs:19`; источник описывает server-side контекст, клиентскую prediction нельзя вывести из server cancellation. |
| `fabric::PlayerBlockBreakEvents::BEFORE` (147), `H/interaction.rs:86-93` | **ОБЪЯВЛЕН:** `G/mod_api_generated.rs:3594` `break_block` принимает server host и event, возвращает `Flow`; все ранние отказы и контекст не покрыты этим фактом. |

## Реестр всех строк индекса

Номер — номер строки таблицы в [`api-index.md`](api-index.md) на указанном
HCA SHA. **155/155 строк перечислены**; счётчик проверенных частей и полностью
непроверенных строк приведён после таблицы. Статус `ЧАСТИЧНО` означает, что
прочитана хотя бы одна указанная SDK-точка, но не весь составной контракт.
`РАСХОЖДЕНИЕ` указывает только на конкретное исключение, не на весь набор
символов в строке. `ТРЕБУЕТ ПРОВЕРКИ` означает, что сопоставление пока не
установлено; это не утверждение об отсутствии API.

| Строка индекса | Статус и подтверждение / что осталось |
| ---: | --- |
| 7 | ЧАСТИЧНО — `java_hash_code`, `compound_hash_code`: `K/nbt.rs:73,80`; JVM oracle не запускался. |
| 8 | ЧАСТИЧНО — `food_properties`: `V/content/resource.rs:189`; не проверены все методы `FoodInfo`. |
| 9 | ЧАСТИЧНО — position/distance/arrival: `V/host/entities.rs:217`, `V/host/mobs.rs:64`; `MoveTask` целиком требует проверки. |
| 10 | ЧАСТИЧНО — item spawn/motion: `G/mod_api_generated_host.rs:3764`; Java RNG и полный drop требуют проверки. |
| 11 | ЧАСТИЧНО — `living_knockback`: `H/lib.rs:126`, `G/mod_api_generated.rs:4540`; поля и runtime требуют проверки. |
| 12 | ЧАСТИЧНО — `baby_entity_spawn`: `H/lib.rs:139`, `G/mod_api_generated.rs:6707`; детали порождения требуют проверки. |
| 13 | ТРЕБУЕТ ПРОВЕРКИ — регистратор и renderer factory. |
| 14 | ТРЕБУЕТ ПРОВЕРКИ — GeoBlockEntity и очистка кэша. |
| 15 | ТРЕБУЕТ ПРОВЕРКИ — register_tick и hurt_server. |
| 16 | ТРЕБУЕТ ПРОВЕРКИ — ProjectileBehavior. |
| 17 | ЧАСТИЧНО — attachment get/set: `R/attachments.rs:479,505,542`; entity data и codec/sync целиком требуют проверки. |
| 18 | ЧАСТИЧНО — hooks `tags_updated`, `player_start_tracking`, `player_stop_tracking`: `G/mod_api_generated.rs:11536,4799,4810`; семантика snapshots требует проверки. |
| 19 | ТРЕБУЕТ ПРОВЕРКИ — use-item phases и stack event. |
| 20 | ТРЕБУЕТ ПРОВЕРКИ — dynamic registries и синхронизация. |
| 21 | ЧАСТИЧНО — attachment descriptor: `R/attachments.rs:143,479,542`; codec/сеть/сохранение требуют проверки. |
| 22 | ТРЕБУЕТ ПРОВЕРКИ — HUD registration и ownership. |
| 23 | ТРЕБУЕТ ПРОВЕРКИ — Curios/Trinkets. |
| 24 | ТРЕБУЕТ ПРОВЕРКИ — ModConfig. |
| 25 | ЧАСТИЧНО — `register_commands`: `H/lib.rs:237`, `G/mod_api_generated.rs:3552`; аргументы команд требуют проверки. |
| 26 | ТРЕБУЕТ ПРОВЕРКИ — отправка и получение сообщений. |
| 27 | ЧАСТИЧНО — `projectile_impact`: `H/lib.rs:248`, `G/mod_api_generated.rs:4704`; семейства попаданий требуют проверки. |
| 28 | ТРЕБУЕТ ПРОВЕРКИ — разрешение и прекращение сна. |
| 29 | ТРЕБУЕТ ПРОВЕРКИ — изменение экипировки. |
| 30 | ЧАСТИЧНО — `entity_place`, `farmland_trample`: `G/mod_api_generated.rs:8252,8414`; данные и все пути размещения требуют проверки. |
| 31 | ЧАСТИЧНО — `explosion_start`, `explosion_detonate`: `G/mod_api_generated.rs:8347,3689`; порядок и write-back требуют проверки. |
| 32 | ЧАСТИЧНО — `player_xp_change`: `G/mod_api_generated.rs:9939`; level-change и другие поля требуют проверки. |
| 33 | ТРЕБУЕТ ПРОВЕРКИ — события эффектов. |
| 34 | ТРЕБУЕТ ПРОВЕРКИ — критический удар. |
| 35 | ЧАСТИЧНО — `living_heal`: `G/mod_api_generated.rs:18203`; jump/fall требуют проверки. |
| 36 | ТРЕБУЕТ ПРОВЕРКИ — load/unload уровня. |
| 37 | ТРЕБУЕТ ПРОВЕРКИ — clone и copy-from. |
| 38 | ЧАСТИЧНО — join и leave hooks: `G/mod_api_generated.rs:3843,3900,14891`; полнота участников и timing требуют проверки. |
| 39 | ТРЕБУЕТ ПРОВЕРКИ — respawn. |
| 40 | ЧАСТИЧНО — `living_death`: `H/lib.rs:446`, `G/mod_api_generated.rs:8966`; конкретные callback и исходы требуют проверки. |
| 41 | ТРЕБУЕТ ПРОВЕРКИ — GeoEntityRenderer и кэш. |
| 42 | ТРЕБУЕТ ПРОВЕРКИ — renderer registry, модели и слои. |
| 43 | ТРЕБУЕТ ПРОВЕРКИ — EntityRenderersEvent. |
| 44 | ЧАСТИЧНО — entity/particles/set-block: `V/host/levels.rs:494,1397,2029`; sound и полный контракт требуют проверки. |
| 45 | РАСХОЖДЕНИЕ — отсутствует setter максимума: `V/host/entities.rs:697,703,1478`; подробности выше. |
| 46 | ЧАСТИЧНО — шесть level read/ticket примитивов: `G/mod_api_generated_host.rs:2281,2384,2842,2917,3068,7177`; runtime не проверен. |
| 47 | РАСХОЖДЕНИЕ — `spawn_mob_unfinalized` не найден; `V/host/levels.rs:1174-1196` финализирует spawn. |
| 48 | РАСХОЖДЕНИЕ — broadcast есть, исключающий метод не найден: `V/host/levels.rs:2090-2098`. |
| 49 | ЧАСТИЧНО — inventory/give/drop/XP: `G/mod_api_generated_host.rs:5813,6521,6553,6844`; runtime не проверен. |
| 50 | ТРЕБУЕТ ПРОВЕРКИ — `world::ItemStackExt` и durability. |
| 51 | ТРЕБУЕТ ПРОВЕРКИ — LocalInventoryStorage. |
| 52 | ТРЕБУЕТ ПРОВЕРКИ — MenuScreens/HandledScreens. |
| 53 | ТРЕБУЕТ ПРОВЕРКИ — AbstractContainerMenu. |
| 54 | ТРЕБУЕТ ПРОВЕРКИ — DeferredRegister. |
| 55 | ТРЕБУЕТ ПРОВЕРКИ — Registries/Registry. |
| 56 | ТРЕБУЕТ ПРОВЕРКИ — TillableBlockRegistry. |
| 57 | ТРЕБУЕТ ПРОВЕРКИ — StrippableBlockRegistry. |
| 58 | ТРЕБУЕТ ПРОВЕРКИ — FlammableBlockRegistry. |
| 59 | ТРЕБУЕТ ПРОВЕРКИ — CompostingChanceRegistry. |
| 60 | ТРЕБУЕТ ПРОВЕРКИ — FuelRegistry. |
| 61 | ТРЕБУЕТ ПРОВЕРКИ — BiomeModifications/BiomeModifier. |
| 62 | ТРЕБУЕТ ПРОВЕРКИ — регистрация атрибутов. |
| 63 | ТРЕБУЕТ ПРОВЕРКИ — loot-table events. |
| 64 | ТРЕБУЕТ ПРОВЕРКИ — ItemGroupEvents. |
| 65 | ТРЕБУЕТ ПРОВЕРКИ — BuildCreativeModeTabContentsEvent. |
| 66 | ТРЕБУЕТ ПРОВЕРКИ — DataMapType. |
| 67 | ТРЕБУЕТ ПРОВЕРКИ — ScreenEvent input Post. |
| 68 | ТРЕБУЕТ ПРОВЕРКИ — ScreenEvent Opening/Render. |
| 69 | ТРЕБУЕТ ПРОВЕРКИ — BLOCK_OUTLINE. |
| 70 | ТРЕБУЕТ ПРОВЕРКИ — RenderPlayerEvent/RenderHandEvent. |
| 71 | ТРЕБУЕТ ПРОВЕРКИ — viewport и FOV. |
| 72 | ТРЕБУЕТ ПРОВЕРКИ — client lifecycle и connection events. |
| 73 | ТРЕБУЕТ ПРОВЕРКИ — block color providers. |
| 74 | ТРЕБУЕТ ПРОВЕРКИ — particle providers. |
| 75 | ТРЕБУЕТ ПРОВЕРКИ — WorldRenderEvents::LAST. |
| 76 | ТРЕБУЕТ ПРОВЕРКИ — регистрация menu screens. |
| 77 | ТРЕБУЕТ ПРОВЕРКИ — keyboard/mouse screen events. |
| 78 | ТРЕБУЕТ ПРОВЕРКИ — init/remove/render screen events. |
| 79 | ТРЕБУЕТ ПРОВЕРКИ — key binding. |
| 80 | ТРЕБУЕТ ПРОВЕРКИ — client/server setup phases. |
| 81 | ТРЕБУЕТ ПРОВЕРКИ — CCA component и respawn strategy. |
| 82 | ЧАСТИЧНО — `simulate_insert`/`move_exact`: `V/content/resource.rs:532`, `V/host/mod_state.rs:35-41`; транзакционная семантика в игре не проверена. |
| 83 | РАСХОЖДЕНИЕ — HCA всегда `false`, но `V/host/config.rs:14-26` содержит loaded-mod query. |
| 84 | РАСХОЖДЕНИЕ — HCA всегда `false` (`H/loader.rs:27-28`); точный SDK эквивалент не установлен. |
| 85 | ЧАСТИЧНО — `instance_dir`: `V/host/config.rs:92-103`; HCA добавляет `config`, relocation требует проверки. |
| 86 | ЧАСТИЧНО — `instance_dir`, `dist`: `V/host/config.rs:8-10,92-103`; прочие аспекты требуют проверки. |
| 87 | ТРЕБУЕТ ПРОВЕРКИ — enchant/consume effect dispatch. |
| 88 | ТРЕБУЕТ ПРОВЕРКИ — mob effect hooks. |
| 89 | ТРЕБУЕТ ПРОВЕРКИ — brewing. |
| 90 | ТРЕБУЕТ ПРОВЕРКИ — FabricParticleTypes::simple. |
| 91 | ТРЕБУЕТ ПРОВЕРКИ — SoundEvent. |
| 92 | ТРЕБУЕТ ПРОВЕРКИ — item renderer. |
| 93 | ТРЕБУЕТ ПРОВЕРКИ — EntityRenderersEvent::RegisterRenderers. |
| 94 | ТРЕБУЕТ ПРОВЕРКИ — EntityInteractSpecific и AttackEntityCallback. |
| 95 | ТРЕБУЕТ ПРОВЕРКИ — BlockEntity wrapper. |
| 96 | ТРЕБУЕТ ПРОВЕРКИ — NetworkRegistry/SimpleChannel. |
| 97 | ТРЕБУЕТ ПРОВЕРКИ — ItemStackCodecs и COMPOUND_TAG. |
| 98 | ТРЕБУЕТ ПРОВЕРКИ — play networking и PacketDistributor. |
| 99 | ТРЕБУЕТ ПРОВЕРКИ — PayloadTypeRegistry. |
| 100 | ТРЕБУЕТ ПРОВЕРКИ — FriendlyByteBuf/StreamCodec/ByteBufCodecs. |
| 101 | ЧАСТИЧНО — ItemPart use animation/duration: `G/mod_api_generated.rs:13358,13366`; остальные Item/Properties требуют проверки. |
| 102 | ТРЕБУЕТ ПРОВЕРКИ — EntityType builder. |
| 103 | ТРЕБУЕТ ПРОВЕРКИ — spawn placements и biome spawn. |
| 104 | ТРЕБУЕТ ПРОВЕРКИ — рецепты. |
| 105 | ТРЕБУЕТ ПРОВЕРКИ — screen/buttons/edit box. |
| 106 | ТРЕБУЕТ ПРОВЕРКИ — slider. |
| 107 | ТРЕБУЕТ ПРОВЕРКИ — item properties/tint. |
| 108 | ТРЕБУЕТ ПРОВЕРКИ — RenderTooltipEvent. |
| 109 | ТРЕБУЕТ ПРОВЕРКИ — tooltip callbacks/image. |
| 110 | ТРЕБУЕТ ПРОВЕРКИ — HUD callbacks. |
| 111 | ТРЕБУЕТ ПРОВЕРКИ — GuiGraphics. |
| 112 | ТРЕБУЕТ ПРОВЕРКИ — DamageSource. |
| 113 | ТРЕБУЕТ ПРОВЕРКИ — progress criteria. |
| 114 | ТРЕБУЕТ ПРОВЕРКИ — SavedData/PersistentState. |
| 115 | ТРЕБУЕТ ПРОВЕРКИ — FluidInteractionRegistry. |
| 116 | ТРЕБУЕТ ПРОВЕРКИ — fluid types и render handlers. |
| 117 | ТРЕБУЕТ ПРОВЕРКИ — TamableAnimal. |
| 118 | ЧАСТИЧНО — `Navigation::move_to/is_done`: `V/host/mobs.rs:64,328`; остальные control wrappers требуют проверки. |
| 119 | ТРЕБУЕТ ПРОВЕРКИ — goals и registrar. |
| 120 | ТРЕБУЕТ ПРОВЕРКИ — teleport/change_dimension. |
| 121 | ТРЕБУЕТ ПРОВЕРКИ — StructureTemplateManager. |
| 122 | ТРЕБУЕТ ПРОВЕРКИ — add_feature. |
| 123 | ТРЕБУЕТ ПРОВЕРКИ — sign_blocks. |
| 124 | ТРЕБУЕТ ПРОВЕРКИ — wood/block-set/boat types. |
| 125 | ТРЕБУЕТ ПРОВЕРКИ — villager profession и POI. |
| 126 | ТРЕБУЕТ ПРОВЕРКИ — ResourceKey. |
| 127 | ТРЕБУЕТ ПРОВЕРКИ — render buffers и vertices. |
| 128 | ТРЕБУЕТ ПРОВЕРКИ — pose и render dispatchers. |
| 129 | ТРЕБУЕТ ПРОВЕРКИ — client sound/music. |
| 130 | ТРЕБУЕТ ПРОВЕРКИ — client particles. |
| 131 | ТРЕБУЕТ ПРОВЕРКИ — overlay/title/toast. |
| 132 | ТРЕБУЕТ ПРОВЕРКИ — enchantment helpers. |
| 133 | ТРЕБУЕТ ПРОВЕРКИ — item abilities. |
| 134 | ТРЕБУЕТ ПРОВЕРКИ — GrindstoneEvent. |
| 135 | ТРЕБУЕТ ПРОВЕРКИ — ItemSmeltedEvent. |
| 136 | ТРЕБУЕТ ПРОВЕРКИ — остальные методы items::ItemStackExt. |
| 137 | ТРЕБУЕТ ПРОВЕРКИ — GetEnchantmentLevelEvent. |
| 138 | ТРЕБУЕТ ПРОВЕРКИ — ItemFishedEvent. |
| 139 | ТРЕБУЕТ ПРОВЕРКИ — datapack reload/sync events. |
| 140 | ТРЕБУЕТ ПРОВЕРКИ — MinecraftServer task queue. |
| 141 | ТРЕБУЕТ ПРОВЕРКИ — InventoryStorage/Transaction. |
| 142 | ТРЕБУЕТ ПРОВЕРКИ — ServerBossEvent. |
| 143 | ТРЕБУЕТ ПРОВЕРКИ — send_title. |
| 144 | ТРЕБУЕТ ПРОВЕРКИ — scoreboard/team. |
| 145 | ТРЕБУЕТ ПРОВЕРКИ — displays::spawn. |
| 146 | РАСХОЖДЕНИЕ — обе заглушки HCA; `V/hooks/player_destroyed_block.rs:3-15` только кандидат для AFTER, не CANCELED. |
| 147 | ЧАСТИЧНО — pre-break hook `G/mod_api_generated.rs:3594`; охват всех отказов не проверен. |
| 148 | ЧАСТИЧНО — server hook `V/hooks/left_click_block.rs:19`; клиентскую фазу не подтверждает. |
| 149 | РАСХОЖДЕНИЕ — `event.player` отсутствует: `G/mod_api_generated.rs:14813-14821`; обе обёртки см. выше. |
| 150 | ТРЕБУЕТ ПРОВЕРКИ — RenderLivingEvent::Pre. |
| 151 | ТРЕБУЕТ ПРОВЕРКИ — entity template builder/attributes. |
| 152 | ТРЕБУЕТ ПРОВЕРКИ — set_sleeping_visual. |
| 153 | ТРЕБУЕТ ПРОВЕРКИ — start/stop_sleeping. |
| 154 | ЧАСТИЧНО — stack component get/set `V/item/item_stack.rs:495,509,572`; все регистрации и codec не проверены. |
| 155 | ТРЕБУЕТ ПРОВЕРКИ — RegisterEvent. |
| 156 | ТРЕБУЕТ ПРОВЕРКИ — event phases и ordering. |
| 157 | ЧАСТИЧНО — `server_tick`: `G/mod_api_generated.rs:3476`; все фазы не проверены. |
| 158 | ЧАСТИЧНО — `client_tick_pre/post`: `G/mod_api_generated.rs:7492,7497`; поведение title screen не проверено. |
| 159 | ТРЕБУЕТ ПРОВЕРКИ — EventBus cancellation. |
| 160 | ТРЕБУЕТ ПРОВЕРКИ — EventBus register(object). |
| 161 | ЧАСТИЧНО — reload snapshot `H/resources.rs:76-84`, `V/hooks/add_server_reload_listeners.rs:17`; все reload случаи не проверены. |

### Полнота и воспроизведение

Покрытие реестром: **155 из 155 строк**, без пропусков и дубликатов.
Из них **31 частично сопоставлена**, **7 содержат конкретное расхождение**,
**117 требуют проверки**. Эти категории относятся к строкам, а не к отдельным
символам: внутри 31 частичной и семи строк с расхождениями также могут оставаться
непроверенные символы. Полностью проверенных на сборке и runtime строк — **0**.
SHA-256 исходного `docs/api-index.md`:
`9397851964a126c1e18414eb4e7e5ec2508f282e5e4f1fc27aed052b4dbd7a3a`.

Команда для повторной проверки полноты и подсчёта статусов из корня HCA:

```bash
source /root/work/env.sh
python3 - <<'PY'
from collections import Counter
from pathlib import Path
import re

index = Path("docs/api-index.md").read_text().splitlines()
expected = {n for n, line in enumerate(index, 1) if line.startswith("| `")}
doc = Path("docs/official-api-symbols.md").read_text()
table = doc.split("## Реестр всех строк индекса\n", 1)[1].split(
    "\n### Полнота и воспроизведение", 1
)[0]
rows = re.findall(
    r"^\|\s*(\d+)\s*\|\s*(ЧАСТИЧНО|РАСХОЖДЕНИЕ|ТРЕБУЕТ ПРОВЕРКИ)",
    table, re.M,
)
numbers = [int(n) for n, _ in rows]
actual = set(numbers)
counts = Counter(status for _, status in rows)
print("index", len(expected), "rows", len(rows), "status", dict(counts))
print("missing", sorted(expected - actual), "extra", sorted(actual - expected))
print("duplicates", sorted(n for n, count in Counter(numbers).items() if count > 1))
assert len(expected) == 155 and len(rows) == 155
assert actual == expected and len(actual) == len(numbers)
assert counts == {"ЧАСТИЧНО": 31, "РАСХОЖДЕНИЕ": 7, "ТРЕБУЕТ ПРОВЕРКИ": 117}
PY
```

## План проверок и оставшийся объём

* Для строк про level и игрока: `tools/level-reads-test.sh`,
  `tools/level-event-test.sh`, `tools/max-air-test.sh`,
  `tools/spawn-unfinalized-test.sh`, `tools/world-items-test.sh` и
  `tools/drop-stack-test.sh`, с дополнительными случаями из таблицы исключений.
* Attachments: `tools/attach-test.sh` и `tools/component-test.sh`, дополнить
  независимым сохранением и восстановлением владельца и гостя.
* Остальное: `tools/navigation-test.sh`, `food-test.sh`,
  `resource-index-test.sh`, `reload-test.sh`, `transfer-test.sh`,
  `interact-test.sh`, `lifecycle-test.sh`; NBT — отдельный JVM oracle.
* Ни один из этих тестов не запускался. Нужны x86-64 и официальный builder
  без обхода подписи и согласия на native mods. Сборка HCA и примеров всё ещё
  может выявить другие расхождения, включая макросы и зависимости.
* Продолжить построчную проверку оставшихся строк `api-index.md`; в частности
  render, GUI, sound, networking, worldgen и реестры здесь не сертифицированы.
  Не переносить «available» из старого индекса на этот SDK автоматически.
