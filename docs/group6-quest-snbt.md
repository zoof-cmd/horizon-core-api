# SNBT наград квестов

Инвентаризация: `. /root/work/incoming/rust-env.sh && python3 tools/inventory-quest-snbt.py`.
Список относится к встроенному `data/minecolonies/colony/quests`.

| Файл | Поле | SNBT |
| --- | --- | --- |
| `general/alchemy.json` | `$.rewards[0].details.nbt` | `{id: "minecraft:splash_potion", Count: 1b, tag: {RepairCost: 0, Potion: "minecraft:poison", display: {Name: '{"text":"Suspicious Potion"}'}}}` |
| `general/ancientmagic.json` | `$.rewards[0].details.nbt` | `{Potion:"minecraft:luck"}` |
| `general/ancientmagic.json` | `$.rewards[1].details.nbt` | `{Potion:"minecraft:luck"}` |
| `general/ancientmagic.json` | `$.rewards[2].details.nbt` | `{Potion:"minecraft:luck"}` |

`Potion` переводится в `minecraft:potion_contents`. Для `alchemy` Java вызывает
`ItemStack.setTag` со всем указанным compound как с **тегом** предмета
`minecraft:potion`, поэтому вложенные `id`, `Count`, `tag.Potion` и
`tag.display.Name` сохраняются в `minecraft:custom_data`, а не переосмысляются
как тип предмета, зелье и название. Иначе результат отличался бы от Java.

Непереводимых строк во встроенных наградах нет. Неизвестные строки сторонних
датапаков не конвертируются: полная семантика произвольного SNBT и миграции
старых тегов в компоненты ещё не перенесена; награда остаётся в очереди.
