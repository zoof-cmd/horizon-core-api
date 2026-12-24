# Отдельные символы HCA на официальном SDK `fe2aeab`

Сверка HCA `86fa19451ae9124356b90685eaae18276ca37c5f` с
`horizon-rust/horizon@fe2aeab55844548807f4d4569ef6d4eae54906b1`.
Это приложение, не замена основной матрицы. Индекс строк — `docs/api-index.md`
в указанном срезе HCA. Индекс содержит **155 строк**; ниже выборочно проверены
конкретные символы из строк 7–10, 17, 21, 25, 35, 38, 44–50, 82–86, 94,
101, 118, 146–149, 154, 157–158 и 161. Остальные строки и не названные здесь
символы даже в перечисленных строках **не проверены**.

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
