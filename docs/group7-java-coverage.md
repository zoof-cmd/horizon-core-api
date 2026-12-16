# Группа 7: покрытие Java — набеги и бой

Статус на начало работы: частичная чистая модель не означает подключение к
игровому серверу. Игровая проверка отсутствует.

| Java-класс / методы | Статус Rust |
| --- | --- |
| `EntityInitializer` и `Entity*Raider` / регистрация, атрибуты, AI | 36 ID рейдеров и лагерных вариантов объявлены на шаблоне зомби с базовыми общими атрибутами; специфическая логика не перенесена. Яйца остаются отключены согласно `registry-audit-minecolonies.md`. |
| `AbstractEntityMinecoloniesRaider`, `RaiderMeleeAI`, `RaiderRangedAI`, `RaiderWalkAI` | Не перенесены. |
| `RaidManager::write`, `read`, `RaidHistory`, `RaidSpawnInfo` | Частичная модель JSON в `minecolonies-colony/src/raids.rs`; подключение к NBT игрового сервера не подтверждено. |
| `RaidManager::onNightFall`, `raidThisNight`, `calculateRaiderAmount`, `getColonyRaidLevel`, `raiderEvent` | Частичная модель в `raids.rs`; игровой адаптер, создание событий и существ не подтверждены. |
| `RaidManager::onRaidEventFinished`, `onLostCitizen`, `onRaiderDeath` | Частичная модель в `raids.rs`; игровые сообщения и боевые события не подключены. |
| `Horde`, `ShipSize`, `HordeRaidEvent`, `AbstractShipRaidEvent` и конкретные события рейдов | Horde и ShipSize моделируются в `raids.rs`; игровой жизненный цикл событий и кораблей не подключён. |
| `AbstractBuildingGuards`, `BuildingGuardTower`, `GuardBuildingModule`, `AbstractEntityAIGuard` | Полное поведение не перенесено; регистрация блоков хижин не означает работоспособность гвардии. |
| `ItemScrollGuardHelp::finishUsingItem` | Зарегистрирован общий предмет и анимация; вызов гвардейцев не подключён. |

Эта таблица намеренно консервативна: наличие моделей и отдельных методов не
является подтверждением совместимости сохранений и поведения 1:1.

## Временные сущности

Все 18 рейдовых ID и соответствующие 18 `camp*` из `EntityInitializer` имеют
общий `minecraft:zombie` шаблон. Значения health 20, armor 0, speed 0.25,
follow range 70 и attack damage 2 соответствуют общему
`AbstractEntityMinecoloniesMonster::getDefaultAttributes`, но не инициализации
при создании в рейде `RaiderMobUtils::setMobAttributes` и переопределениям
вождей. Не реализованы `mc_mob_damage`, размеры, экипировка, здоровье в зависимости
от колонии и сложности, сохранение состояния, боевой AI, внешний вид, звуки и
поведение лагерных существ. Зомби наследует свои цели, горение на солнце,
подводное поведение и взаимодействия, поэтому это не игровые аналоги Java.
Яйца намеренно не разблокированы и автоматический спавн не подключён.

TODO(Library): `crates/horizon-mod-vocab/src/host/living.rs::living_set_attribute_base`
меняет только уже имеющиеся у типа атрибуты, а не добавляет
`minecolonies:mc_mob_damage`; полноценный набор атрибутов Java недоступен этим
методом. Unit-тест 36 деклараций выполнен напрямую через `rustc`; полный
`cargo test` в изолированной копии превысил тайм-аут сборки SDK. Игровая
проверка и проверка загрузки ресурсного пакета не выполнены.
