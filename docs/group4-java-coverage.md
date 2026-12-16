# Группа 4: соответствие Java

«TODO(Port) группа 4» означает наличие только названного среза,
не эквивалентность Java и не проверку в игре. Источник: локальные Java-деревья
MineColonies и Structurize 1.20.1; границы группы — `port-plan-minecolonies.md`,
§4 и запрос на Complete, work orders, хуки хижин и окно постройки.
Автоматический список объявленных методов и неподтверждённые совпадения имён:
[`group4-java-methods.md`](group4-java-methods.md).

| Java-класс | Статус и порт |
|---|---|
| `structurize.items.ItemBuildTool` | TODO(Port) группа 4: `structurize/src/build_tool_client.rs`, нужен игровой тест. |
| `structurize.client.gui.WindowExtendedBuildTool` | TODO(Port) группа 4: каталог BlockUI и контур габаритов; модели не рендерятся. |
| `structurize.network.messages.BuildToolPlacementMessage` | TODO(Port) группа 4: поля и байты проверены; обработчики не полны. |
| `minecolonies.core.placementhandlers.main.SurvivalHandler` | TODO(Port) группа 4: `build_tool_placement.rs`, только воздух и overworld; есть отличия проверок. |
| `minecolonies.api.util.CreativeBuildingStructureHandler` | TODO(Port) группа 4: `build_tool_creative.rs` регистрирует распознанные хижины; нет полного `triggerSuccess`, регистрации всех блоков, completion-хуков и игрового теста. |
| `minecolonies.api.blocks.AbstractBlockHut` | TODO(Port) группа 4: при разрушении игроком очищаются записи, известные назначения жителей и лента по сохранённым углам; нет полной очистки запросов, claims и обработки неигровых разрушений. |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | TODO(Port) группа 4: запись здания в attachment; нет полного `addNewBuilding`, уведомлений и completion-хуков. |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | TODO(Port) группа 4: начальные поля BE; schematic data и жизненный цикл не полны. |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | TODO(Port) группа 4: чистая модель buildings; синхронизация уровней и данных неполная. |
| `minecolonies.core.colony.buildings.AbstractBuilding` | TODO(Port) группа 4: чистая модель `minecolonies-colony/src/buildings.rs`; серверный жизненный цикл не полон. |
| `minecolonies.core.colony.workorders.WorkManager` | TODO(Port) группа 4: чистая модель `workorders.rs` и добавление заказа; интеграция менеджера не полна. |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | TODO(Port) группа 4: известные NBT проверены round-trip; неизвестные теги сохраняются только при явном объединении, серверные переходы не полны. |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | TODO(Port) группа 4: есть обработчик запросов, но проверки и жизненный цикл неполные. |
| `minecolonies.core.colony.workorders.WorkOrderDecoration` | TODO(Port) группа 4: чистая модель; игровая интеграция отсутствует. |
| `minecolonies.core.colony.workorders.WorkOrderPlantationField` | TODO(Port) группа 4: чистая модель; игровая интеграция отсутствует. |
| `minecolonies.core.colony.workorders.WorkOrderMiner` | TODO(Port) группа 5: чистая модель; игровая интеграция отсутствует. |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | TODO(Port) группа 5: данные и логика вендора; работа строителя не подключена. |
| `minecolonies.core.client.gui.WindowBuildBuilding` | частично: XML и выбор назначенного строителя; нет выбора стиля, списка ресурсов, периодического обновления и проверки в игре. |
| `minecolonies.core.network.messages.server.colony.building.BuildRequestMessage` | TODO(Port) группа 4: проверки частичны; незанятый ожидающий заказ отменяется, занятый и legacy-заказ отклоняются. Для улучшения проверяются research effect и уровень родителя; каскадное удаление детей и прочие проверки ещё не подключены. Сервер принимает указанного строителя с достаточным уровнем. |
| `minecolonies.core.network.messages.server.colony.building.BuildPickUpMessage` | TODO(Port) группа 4: обработчик отсутствует. |
| `minecolonies.core.network.messages.server.colony.building.BuildingSetStyleMessage` | TODO(Port) группа 4: обработчик отсутствует. |
| `minecolonies.core.network.messages.server.colony.WorkOrderChangeMessage` | TODO(Port) группа 4: смена приоритета и удаление незанятого заказа; отмена строителя и удаление ленты не подключены. |

Для ресурсов сущностей `structurize-placement/src/entity_requirements.rs`
учитывает Java-поведение ванильных рамок, стоек и вагонеток-контейнеров с
сохранением NBT предметов. Неизвестный тип останавливает расчёт, а не
подменяется догадкой; остальные типы и полный набор placement handlers
ещё требуют переноса и сверки.
`structurize-placement/src/block_item.rs` переносит ветвление
`BlockUtils.getItemStackFromBlockState` при явно переданных классе и реестровых
данных; адаптер этих данных из Horizon и подключение к окну пока отсутствуют.
`structurize/src/block_item_registry.rs::crop_item` содержит таблицу ванильных
семян и использует block-item для известных культур MineColonies. Для чужих
модовых культур применяется block-item с однократным предупреждением:
TODO(Library) `structurize/src/block_item_registry.rs::crop_item` — Horizon
пока не предоставляет вызов clone-item для произвольного состояния. Адаптер
ещё не подключён к расчёту ресурсов.
Для содержимого контейнеров модель также сохраняет `count` и `components`
после datafix; передача этих компонентов игровому строителю ещё не подключена.

`core.blocks.huts.*` — семейство конкретных хижин; общая регистрация блоков
не равна переносу специфичных Java-условий и хуков каждого класса. Полный
поклассовый аудит этого семейства остаётся открытым.

`TODO(Library) build_tool_creative::place`: уведомление других модов об
`EntityPlaceEvent` при вставке; собственная регистрация выполняется напрямую.

### Сверенные публичные методы и отличия

Здесь перечислены методы, объявленные непосредственно в Java-классе; конструкторы
и унаследованные методы не включены. Остальные классы таблицы ещё не
проинвентаризированы на уровне методов.

| Срез | Статус |
|---|---|
| Уровни здания | перенесено в модель: максимум, сброс deconstructed и dirty-флаги; серверная синхронизация — частично |
| `requestUpgrade` | частично: research effect, максимум, родитель и особые правила башни; не все проверки строителя и жизненного цикла |
| Уведомления | частично: research-предупреждения запросившему игроку; создание заказа — отслеженным close-subscribers с `RECEIVE_MESSAGES`. Вход по смене чанка и очистка приблизительно воспроизведены; явные подписки, смена измерения и точное расписание колоний ещё не подключены |
| `requestRepair` / `requestRemoval` | частично: создаются заказы допустимых типов; pickup и каскад дочерних зданий не завершены |
| `onUpgradeComplete` | частично: `isBuilt`, очередь claims, удаление ленты по известным углам; вызов из AI и callbacks отсутствуют |
| NBT `prestige` | перенесено в модель с нулевым значением по умолчанию; остальные поля и модули — частично |
| Fallback шахтёра | частично: модель пробует `Minecolonies Original`; серверный мост загружает blueprint и сохраняет pack, но не вызывается AI, нет async и кэша |
| Строительная лента | частично: заказ здания, collision-based solid и удаление по известным углам; декорации, связи соседей и точный legacySolid отсутствуют |

**`AbstractBuilding` / `AbstractSchematicProvider`**
- **Закрыто (модель):** `getBuildingLevel`, `getMaxBuildingLevel`,
  `setBuildingLevel` учитывают максимум типа, сброс `deconstructed` и
  dirty-флаги; тест `level_setter_matches_java_bounds_and_deconstruction`.
- `TODO(Port) AbstractSchematicProvider::setBuildingLevel`: подключить модель
  к серверному жизненному циклу и синхронизации клиентов.
- `requestUpgrade`, `requestRepair`, `requestRemoval`, `onUpgradeComplete`,
  чтение и запись NBT — TODO(Port): сверить и подключить все Java-побочные эффекты.
- `onUpgradeComplete`: точка `building_claims::on_builder_completed` помечает
  сохранённое здание `isBuilt`, ставит в очередь claims корневого здания и
  удаляет ленту по известным углам. Она ещё не вызывается строительным AI;
  пересчёт углов, callbacks модулей, запросы, исследования и prestige остаются
  TODO(Port), поэтому метод целиком не считается закрытым.
- NBT: модель `Building` читает и пишет `prestige` и использует ноль для старых
  записей без этого поля. `Resolver`, request-system и сериализация модулей
  ещё не сведены с Java; полная NBT-совместимость остаётся открытой.
- `building_modules.rs`: начальная инфраструктура выбирает серверные producer
  по реестру, читает вложенный тег или legacy-корень и сохраняет чужие теги.
  Создание поддержанных модулей подключено к трём путям регистрации хижин,
  load/save — к записи colony attachment. Большинство модулей, gameplay,
  сеть и dirty здания остаются TODO(Port).
- `WarehouseModule`: добавлены factory по зарегистрированному producer,
  значение `tagStorage` и increment; серверный lifecycle и передача view ещё
  не подключены. Некорректный тип `tagStorage` отклоняется вместо Java default.
- `WarehouseRequestQueueModule`: NBT очереди сохраняет factory-токены без
  преобразования и потери UUID; создание токенов, проверка factory, view,
  lifecycle и передача dirty зданию ещё не подключены.
- `SettingsModule`: скрипт `tools/group4_extract_settings.py` сверяет 21 producer
  и 61 ключ с Java; NBT поддерживает 21 producer и зарегистрированные factory.
  `builder_settings` использует встроенный Java список и default-конфигурацию,
  неизвестные итераторы сохраняет без изменений; живой реестр и конфигурация
  Structurize остаются TODO(Port). UI, research gating, игровые callbacks
  и разрешение рецепта ещё не подключены; полная реализация остаётся частичной.
- `AbstractCraftingBuildingModule`: NBT `recipes`/`disabledrecipes` и legacy
  ключи классов для известных producer подключены к сохранению. Регистрируется
  только `StandardToken`; `registerUse`, менеджер рецептов и gameplay не подключены.
- `FurnaceUserModule`: NBT `furnaces`/`pos` и legacy `furnacePos` подключены;
  creative-paste приблизительно регистрирует `minecraft:furnace` у ранее
  существовавшей хижины. Другие подклассы `FurnaceBlock`, callbacks по
  фактическому результату каждого блока, топливо и AI-строитель ещё открыты.
- `MinimumStockModule`: NBT item stack и `quantity` сохраняется без потери
  дополнительных тегов; ItemStorage equality, дедупликация и жизненный цикл
  запросов ещё не реализованы.
- `ItemListModule`: constructor defaults, NBT `itemList` и legacy-контейнер
  подключены; сравнение `ItemStorage`, управление списками и view остаются открыты.
- `AbstractSchematicProvider::getRotation` — частично: модель начинает с
  `cachedRotation = -1`, повторяет неудачный расчёт и кэширует успешный;
  создание заказа вычисляет поворот по blueprint и состоянию хижины; окно
  ресурсов вычисляет его при отсутствии кэша. Остальные вызовы getter,
  игровой тест и различение Java-классов блоков не покрыты.
  `TODO(Library) build_request::rotation_from_world`: SDK не раскрывает
  идентичность `AbstractBlockHut`/`DirectionalBlock`.
- Сверка ограничений: `BuildRequestMessage` делегирует в методы здания;
  `WindowBuildBuilding.canBeUpgraded` проверяет максимум и уровень родителя.
  `AbstractBuilding.requestUpgrade` дополнительно проверяет силу research
  effect хижины; общий предел уровнем ратуши в этих путях не найден.
  В данном Java-дереве `WindowHutUpgrade` и `IBuildingModule.canUpgrade`
  отсутствуют. `BuildingResearchRequirement` и его alternate-вариант
  ограничивают запуск исследований по уровням зданий (сумма или одно здание),
  а не вводят общий предел улучшений; модель `minecolonies-research` это учитывает.

**`AbstractBlockHut`**
- `onBlockPlacedByBuildTool`, `setup` — TODO(Port) группа 4: установка и creative completion неполны.
- `isVisible`, `getRequirements`, `areRequirementsMet`, `getDesc`,
  `getBlueprintDisplayName`, `getLevel`, `getStructureHandler`,
  `getBlueprintName`, `registerBlockItem`, `canRightClickWithoutPermissions`,
  `canPlaceAt` — TODO(Port) группа 4: поведение и игровая интеграция не сверены.
- Разрушение в Java вызывается из `ColonyPermissionEventHandler.on(BreakEvent)`,
  а выпадение инвентаря — из `AbstractColonyBlock.onRemove`. Порт обрабатывает
  только успешное разрушение игроком и ещё не воспроизводит выпадение инвентаря,
  отпускание чанков, полные callbacks модулей, животных, request manager и
  оповещение подписчиков. Назначения известных жителей очищаются по модулям;
  `hut_removal.rs::cancel_building_requests` подключён к request manager группы 5.
  `colony_manager.rs::Claim` хранит статические заявки и позиции зданий.
  Установка обновляет заявку в чанке хижины; творческое завершение схемы
  добавляет заявки радиуса нового уровня после загрузки чанков. Точка
  `on_builder_completed` использует тот же путь; её вызов из AI — TODO(Port)
  группа 5. Разрушение ожидает загрузки
  чанков радиуса и сохранённых углов через tickets, затем удаляет заявки и
  запись здания транзакционно. Используется Java-значение maxColonySize по
  умолчанию (20); конфигурация и вычисление отсутствующих углов не перенесены.
  Ожидающие заявки записываются в attachment колонии и повторно запрашиваются
  после перезапуска; запись здания и заявки изменяются транзакционно после
  загрузки. Нужна игровая проверка восстановления и обработки ошибок.
  Лента удаляется по сохранённым углам после записи
  данных (`construction_tape.rs::remove`); вычисление отсутствующих углов,
  атомарность с миром и обработка незагруженных чанков не реализованы.
  Удаление заказов и дочерних зданий тоже требует
  полной проверки порядка и побочных эффектов.

**`WindowBuildBuilding`**
- `canBeUpgraded` — TODO(Port) группа 4: UI и сервер проверяют максимум и
  уровень родителя; требуется проверка остальных переходов и игровая сверка.
- `addNeededResource`, `updateResourceList` — TODO(Port) группа 4: нет расчёта
  и отображения требуемых предметов.
- `onOpened`, `onUpdate` — TODO(Port) группа 4: нет обновления строителей,
  стилей и ресурсов по Java-таймингу.
- Открытие напрямую по клику отличается от Java `building.openGui`; нет
  выбора строителя и стиля, подтверждения предупреждений, `pickup`, возврата в
  окно здания и полной отмены занятого заказа. Метки и видимость кнопок
  воспроизведены лишь частично; проверка в игре не проводилась.

### Классы `core.blocks.huts`

Блоки зарегистрированы, но специфичное Java-поведение и хуки каждого класса не подтверждены.

- `BlockHutAlchemist` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutArchery` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutBaker` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutBarracks` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutBarracksTower` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutBeekeeper` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutBlacksmith` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutBuilder` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutChickenHerder` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutCitizen` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutCombatAcademy` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutComposter` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutConcreteMixer` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutCook` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutCowboy` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutCrusher` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutDeliveryman` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutDyer` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutEnchanter` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutFarmer` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutFisherman` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutFletcher` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutFlorist` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutGateHouse` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutGlassblower` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutGraveyard` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutGuardTower` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutHospital` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutKitchen` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutLibrary` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutLumberjack` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutMechanic` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutMiner` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutMysticalSite` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutNetherWorker` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutPlantation` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutRabbitHutch` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutSawmill` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutSchool` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutShepherd` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutSifter` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutSmeltery` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutStable` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutStoneSmeltery` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutStonemason` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutSwineHerder` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutTavern` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutTownHall` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutUniversity` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockHutWareHouse` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockPostBox` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `BlockStash` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `LargeQuarry` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `MediumQuarry` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
- `SimpleQuarry` — TODO(Port) группа 4: поклассовая сверка поведения и хуков.
