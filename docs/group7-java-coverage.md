# Группа 7: покрытие Java — набеги и бой

Статус на начало работы: частичная чистая модель не означает подключение к
игровому серверу. Игровая проверка отсутствует.

| Java-класс / методы | Статус Rust |
| --- | --- |
| `EntityInitializer` / типы и размеры | 36 ID на шаблоне зомби: другое тело, размеры, внешность и поведение. Это расхождение с Java, не полноценная регистрация классов. |
| `ForgeSpawnEggItem::useOn` | Клик по блоку частично перенесён в `items/raider_eggs.rs` для 18 лагерных ID; расхождения и ограничения перечислены в `registry-audit-minecolonies.md`. |
| `AbstractEntityMinecoloniesMonster::getDefaultAttributes` | Общие значения в 36 декларациях, кроме собственного `mc_mob_damage`; TODO(Library): `crates/horizon-mod-vocab/src/host/living.rs::living_set_attribute_base` не добавляет отсутствующий атрибут. |
| `RaiderMobUtils::setMobAttributes`, `Entity*Raider::initStatsFor` | Расчёт `raider_stats.rs` покрывает масштабирование и отличия вождей, но рейдовые значения ещё не применяются при спавне. Лагерные значения по сложности мира применяются при новом входе в мир; `minecraft:attack_damage` заменяет недоступный `mc_mob_damage`, поэтому урон зомби и бонус оружия не идентичны Java. |
| `RaiderMobUtils::setEquipment` | При новом входе сущности назначаются Java-оружие и броня, включая два варианта пиратской формы; заменяется случайная экипировка зомби. Расхождения: используется генератор уровня вместо `new Random()`, а повторный вход после переноса между измерениями тоже считается новым и может перезаписать экипировку. Загрузка с диска её сохраняет. |
| `AbstractEntityMinecoloniesMonster`, `RaiderMeleeAI`, `RaiderRangedAI`, `RaiderWalkAI` | AI рейдеров отсутствует, действует AI зомби, включая горение на солнце. |
| `RaidManager::write`, `read`, `RaidHistory`, `RaidSpawnInfo` | Адаптер Java NBT `raid_nbt.rs` проверен unit-тестами, но ещё не подключён к игровому жизненному циклу. Неверные типы отклоняются вместо Java-приведения; неизвестные поля сохраняются при неизменном порядке записей. |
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
вождей. Для лагерных существ отдельно применяются здоровье и броня по сложности
мира, `minecraft:attack_damage` приближает собственный Java-атрибут урона.
Не реализованы `mc_mob_damage`, размеры, здоровье в зависимости
от колонии, сохранение состояния рейда, боевой AI, внешний вид, звуки и
поведение лагерных существ. Зомби наследует свои цели, горение на солнце,
подводное поведение и взаимодействия, поэтому это не игровые аналоги Java.
Рейдовый автоматический спавн не подключён; яйца частично работают только по
клику на блок и создают этих временных зомби, а не Java-сущности.

TODO(Library): `crates/horizon-mod-vocab/src/host/living.rs::living_set_attribute_base`
меняет только уже имеющиеся у типа атрибуты, а не добавляет
`minecolonies:mc_mob_damage`; полноценный набор атрибутов Java недоступен этим
методом. Unit-тест 36 деклараций выполнен напрямую через `rustc`; полный
`cargo test` в изолированной копии превысил тайм-аут сборки SDK. Игровая
проверка и проверка загрузки ресурсного пакета не выполнены.
