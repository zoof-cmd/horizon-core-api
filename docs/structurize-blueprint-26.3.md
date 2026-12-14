# Аудит совместимости blueprint с 26.3

## Исходные данные

Однократное чтение файлов `examples/ports/minecolonies/data/minecolonies/blueprints`
через `structurize-blueprint::Blueprint::read_file`: **9 515 файлов**, ошибок
разбора **0**, все с `mcversion = 3465` (1.20.1). В них 612 400 записей
палитры и 1 055 050 записей BlockEntity. Это количество записей, не различных
ID и не число установленных блоков. В палитрах `minecraft:grass` встречается
1 715 раз, `minecraft:grass_block` — 2 389 раз. Первый переименовывается
ванильным datafix в `minecraft:short_grass`; второй — самостоятельный блок,
его нельзя заменять на траву-растение.

Воспроизведение из корня репозитория (с установленным Rust SDK):

```sh
. /root/work/incoming/rust-env.sh
CARGO_TARGET_DIR=/tmp/opencode/structurize-target cargo run --offline --release \
  --manifest-path examples/ports/structurize/src/structurize-blueprint/Cargo.toml \
  --example audit -- examples/ports/minecolonies/data/minecolonies/blueprints
```

В NBT BlockEntity найдено 5 146 compound с `id` и `Count`/`count`, в том
числе пустые стеки `minecraft:air` с `Count: 0`; 372 имеют старый `tag`.
Поля этого `tag`: `Damage` (214), `Potion` (92), `Fireworks` (18), `pages`
(20), `textureData` (26), `structurize:start_pos` (2), `structurize:end_pos`
(2). Это рекурсивное число встреч полей, а не инвентарей. Java-стойки пишут
полный список `inventory` по индексу, ванильные контейнеры — `Items` с `Slot`.
Например, у 119 старых пугал есть `inventory` с пустым стеком air; считать
его заполненным слотом неправильно.

Сравнение **только модовых ID по строкам объявлений** `*/src/registry.rs`:
157 различных ID блоков и 18 предметов в чертежах; отсутствует и как блок, и
как предмет `multipiston:multipistonblock` (соответственно 41 запись палитры и
2 стекоподобные записи). Это не проверка свойств блоков или реального реестра
движка. Полный список неизвестных движку ID и число успешно преобразованных
записей пока не измерены: настоящий серверный реестр и вызовы datafix не
доступны этому автономному аудиту.

Multi-Piston — отдельный мод и кандидат на отдельный порт: затронут 41 чертёж,
в них 189 блоков. Если мод не загружен, размещение пропускает эти позиции,
сохраняя существующие блоки и BlockEntity, и пишет предупреждение с числом
пропущенных блоков. При загруженном моде состояние проверяется обычным образом.
Два предмета Multi-Piston в инвентарях не пропускаются: неизвестный предмет
вызывает ошибку, чтобы не потерять содержимое.

## Выбор

Не переписывать исходные файлы: они версионированы, могут использоваться
Java-портом и обновляться извне. Преобразовывать копию после загрузки и до
поворота и записи в мир: блоки — через `ServerHost::upgrade_block_state_nbt`,
BlockEntity — через `upgrade_block_entity_nbt`. SDK не предоставляет отдельный
`ITEM_STACK` datafix; для списка старой стойки используется временный
ванильный chest с `Items`, схема которого применяет тот же item datafix.
Координаты, слоты, число предметов и компоненты необходимо проверять после
преобразования и загрузки. При неизвестном ID, несохранившемся стеке или
неподдерживаемом инвентаре операция должна завершаться ошибкой, а не удалять
данные молча. В исходных файлах преобразовано **0** записей; преобразование
происходит при попытке размещения.

Отдельная автономная проверка `horizon_world::datafix` из исходников SDK
подтвердила для версии 3465: `minecraft:grass` становится `minecraft:short_grass`,
а `Items` временного chest сохраняет `Slot` и преобразует меч с `Damage: 5` и
зелье с `Potion: minecraft:water` в `count` и соответствующие компоненты.
Для модовых предметов `textureData` и `structurize:start_pos` сохранились
внутри `minecraft:custom_data`; это сохранение NBT, а не доказательство того,
что Domum и Structurize уже читают эти поля из нового компонента.
Это проверка datafix, не проверка реестра мода или загрузки в живой контейнер.

Пять образцов medievaloak (`builder1`, `townhall1`, `farmer1`, `baker1`,
`warehouse1`) прочитаны и размещены в тестовом `MemoryWorld`: 5 файлов, 210
записей палитры, 105 BlockEntity, один пустой стек пугала. `MemoryWorld` не
применяет серверный datafix и не проверяет реестр; это **не** подтверждение
совместимости с 26.3 или читаемости заполненных контейнеров.
Ещё пять зданий с заполненными контейнерами (`acacia/mechanic3`,
`birch/dyer1`, `birch/crusher3`, `cavern/chickenherder3`,
`sandstone/stable3`) прошли тест сохранения исходных списков `Items` или
`inventory` в `MemoryWorld`. Это также только проверка старого NBT.

```sh
. /root/work/incoming/rust-env.sh
MINECOLONIES_BLUEPRINTS="$PWD/examples/ports/minecolonies/data/minecolonies/blueprints/minecolonies" \
  CARGO_TARGET_DIR=/tmp/opencode/structurize-target \
  cargo test --offline --manifest-path examples/ports/structurize/Cargo.toml
```

`TODO(Library) migration.rs::upgrade`: проверить datafix и каждый ID против
настоящего реестра 26.3 и собрать итоговый перечень отказов на всех 9 515
файлах. `TODO(Library) placement.rs::ServerWorld::set_block_entity`: проверить
реальные контейнеры с компонентами на движке, включая заполненные стойки и
ванильные блоки. `TODO(Library) migration.rs::upgrade_rack_inventory`: поддержать
содержимое за пределами 27 слотов и здания, которым порт ещё не зарегистрировал
контейнер; сейчас они отклоняются. При проверке после записи ошибка может возникнуть
уже после изменения части мира — отката пока нет. Игру на этой машине не запускали.
