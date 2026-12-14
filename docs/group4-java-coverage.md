# Группа 4: соответствие Java

Статус на `33094ba0`. «Частично» означает наличие только названного среза,
не эквивалентность Java и не проверку в игре. Источник: локальные Java-деревья
MineColonies и Structurize 1.20.1; границы группы — `port-plan-minecolonies.md`,
§4 и запрос на Complete, work orders, хуки хижин и окно постройки.

| Java-класс | Статус и порт |
|---|---|
| `structurize.items.ItemBuildTool` | Частично: `structurize/src/build_tool_client.rs`, нужен игровой тест. |
| `structurize.client.gui.WindowExtendedBuildTool` | Частично: каталог BlockUI и контур габаритов; модели не рендерятся. |
| `structurize.network.messages.BuildToolPlacementMessage` | Частично: поля и байты проверены; обработчики не полны. |
| `minecolonies.core.placementhandlers.main.SurvivalHandler` | Частично: `build_tool_placement.rs`, только воздух и overworld; есть отличия проверок. |
| `minecolonies.api.util.CreativeBuildingStructureHandler` | Частично: `build_tool_creative.rs` регистрирует распознанные хижины после вставки, сохраняет поворот основного здания и пишет часть blueprint-данных. Нет полного `triggerSuccess`, регистрации всех блоков, completion-хуков и игрового теста. |
| `minecolonies.api.blocks.AbstractBlockHut` | Частично: установка block item и удаление записей здания, дочерних зданий и заказов при разрушении игроком. Нет полной очистки жителей, запросов, ленты и обработки неигровых разрушений. |
| `minecolonies.core.colony.managers.RegisteredStructureManager` | Частично: запись здания в attachment; нет полного `addNewBuilding`, уведомлений и completion-хуков. |
| `minecolonies.core.tileentities.TileEntityColonyBuilding` | Частично: начальные поля BE; schematic data и жизненный цикл не полны. |
| `minecolonies.core.colony.buildings.AbstractSchematicProvider` | Частично: чистая модель buildings; синхронизация уровней/данных неполная. |
| `minecolonies.core.colony.buildings.AbstractBuilding` | Частично: чистая модель `minecolonies-colony/src/buildings.rs`; серверный жизненный цикл не полон. |
| `minecolonies.core.colony.workorders.WorkManager` | Частично: чистая модель `workorders.rs` и добавление одного заказа; интеграция менеджера не полна. |
| `minecolonies.core.colony.workorders.AbstractWorkOrder` | Частично: чтение и запись NBT проверяются round-trip для режимов здания, декорации, поля и шахты; неизвестные теги сохраняются только при явном объединении с исходным NBT. Серверные переходы не полны. |
| `minecolonies.core.colony.workorders.WorkOrderBuilding` | Частично: создаётся заказ level 0→1; запросы upgrade/repair/remove не подключены к серверу. |
| `minecolonies.core.colony.workorders.WorkOrderDecoration` | Частично: чистая модель; игровая интеграция отсутствует. |
| `minecolonies.core.colony.workorders.WorkOrderPlantationField` | Частично: чистая модель; игровая интеграция отсутствует. |
| `minecolonies.core.colony.workorders.WorkOrderMiner` | Частично: чистая модель; игровая интеграция отсутствует. |
| `minecolonies.core.colony.buildings.workerbuildings.BuildingBuilder` | Частично: данные и логика вендора; работа строителя — группа 5. |
| `minecolonies.core.client.gui.WindowBuildBuilding` | Частично: XML открыт для авторизованного клика; кнопки build/repair/remove отправляют запрос. Стили, выбор строителя и список ресурсов не подключены. |
| `minecolonies.core.network.messages.server.colony.building.BuildRequestMessage` | Частично: проверка измерения, расстояния, колонии, прав, уровня и чертежа; автоматический выбор строителя пока заглушка, дочерние здания и отмена ожидающего заказа не реализованы. |
| `minecolonies.core.network.messages.server.colony.building.BuildPickUpMessage` | Не готов. |
| `minecolonies.core.network.messages.server.colony.building.BuildingSetStyleMessage` | Не готов. |
| `minecolonies.core.network.messages.server.colony.WorkOrderChangeMessage` | Частично: смена приоритета и удаление незанятого заказа; занятые заказы отклоняются, completion/отмена строителя и удаление ленты ещё не подключены. |

`core.blocks.huts.*` — семейство конкретных хижин; общая регистрация блоков
не равна переносу специфичных Java-условий и хуков каждого класса. Полный
поклассовый аудит этого семейства остаётся открытым.

`TODO(Library) build_tool_creative::place`: уведомление других модов об
`EntityPlaceEvent` при вставке; собственная регистрация выполняется напрямую.

### Классы `core.blocks.huts`

Все строки ниже: **частично** — блоки зарегистрированы, но специфичное Java-поведение и хуки каждого класса не подтверждены.

- `BlockHutAlchemist`
- `BlockHutArchery`
- `BlockHutBaker`
- `BlockHutBarracks`
- `BlockHutBarracksTower`
- `BlockHutBeekeeper`
- `BlockHutBlacksmith`
- `BlockHutBuilder`
- `BlockHutChickenHerder`
- `BlockHutCitizen`
- `BlockHutCombatAcademy`
- `BlockHutComposter`
- `BlockHutConcreteMixer`
- `BlockHutCook`
- `BlockHutCowboy`
- `BlockHutCrusher`
- `BlockHutDeliveryman`
- `BlockHutDyer`
- `BlockHutEnchanter`
- `BlockHutFarmer`
- `BlockHutFisherman`
- `BlockHutFletcher`
- `BlockHutFlorist`
- `BlockHutGateHouse`
- `BlockHutGlassblower`
- `BlockHutGraveyard`
- `BlockHutGuardTower`
- `BlockHutHospital`
- `BlockHutKitchen`
- `BlockHutLibrary`
- `BlockHutLumberjack`
- `BlockHutMechanic`
- `BlockHutMiner`
- `BlockHutMysticalSite`
- `BlockHutNetherWorker`
- `BlockHutPlantation`
- `BlockHutRabbitHutch`
- `BlockHutSawmill`
- `BlockHutSchool`
- `BlockHutShepherd`
- `BlockHutSifter`
- `BlockHutSmeltery`
- `BlockHutStable`
- `BlockHutStoneSmeltery`
- `BlockHutStonemason`
- `BlockHutSwineHerder`
- `BlockHutTavern`
- `BlockHutTownHall`
- `BlockHutUniversity`
- `BlockHutWareHouse`
- `BlockPostBox`
- `BlockStash`
- `LargeQuarry`
- `MediumQuarry`
- `SimpleQuarry`
