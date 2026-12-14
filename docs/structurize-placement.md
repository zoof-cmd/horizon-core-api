# Размещение Structurize

Адаптер `placement.rs::place` поворачивает и зеркалит чертёж через
`structurize-blueprint`, затем выполняет creative-расстановку через
`structurize-placement::StructurePlacer`. Состояния блоков разрешаются движком;
BlockEntity получает NBT через `replace_data`, оповещение блоков — с флагами 3.
До первого изменения проверяются размеры (до 100 000 блоков), состояния и
загруженность всех позиций. При ошибке в процессе ранее сделанные изменения
не откатываются. Юнит-тест использует `MemoryWorld`, а не запущенную игру.

- `TODO(Library) placement.rs::place`: заменить `HeuristicRules` ответами
  движка, подключить datafix старых версий и поэтапную очередь вместо одной
  синхронной операции.
- `TODO(Library) placement.rs::ServerWorld::has_entity_at` и
  `placement.rs::ServerWorld::add_entity`: поддержать сущности; пока чертёж с
  сущностями отклоняется до изменений.
- `TODO(Library) placement.rs::ServerWorld::set_block_entity`: различать отказ
  `replace_data` от неизменившегося значения (`Ok(false)`).

## Команда для проверки

`/structurize paste <pos> <pack> <path> [rotation [mirror [pretty]]]` —
только оператор уровня 2 в creative. Как в Java, точки в имени пакета
заменяются пробелами, а в пути — разделителями каталогов; суффикс
`.blueprint` добавляется автоматически. Например:

```
/structurize paste ~ ~ ~ Medieval.Oak military.guardtower2 0 false false
```

Поворот: `0` — без поворота, `1` — 90° по часовой, `2` — 180°,
`3` — 90° против часовой; `mirror` и `pretty` — `true`/`false`.
Территория должна быть загружена. `TODO(Library) commands.rs::run` — Java
также принимает необязательного целевого игрока и допускает creative-игрока
без требования уровня оператора; остальные команды Structurize не подключены.
Команда не проверена в игре.
