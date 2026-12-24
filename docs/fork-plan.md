# План хуков форка для Horizon Core API

## Официальный fe2aeab: минимальные запросы upstream

1. Передавать в `EntityInteractEvent` `Option<PlayerRef>` при наличии реального действующего игрока, включая LAN.
2. Добавить `level_event_except` с проверкой игрока до отправки и исключением только его из получателей.
3. Дать мобам индивидуальный максимум воздуха с ограничением текущего значения и чтением/записью `MaxAirSupply`.
4. Добавить `level_spawn_mob_unfinalized` без вызова хука финализации, с обычной транзакцией добавления.

Далее исторический план. См. [аудит](official-compatibility.md).

Источник: `docs/api-gaps.md` всех веток `feature/api-*` (сводка 63 потребностей), частоты из
`docs/api-usage.md` (число файлов на GitHub, приблизительно). Приоритет учитывает частоту, сколько
Java-API разблокирует хук, размер работы и наличие уже начатых веток форка. Размер: S — часы,
M — день-два, L — больше.

## Волна 1: дешёвые и частые (S/M)

| # | Хук / изменение SDK | Разблокирует | Частота | Размер |
|---|---|---|---:|:---:|
| 1 | Список установленных модов, флаг dev-среды, пути экземпляра/конфигов во время регистрации | `FabricLoader.isModLoaded/getConfigDir/isDevelopmentEnvironment`, `ModList`, `FMLPaths` | 44 480 | S–M |
| 2 | `ItemStack.has/get` с учётом defaults прототипа, не только patch | `DataComponentType`, `ItemStack.has` | 42 048 | M |
| 3 | Синхронизируемая регистрация `SoundEvent` и простых типов частиц | звуки и частицы модов | высокая | M |
| 4 | `level_play_sound` с исключаемым игроком; `send_particles` возвращает число получателей | `Level.playSound(except)`, `sendParticles` | — | S |
| 5 | Успешный вход в сон после `LivingEntity.startSleeping`: `player_bed_enter` отменяем, `can_continue_sleeping` уже подключён для последующих проверок; смерть дракона в `living_death[_post]` | `START_SLEEPING`, `LivingDeathEvent` | 14 000 | M |
| 6 | Знаковый XP, износ detached-стека, полные флаги `set_block`, живая вставка в инвентарь с остатком | фасад `Player`/`ItemStack`/`Level` | — | M |

## Волна 2: рендер (ветки форка уже начаты)

| # | Хук / изменение SDK | Разблокирует | Частота | Размер |
|---|---|---|---:|:---:|
| 7 | Довести и влить `feature/native-entity-render` (общие сущности, LAN) | `EntityRendererRegistry`, `GeoEntityRenderer` для своих типов | 14 944 | L (WIP на ПК) |
| 8 | Влить `feature/render-state-data` | `RegisterRenderStateModifiersEvent` | 371 | готово, проверить |
| 9 | Хук отрисовки надетой брони со стеком, слотом, моделью, текстурой и draw-контекстом, с подавлением ванили | `ArmorRenderer`, `IClientItemExtensions`, `GeoArmorRenderer` | 6 464 | L |
| 10 | Регистрация рендерера блок-сущностей модов и подача модели предмета со стеком и display-контекстом | `BlockEntityRenderers`, `BuiltinItemRendererRegistry`, `GeoItem`, `GeoBlockRenderer` | 10 384+ | L |
| 11 | Клиентские уведомления об удалении сущности и смене мира | очистка кэша GeckoLib | 28 512 (неоднозн.) | M |

## Волна 3: клиентские фазы (M)

`ScreenEvent.Init.Pre`, владение заменяющим экраном в `ScreenEvent.Opening`, доступ к виджетам экрана,
стадия `AFTER_ENTITIES`, фаза HUD до экрана (`HudRenderCallback`), `CLIENT_STOPPING` до остановки
встроенного сервера, единое событие углов камеры, `BlockRenderLayerMap`, оттенки предметов от имени
владельца, клиентский play `INIT`, post-хуки клавиатуры экрана.

## Волна 4: контент и механики

| # | Хук | Разблокирует | Размер |
|---|---|---|:---:|
| 12 | `declare_mob_type(id, category, factory, attributes, save_policy)`, natural spawning, `add_fresh_entity` | мобы модов, яйца призыва, `addFreshEntity` | L |
| 13 | Регистрация и поиск провайдеров capabilities (item/fluid/energy для BE/entity/item) | `RegisterCapabilitiesEvent`, `ItemStorage` | L |
| 14 | Влить `feature/mod-inventory-slots` (доделать death-тест на ПК) | Curios/Trinkets | L (WIP на ПК) |
| 15 | `command/types.rs::Command`: литералы после аргументов, границы парсера, предикаты и подсказки на встроенных узлах. Селекторы и подсказки собственных типов уже доступны через `CommandArgumentValue` и `CommandArgumentType::suggest` | `RegisterCommandsEvent` целиком | L |
| 16 | Реестр зелий и мгновенные эффекты; фиксированные рецепты варки и модификаторы эффектов поддерживаются библиотекой | `Potion`, мгновенные эффекты | M |
| 17 | Полный изменяемый список вкладки творческого режима; конструирование торговых предложений; runtime loot modifier; клиентская синхронизация data maps | `BuildCreativeModeTabContentsEvent`, `VillagerTradesEvent`, `IGlobalLootModifier`, `DataMapType` | M |
| 18 | Меню: отменяемый клик до перемещения в любом окне, синхронизируемые int для standalone-меню | `AbstractContainerMenu.clicked/addDataSlot` | M |
| 19 | Блок-сущности: раздельные load/save с диска, свой update-пакет | `loadAdditional/saveAdditional`, `getUpdatePacket` | M |
| 20 | Предметы: scoped `finishUsingItem`, `isFoil`, `mineBlock`; отбор machine-рецептов | `Item`, `RecipeManager.getRecipeFor` | M–L |
| 21 | Конфиги: STARTUP до регистрации, world SERVER config до старта сервера, экран настроек из списка модов | `ModConfigSpec`, `IConfigScreenFactory`, Mod Menu | L |
| 22 | `living_equipment_change` уже подключён; добавить хоста встроенного сервера и применимые body/saddle игроков со старым и новым стеком. Остальное: пост-фаза ломания блока, решение о сохранении инвентаря в clone, фазы чата и команд, custom enchantment effects | см. `docs/api-gaps.md` | M–L |

### Взаимодействие с сущностями: границы SDK 83fb8bb

- Выполнено в `1a20499`: `EntityInteractEvent` передаёт доступный `PlayerRef` инициатора на обеих сторонах; `EntityInteractSpecific` также получает игрока.
- Выполнено в `1a20499`: `InteractionResult::Fail` отменяет клик и дальнейший цикл рук без swing.

### Рендер отдельного экземпляра

- Добавить `submit_vanilla_entity(state: &MobRender, draw: &mut dyn BlockEntityDrawContext)` или renderer с выбором `Pass/Replace` для отдельного экземпляра. Отмена `render_living_pre` удаляет также имя, тень, поводок и outline. `draw_entity_name` рисует текст в текущей системе координат и не заменяет camera-facing vanilla name tag.
- На 83fb8bb `MobRender.custom_name` — клиентская строка имени, если она уже пришла; attachment в структуре render state нет. `Audience::TrackingClients` отправляет снимок отслеживающим, получатель сохраняет его в клиентском attachment map после доставки, но синхронную доступность на первом кадре хук не обещает. Не использовать отсутствие данных как подтверждение отсутствия серверной метки.

### Настоящий сон моба

- Выполнено в `1a20499`: `living_start_sleeping` / `living_stop_sleeping` доступны мобам, обеспечивая серверное состояние, позу, синхронизацию и сохранение; ограничения специальных сущностей остаются в контракте SDK. `set_sleeping_visual` сохранён как отдельный визуальный override.

### Хост-API форка `dc1086d7`

- `level_level_event_except(level, except, …)`: level event с исключением игрока (аддитивно, старая сигнатура не менялась).
- `LevelHost`: `biome_at`, `is_raining`, `can_see_sky`, `has_water_ticket` — чтения через tick-host; значения прокидываются из игрового мира.
- `level_spawn_mob_unfinalized(level, kind, pos)`: создание моба без `finalize_spawn`.
- `entity_set_max_air_supply(entity, max)`: переопределение максимума воздуха поверх вида существа, хранится в `Extra.max_air_supply` и в NBT-ключе `MaxAirSupply` (ключ не ванильный); игрокам и гостям возвращает `false`, клиентская полоска пузырей считает максимум по виду, как в Java.
- Оборачивает эти операции библиотека (пункт «Не форк: работа библиотеки»): чтения уровня, level event с исключением, спавн без финализации, сеттер максимума воздуха.

### ИИ животных: границы SDK 83fb8bb

- Владельца и приказ сидеть библиотека хранит в persistent attachment. `crates/horizon-mod-vocab/src/host/living.rs`, `LivingBackendMut::living_set_tamed` меняет только флаг и не назначает владельца: для интеграции с ванильными целями, синхронизации состояния/рендера и побочных эффектов приручения нужна операция движка, применяющая настоящий owner/tame/sit.
- `crates/horizon-mod-vocab/src/hooks/baby_entity_spawn.rs`, `Hooks::baby_entity_spawn` позволяет отмену, но не предоставляет ещё не добавленного в мир детёныша. Для `Animal.getBreedOffspring` / `spawnChildFromBreeding` расширить границу фабрикой или изменяемым handle детёныша до добавления, сохранив семантику родителей и отмены; отдельно учесть пути откладывания яиц. `hooks/entity_breed.rs` — только уведомление, не фабрика.
- `crates/horizon-mod-vocab/src/host/mobs.rs`, `MobsBackendMut::mob_add_goal` уже принимает `GoalSpec::Breed` и `GoalSpec::Tempt`; это не пробел SDK. Для переопределения `Animal.isFood` добавить отдельный хук в `crates/horizon-mod-vocab/src/hooks/` и вызвать его до `m.kind.food.contains(&item)` в `crates/horizon-client/src/game/mobs/creatures/mod.rs::interact_mob`, а также в других видовых и goal-путях; `hooks/entity_enter_love_mode_pre.rs::Hooks::entity_enter_love_mode_pre` срабатывает лишь после принятия пищи и не заменяет проверку.

### Эффекты и зелья: границы SDK 83fb8bb

- Библиотека сопоставляет эффекту модификаторы через `MobEffect::register`, после событий сверяет действующий список эффектов и восстанавливает transient-модификаторы при загрузке сущности. `crates/horizon-mod-vocab/src/host/living.rs::living_replace_attribute_modifier` и `living_remove_attribute_modifier` предоставляют необходимые операции.
- Для мгновенных эффектов расширить `crates/horizon-mod-package/src/content.rs::MobEffect` признаком и добавить dispatch на путях потребления/броска в `crates/horizon-client/src/game/items/potions.rs`; текущие `hooks/should_apply_effect_tick_this_tick.rs` и `hooks/on_effect_added.rs::apply_effect_tick` работают с тикающими content-эффектами, а не с интенсивностью мгновенного воздействия.
- Для регистрации `Potion` расширить таблицу `crates/horizon-client-core/src/potions.rs::PotionDef` и добавить синхронизируемый registry boundary в `crates/horizon-mod-vocab/src/parts/`; `minecraft:potion_contents` с custom effects не является регистрацией potion ID.
- `crates/horizon-mod-vocab/src/hooks/mob_effect_added_detail.rs::Hooks::mob_effect_added_detail` уже сообщает о ванильных и content-эффектах; для полного `MobEffectEvent.Added` предоставить `LivingRef` и старый экземпляр. В `hooks/mob_effect_events.rs::mob_effect_expired` нужен безопасный изменяемый контекст, если обработчику требуется запись.
- Фиксированные potion mixes библиотека добавляет через `hooks/data_pack_files.rs`; `crates/horizon-client-render/src/brewing.rs::BrewingStand::brewable` вызывает `Brewing::find` до запуска таймера и `hooks/potion_brew_pre.rs` вызывается только после этого. Поэтому `potion_brew_pre` позволяет заменить результат уже известной варки, но не запускает неизвестный рецепт. Для общих Java-предикатов/динамического результата нужны расширения `Brewing::find`, `BrewingStand::brewable` и `BrewingStand::brew`.

## Не форк: работа библиотеки

`DeferredRegister`/`RegistryObject`/`DeferredHolder` для поддержанных реестров, координатор регистрации
сетевых типов и кодеков (идёт в `feature/api-network-java`), `FoodProperties.Builder`, Java-builders
вкладок/топлива/компоста, фазы `@SubscribeEvent`. Проверить без форка: `ALL_LOADED` лут-таблиц, фазы
`EntityJoinLevelEvent`, `PlayerTickEvent`/`LevelTickEvent`.
