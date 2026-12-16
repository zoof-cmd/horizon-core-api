# Группа 7: покрытие Java — набеги и бой

Статус на начало работы: частичная чистая модель не означает подключение к
игровому серверу. Игровая проверка отсутствует.

| Java-класс / методы | Статус Rust |
| --- | --- |
| `EntityInitializer` и `Entity*Raider` / регистрация, атрибуты, AI | Не перенесены; яйца отключены согласно `registry-audit-minecolonies.md`. |
| `AbstractEntityMinecoloniesRaider`, `RaiderMeleeAI`, `RaiderRangedAI`, `RaiderWalkAI` | Не перенесены. |
| `RaidManager::write`, `read`, `RaidHistory`, `RaidSpawnInfo` | Частичная модель JSON в `minecolonies-colony/src/raids.rs`; подключение к NBT игрового сервера не подтверждено. |
| `RaidManager::onNightFall`, `raidThisNight`, `calculateRaiderAmount`, `getColonyRaidLevel`, `raiderEvent` | Частичная модель в `raids.rs`; игровой адаптер, создание событий и существ не подтверждены. |
| `RaidManager::onRaidEventFinished`, `onLostCitizen`, `onRaiderDeath` | Частичная модель в `raids.rs`; игровые сообщения и боевые события не подключены. |
| `Horde`, `ShipSize`, `HordeRaidEvent`, `AbstractShipRaidEvent` и конкретные события рейдов | Horde и ShipSize моделируются в `raids.rs`; игровой жизненный цикл событий и кораблей не подключён. |
| `AbstractBuildingGuards`, `BuildingGuardTower`, `GuardBuildingModule`, `AbstractEntityAIGuard` | Полное поведение не перенесено; регистрация блоков хижин не означает работоспособность гвардии. |
| `ItemScrollGuardHelp::finishUsingItem` | Зарегистрирован общий предмет и анимация; вызов гвардейцев не подключён. |

Эта таблица намеренно консервативна: наличие моделей и отдельных методов не
является подтверждением совместимости сохранений и поведения 1:1.
