# План оставшегося порта MineColonies

## Границы и исходное состояние

База инвентаризации — `docs/port-trial-minecolonies.md`: 2633 класса и 437
пакетов **вместе** в MineColonies (2100), Structurize (223), BlockUI (84)
и Domum Ornamentum (226), Java Forge 1.20.1 → Horizon/Minecraft 26.3.
Число классов не равно числу независимых задач. Таблица групп MC1–MC35,
ST1–ST10, BUI1–BUI3 и DO1–DO9 и приложение с пакетами остаются указателем
на полный инвентарь; приведённые ниже классы — точки входа, не исчерпывающий
список. Datagen и сторонние интеграции явно учтены в группе 9.

В `examples/ports/minecolonies/src/` есть объявления 86 блоков, 85 block item,
145 предметов (`registry.rs`) и 14 типов BlockEntity (`block_entities.rs`).
Это **не** игровая реализация: свойства/шаблоны частичны, новые BE имеют
пустые NBT, колония и тики не подключены. Текущее состояние и точные ограничения
смотри в `docs/registry-audit-minecolonies.md`. Нельзя считать CI-сборку
доказательством совместимости сохранений или работоспособности на клиенте.

Вендорные крейты — чистая логика, не готовые игровые интеграции:
`minecolonies-colony` (colony, buildings, population, citizen, jobs, requests,
workorders, storage, raids и др.), `minecolonies-data` (имена, рецепты, теги и
данные), `minecolonies-quests`, `minecolonies-research`. Для каждого адаптера
проверять конкретный метод/схему: соответствие Java и текущей версии данных не
гарантируется самим наличием модуля. API ниже проверены в локальном исходнике
`/tmp/hsrc/horizon-83fb8bb`; пути `crates/...` относятся к нему.
`TODO(Library)` — работа в портируемом коде/адаптере; `TODO(Fork)` — требуемое
изменение движка, только если установленного API недостаточно. Старая оценка
пробелов в trial — гипотеза: SDK развился, повторно проверять перед fork.

Оценки — очень приблизительные **человеко-дни реализации + проверки** одного
опытного разработчика, без календарных обещаний; высокая неопределённость,
не включают ожидание ревью и возможные переделки fork. Группы крупные: разбивать
их на проверяемые изменения по 1–3 дня. Порядок задаёт зависимости, а не запрет
параллельной подготовки ресурсов; координировать зависимости с авторами других
трёх портов. Нет необходимости ждать завершения всех Structurize/BlockUI/DO
для первой вертикали.

## 1. Минимальная колония: ратуша → житель

**Зависимости:** текущая регистрация и BE; рабочий пакет мода и минимальные
текстуры. Это первая вертикаль, включая сохранение, а не отдельные заготовки.

**Java / учёт:** MC1–MC3, MC6, MC16 и необходимая часть MC27/MC35:
`core.blocks.huts.BlockHutTownHall`, `api.blocks.AbstractColonyBlock`,
`core.tileentities.TileEntityColonyBuilding`, `core.colony.ColonyManager`,
`core.colony.Colony`, `core.colony.managers.CitizenManager`,
`core.entity.citizen.EntityCitizen`, `api.colony.*`,
`apiimp.initializer.TileEntityInitializer`. Сверить фактический Java-путь
создания колонии при постановке/активации ратуши, проверки владельца и условия
начального жителя; не выдавать упрощённое поведение за полную эквивалентность.

**API:** `crates/horizon-mod-vocab/src/hooks/entity_place.rs::block_place`,
`hooks/server_tick.rs`, `parts/block_entities.rs::block_entity_type`,
`host/block_entities.rs::{block_entity_data,block_entity_merge_data}`,
`host/mod_state.rs::attachments`, `host/levels.rs::level_spawn_mob`,
`host/entities.rs::summon`; `crates/horizon-mod-package/src/content.rs::LIVING_TEMPLATES`
и `docs/modding/src/concepts/attachments.md` (holder `Level`, codec, сохранение
на измерение). `hooks/register_entity_renderers.rs` — путь рендера template-мобов.
Наличие сигнатуры не доказывает корректность этой комбинации в игре.

**Уже есть:** `minecolonies-colony::{colony,population,citizen,buildings,permissions}`
и `minecolonies-data::names`; 14 BE дают типы/сырые compound, не ticking и не
Java-миграцию. `Population` имеет начальное население и модель гражданина; выбрать
конкретный минимальный путь, не обещая точные Java-тайминги без сверки.

**План:** (1) зарегистрировать template-жителя и проверить спавн/рендер на
ноуте; (2) сделать серверный сервис с идентичностью мира/измерения, владельцем,
ID и границами; связать `block_place`/BE с единственным созданием колонии;
(3) прикрепить версионированное сохраняемое состояние к `Holder::Level`,
добавить транзакционное восстановление/ошибки и привязку BE; (4) подключить
тик населения и спавн одного гражданина с устойчивым ID; повторное открытие
чанка/спавна не должно создавать дубликаты; (5) проверить клиентский ввод и
видимость. Нужны тесты round-trip и перезапуска процесса, два мира/измерения,
дублирующее событие, повреждённые данные, выход/вход чанка.

**TODO(Library):** адаптер модели, codec, версионирование, ID↔UUID, очистка
при разрушении, загрузка ресурсов и Java NBT; не молча выдавать чистый JSON
за совместимый формат Java. **TODO(Fork), только если template не проходит
вертикаль:** произвольная фабрика/категория моба
`crates/horizon-mod-vocab/src/parts/entity_types.rs::declare_general_entity`,
`crates/horizon-client/src/game/mobs/creatures/mod.rs::create_mob_reason`.
Риски: атомарность связи BE/level/entity и восстановление без дублирования;
подробности выбрать после теста — не утверждать, что общий атомарный коммит
между сохранениями уже существует.

**Объём:** XL, 15–30 чел.-дн. **Готово на ноуте:** в новом мире поставить
ратушу, получить одну связанную колонию и видимого жителя; сохранить, полностью
выйти из игры, открыть тот же мир и уйти/вернуться в чанк: владелец, координаты,
ID и житель те же, дублей нет. Разрушение/повторная установка проверяются отдельно
и не оставляют бесхозных жителей или привязок.

## 2. Связь, права и первый интерфейс

**Зависимости:** 1. **Java / учёт:** MC5–MC7, MC11, MC21, MC24, MC27–MC28;
`core.network.*`, `core.client.gui.*`, `core.colony.permissions.*`,
`core.event.*`, `api.colony.permissions.*`; BlockUI BUI1–BUI3 и ST7 как зависимости.

**API:** `crates/horizon-mod-vocab/src/host/players.rs::player_open_mod_menu`,
`parts/menus.rs`, `hooks/{menu_clicked,menu_button,entity_interact}.rs`,
`host/payloads.rs::{send_payload_to_players,send_payload_to_server}`.
**Вендор:** `minecolonies-colony::{permissions,colony}`, `minecolonies-quests::manager`;
BlockUI layout/parser — только геометрия/XML, не готовые окна игры.

**TODO(Library):** server-authoritative команды, проверка дистанции/владельца
на сервере, версионированные ограниченные сообщения, начальный экран ратуши,
кнопки прав и уведомления; протестировать LAN и повторы/устаревшие сообщения.
**TODO(Fork), условно:** только если конкретный `menu_clicked`/экран не
позволяет необходимую маршрутизацию: `hooks/menu_clicked.rs`, `parts/menus.rs`;
не повторять старое утверждение trial об отсутствии всех кликов.
**Объём:** L–XL, 10–20 чел.-дн. **Ноут:** открыть ратушу, увидеть своего
жителя и владельца; изменение права сохраняется после перезапуска, второй игрок
без права не может выполнить запрещённое действие.

## 3. Ресурсы, склады и BlockEntity

**Зависимости:** 1, для меню — 2. **Java / учёт:** MC3–MC5, части MC7/MC13:
`core.tileentities.TileEntityRack`, `TileEntityWareHouse`, `TileEntityStash`,
`TileEntityBarrel`, `api.tileentities.*`, `core.inventory.*`.

**API:** `crates/horizon-mod-vocab/src/host/block_entities.rs` (data,
replace/merge, slots), `parts/block_entities.rs::block_entity_capability`,
`hooks/{block_entity_tick,block_entity_update_tag,menu_quick_move}.rs`,
`block/part_state.rs::BlockEntityPartState`.
**Вендор:** `minecolonies-colony::{storage,resources}` — модель и операции,
не Forge inventory capability/меню.

**TODO(Library):** NBT round-trip 14 типов с точными Java ключами и наследованием,
дефолты, управление слотами, серверный тик, синхронизация и меню; загрузить
реальные Java-фрагменты и доказать отсутствие потери незнакомых тегов.
**TODO(Fork), условно:** сначала проверить provider и native slot API выше;
если требуемая семантика Java capability недоступна, локализовать недостающий
контракт в `parts/block_entities.rs::block_entity_capability` и реализации
хоста, не объявляя существующие providers отсутствующими.

**Начато:** новый `barrel` создаётся с Java NBT `items: int`, `timer: int`,
`done: byte` (все нули). Java `TileEntityBarrel` — компостер, не контейнер:
его рецепты, изменение состояния и тик ещё не перенесены. Это не означает
готовности 14 типов или проверки round-trip. SDK поддерживает меню и слоты,
но для стойки нужна совместимость с Java `inventory` (27 отдельных compound,
включая пустые), а не молчаливая подмена форматом внутреннего контейнера SDK.
Новый `rack` инициализируется 27 пустыми слотами и остальными значениями
`TileEntityRack.saveAdditional`; обработка непустых слотов и меню пока отсутствует.
**Объём:** L–XL, 12–25 чел.-дн. **Ноут:** положить стаки в стойку и склад,
закрыть/открыть, выгрузить чанк и перезапустить мир: типы и количества не
меняются; блоки разных BE не подменяют данные друг друга.

## 4. Чертежи, постройка и рабочие заказы

**Зависимости:** 1 и 3; UI из 2; Structurize ST1–ST7, ST10, DO1–DO6 как
внешние предпосылки. **Java / учёт:** MC7, MC10, MC31,
`core.colony.workorders.WorkManager`, `core.colony.buildings.workerbuildings.BuildingBuilder`,
`core.blocks.huts.*`; Structurize blueprint, placement и substitution.

**API:** `crates/horizon-mod-vocab/src/host/levels.rs::{level_block_state,level_set_block}`,
`host/block_entities.rs::{block_entity_data,block_entity_replace_data}`;
`crates/horizon-mod-vocab/src/block/block_entity_type.rs` (transform NBT).
**Вендор:** `minecolonies-colony::{buildings,workorders,resources}`,
`minecolonies-data::blueprint_paths`, порты `structurize-blueprint`,
`structurize-placement`, `structurize-packs`: чтение/модель, а не доказательство
корректной постановки в мире.

**TODO(Library):** загрузка и версия blueprint, выбор стиля/поворота, трансформация
состояний и NBT, лимитированные партии блоков, проверки защиты и расхода,
возобновление задания после перезагрузки; зависимость от DO материалов явно
проверить с другим портом. **TODO(Fork), условно:** обработчики/обновления мира,
которые не выразить `level_set_block`; конкретный отсутствующий флаг сначала
выявить тестом, ссылка `host/levels.rs::level_set_block`.
**Объём:** XL, 20–40 чел.-дн. **Ноут:** выбрать маленький blueprint, развернуть
и построить его строителем по заказу; после рестарта незавершённый заказ
продолжается без дублирования или утраты материалов.

## 5. Жители, путь, профессии и запросы

**Зависимости:** 1, 3, 4; 2 для управления. **Java / учёт:** MC8–MC9, MC16–MC18,
MC35: `core.entity.citizen.*`, `core.entity.ai.*`, `core.entity.pathfinding.*`,
`core.colony.jobs.*`, `core.colony.requestsystem.*`.

**API:** `crates/horizon-mod-vocab/src/entity/goals.rs::GoalContext::move_to_path`,
`parts/entities.rs`, `host/levels.rs`, `hooks/entity_interact.rs`,
`host/mod_state.rs`. **Вендор:** `minecolonies-colony::{citizen,jobs,population,requests}`
— данные и модели, не world callbacks, инвентарь сущности или Java AI.

**TODO(Library):** привязка UUID и персистентных навыков/потребностей, найм,
адаптер request/resolver с ограничениями очередей и сохранением, scheduler и
path jobs, замена состояния при выгрузке; подтвердить, что выбранный template
не перезаписывает команды движения. **TODO(Fork), по результату проверки:**
управление brain/navigation template-моба в
`crates/horizon-client/src/game/mobs/creatures/mod.rs`, инвентарь моба в
`crates/horizon-mod-vocab/src/entity/entity_capability.rs` — только если
адаптер с attachments и имеющимися goals не обеспечивает нужную семантику.
**Объём:** XL, 25–50 чел.-дн. **Ноут:** нанять строителя, выдать запрос,
увидеть путь к складу и доставку; после выхода/загрузки пути и предметы не
дублируются, зависший житель может восстановиться.

## 6. Экономика, рецепты, исследования и квесты

**Зависимости:** 2, 3, 5. **Java / учёт:** MC9, MC13–MC15, MC30,
`core.colony.requestsystem.*`, `core.crafting.*`, `core.research.*`,
`core.quests.*`, загрузчики данных и `apiimp.initializer.*`.

**API:** `crates/horizon-mod-vocab/src/hooks/add_server_reload_listeners.rs`,
`host/resources.rs::resource`, `host/players.rs::{player_inventory,player_open_mod_menu}`,
`host/payloads.rs`. **Вендор:** `minecolonies-data::{recipes,datapack}`,
`minecolonies-colony::requests`, `minecolonies-research::{global,local}`,
`minecolonies-quests::{template,manager,expr}`.

**TODO(Library):** перечитать все данные под 26.3, регистры и reload с атомарной
заменой, инвентарь/стоимость, события прогресса, разрешения, детерминированные
награды, версионирование и миграция; сообщения больших деревьев разбивать и
проверять. **TODO(Fork), условно:** недостающий тип рецепта или событие только
после проверки `hooks/add_server_reload_listeners.rs` и
`crates/horizon-mod-vocab/src/hooks/` для конкретного случая.
**Объём:** XL, 20–35 чел.-дн. **Ноут:** рабочий выполняет рецепт, списывая
материалы один раз; завершить исследование и квест, перезагрузить мир и данные,
убедиться в сохранении и отсутствии повторной награды.

## 7. Рейды, бой и остальные сущности

**Зависимости:** 1, 5, частично 4 (лагеря). **Java / учёт:** MC12, MC19–MC20,
`core.colony.raid.*`, `core.entity.raiders.*`, projectile/cavalry classes,
`api.entity.*`. **API:** `host/levels.rs::level_spawn_mob`,
`host/entities.rs::{summon,entity_start_riding}`, `entity/goals.rs`,
`hooks/{living_damage_pre,living_death}.rs`.
**Вендор:** `minecolonies-colony::raids` и части `citizen`, не фабрики врагов,
урон и физика снарядов.

**TODO(Library):** планировщик волн, роли/цели, лагерь, снаряды, награды,
защита от повторного спавна и сохранение рейда. **TODO(Fork), по проверке
template:** произвольные living factory/category и полная замена brain в
`crates/horizon-mod-vocab/src/parts/entity_types.rs::declare_general_entity` и
`crates/horizon-client/src/game/mobs/creatures/mod.rs`.
**Объём:** XL, 18–35 чел.-дн. **Ноут:** управляемо запустить малый рейд,
увидеть врагов и бой, сохранить в середине и продолжить без второй волны-клона.

## 8. Модели, эффекты, здания и поведение контента

**Зависимости:** 1 и соответствующие части 2–7. **Java / учёт:** MC2–MC4,
MC20, MC22–MC23, DO1–DO6, ST3–ST6: `core.client.model.*`,
`core.client.render.*`, `core.blocks.*`, `core.items.*`.

**API:** `crates/horizon-mod-vocab/src/hooks/register_entity_renderers.rs`,
`hooks/block_entity_submit.rs`, `content/content_declarations.rs::BlockProperties`,
`hooks/living_entity_use_item_finish.rs`. **Вендор:** модели данных зданий и
предметов в `minecolonies-colony`, пути blueprint в `minecolonies-data`; сами
геометрия, текстуры и игровые обработчики не портированы.

**TODO(Library):** по журналу реестра закрывать свойства, состояния, формы,
дропы, эффекты предметов и корректные default states; по одной семье моделей
добавить рендер жителя, профессий, рейдеров и BE. Не утверждать, что
зарегистрированные BE уже открывают меню или тикают.
**TODO(Fork), если code renderer недостаточен:** проверить
`crates/horizon-client/src/game/modding/native_entity_renderers.rs::EntityRendererTable::resolve`
и необходимые render passes; ограничения декларативных материалов/моделей
проверить в `crates/horizon-mod-package/src/content/entity_type.rs`.
**Объём:** XL, 20–40 чел.-дн. **Ноут:** увидеть правильные модели и состояния,
повернуть постройку, проверить hitbox, свет, дропы и экипировку; сравнить с Java.

## 9. Полнота контента, миграция и выпуск

**Зависимости:** 1–8. **Java / учёт:** MC1, MC25–MC35; ST8–ST10, DO7–DO9,
BUI1–BUI3. `core.commands.*`, `core.generation.*`, `core.event.*`,
`core.util.*`, Forge config/advancements; Java datagen и JEI/JourneyMap
рассматривать отдельно: генерируемые результаты необходимы, сами Java-генераторы
и сторонние интеграции не обязательны для первого релиза.

**API:** `crates/horizon-mod-vocab/src/hooks/add_server_reload_listeners.rs`,
`host/resources.rs::resource`, `host/payloads.rs`,
`crates/horizon-mod-package/src/content.rs::check_block`;
ограничения пакета и конвертации 26.1→26.3 — раздел Resources в trial.
**Вендор:** четыре локальных крейта и их тесты; они не покрывают cross-mod
активы, лицензионные условия и импорт Java миров.

**TODO(Library):** инвентаризировать все пакеты таблицы trial и определить
статус каждого класса/ресурса, команды, конфиг, лут, рецепты, локализации,
миграцию данных и диагностику; отдельные фикстуры старых NBT/blueprint,
регрессии single-player/LAN и производительность на ноуте.
**TODO(Fork):** только доказанные остаточные ограничения, например бесконечная
resistance в `crates/horizon-mod-package/src/content.rs::check_block`; временный
конечный аналог не считать идентичным Java. Для каждого — минимальная
репродукция, владелец и тест до изменения fork.
**Объём:** XL, 15–35 чел.-дн. **Ноут:** установить комплект из четырёх модов,
загрузить тестовый мир, проверить создание/постройку/работу/перезапуск и LAN,
повторить с подготовленной копией Java мира; отсутствие ошибок в логе и
совпадение данных фиксировать отдельно от визуальных проверок.

## Контроль охвата и решения перед реализацией

- Сопоставление: 1–9 покрывают MC1–MC35, а также зависимые группы ST/BUI/DO;
  единственный авторитетный поклассовый список — приложение trial. В каждой
  группе вести отдельный счётчик проверенных классов и не объявлять 2633/2633
  по наличию таблицы. MC32/DO7 — данные вместо Java datagen, MC33/DO8 — явный
  opt-in для интеграций; не вычёркивать их без решения о релизе.
- Вопросы до вертикали 1: нужна ли **полная** загрузка Java 1.20.1 мира или
  только новый мир 26.3; какой минимальный внешний вид жителя приемлем; как
  разрешить регистрацию двух ратуш рядом и права владельцев. До решения
  сохранять исходные NBT и не перезаписывать непонятные поля.
- Перед каждым checkpoint: unit/fixture тесты чистой логики и NBT, сборка и CI,
  затем отдельная запись ручного прогона на ноуте: версия движка/мира, действия,
  результат и логи. Зелёная сборка не заменяет игровой проверки.
