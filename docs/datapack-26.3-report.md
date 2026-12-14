# Миграция datapack 1.20.1 → Horizon 26.3

## Forge: источники и разрешение имён

Артефакт Forge `1.20.1-47.4.0-universal.jar`, SHA-256 `2b0e97b22fd4d043dbbcc8e0a44ef0d58915689ed9224e4cd28d5c4976a16bcc`; извлечены 321 определение в `/root/work/incoming/inv/forge-tags.json`. Числа ниже — вхождения буквального `forge:` во всех файлах `data` main и generated, включая дубликаты, не только в выбранных файлах.

Всего 38 имён: 37 имён тегов переведено в `c:`, одно (`forge:loot_table_id`) — тип условия в непереносимых глобальных модификаторах лута. Замен на `minecraft:` нет: точные эквиваленты для использованных имён не подтверждены. В частности, `forge:stone` шире ванильного stone, а item-тег `minecraft:crops/wheat` не подтверждён.

Создано 43 файлов тегов `data/c/tags/`: item, block и worldgen/biome; имена с несколькими контекстами имеют отдельные определения. Непустые определения рекурсивно развёрнуты из Forge; ванильные вложенные ссылки сохранены. Это снимок состава Forge 1.20.1 и он не включает будущие добавления других модов.

| Имя | Вхождений | Разрешение |
|---|---:|---|
| `forge:chests` | 8 | `c:chests (items)` |
| `forge:cobblestone` | 7 | `c:cobblestone (blocks)`, `c:cobblestone (items)` |
| `forge:crops` | 2 | `c:crops (items)` |
| `forge:crops/wheat` | 4 | `c:crops/wheat (items)` |
| `forge:dusts` | 1 | `c:dusts (items)` |
| `forge:dusts/redstone` | 2 | `c:dusts/redstone (items)` |
| `forge:dyes` | 5 | `c:dyes (items)` |
| `forge:eggs` | 1 | `c:eggs (items)` |
| `forge:end_stones` | 4 | `c:end_stones (blocks)`, `c:end_stones (items)` |
| `forge:gems` | 1 | `c:gems (items)` |
| `forge:glass` | 8 | `c:glass (blocks)`, `c:glass (items)` |
| `forge:glass_panes` | 2 | `c:glass_panes (items)` |
| `forge:gravel` | 2 | `c:gravel (items)` |
| `forge:ingots` | 5 | `c:ingots (items)` |
| `forge:ingots/gold` | 1 | `c:ingots/gold (items)` |
| `forge:ingots/iron` | 1 | `c:ingots/iron (items)` |
| `forge:is_cold` | 1 | `c:is_cold (worldgen/biome)` |
| `forge:is_desert` | 3 | `c:is_desert (worldgen/biome)` |
| `forge:is_dry` | 1 | `c:is_dry (worldgen/biome)` |
| `forge:is_peak` | 8 | `c:is_peak (worldgen/biome)` |
| `forge:is_plains` | 10 | `c:is_plains (worldgen/biome)` |
| `forge:is_snowy` | 1 | `c:is_snowy (worldgen/biome)` |
| `forge:is_swamp` | 1 | `c:is_swamp (worldgen/biome)` |
| `forge:is_wet/overworld` | 1 | `c:is_wet/overworld (worldgen/biome)` |
| `forge:loot_table_id` | 23 | не переносится: условие Forge loot modifier, нужен код |
| `forge:netherrack` | 1 | `c:netherrack (blocks)` |
| `forge:nuggets` | 3 | `c:nuggets (items)` |
| `forge:nuggets/iron` | 1 | `c:nuggets/iron (items)` |
| `forge:obsidian` | 4 | `c:obsidian (blocks)` |
| `forge:ores/redstone` | 1 | `c:ores/redstone (items)` |
| `forge:rods/wooden` | 6 | `c:rods/wooden (items)` |
| `forge:sand` | 2 | `c:sand (items)` |
| `forge:sandstone` | 3 | `c:sandstone (blocks)`, `c:sandstone (items)` |
| `forge:seeds` | 2 | `c:seeds (items)` |
| `forge:stone` | 12 | `c:stone (blocks)`, `c:stone (items)` |
| `forge:storage_blocks` | 6 | `c:storage_blocks (blocks)`, `c:storage_blocks (items)` |
| `forge:storage_blocks/redstone` | 1 | `c:storage_blocks/redstone (items)` |
| `forge:string` | 36 | `c:string (items)` |

Потерь ссылок потребителей из-за пустых или неизвестных тегов: **0**. Внутри `forge:is_cold` отсутствует необязательный вложенный `forge:is_cold/nether` в артефакте; он не добавлен. Удалены блоки условий загрузки Forge: **0** — в обработанных переносимых файлах они не обнаружены. Условия триггеров advancements и условия ванильного лута сохранены.

Теги хранятся только в одном моде каждый; при раздельной установке модов необходимо обеспечить загрузку мода-владельца соответствующего тега.

## Конфликты main/generated

Сравнение нормализованных JSON: 38 пар, 37 различаются; выбран generated. Примеры: у квестов `guides/buildergoggles`, `guides/resourcescroll`, `guides/rallybanner` обычные названия заменены ключами локализации в generated.

## minecolonies
Файлов: 11788; размер: 38449374 байт; пропущено исходных файлов: 40.

### Оставшиеся пропуски
- `minecolonies/loot_modifiers/supplycamp_loot.json` — глобальный Forge loot modifier: механизма нет, требуется реализация кодом
- `minecolonies/loot_modifiers/supplyship_loot.json` — глобальный Forge loot modifier: механизма нет, требуется реализация кодом
- `minecolonies/recipes/compostables.json` — неподдерживаемый тип или ингредиент: []
- `minecolonies/recipes/compostables_poor.json` — неподдерживаемый тип или ингредиент: []
- `minecolonies/recipes/compostables_rich.json` — неподдерживаемый тип или ингредиент: []
- `minecolonies/recipes/soy_milk.json` — неподдерживаемый тип или ингредиент: []
- `minecraft/loot_tables/blocks/black_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/black_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/blue_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/blue_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/brown_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/brown_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/cyan_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/cyan_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/gray_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/gray_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/green_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/green_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/light_blue_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/light_blue_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/light_gray_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/light_gray_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/lime_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/lime_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/magenta_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/magenta_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/orange_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/orange_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/pink_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/pink_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/purple_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/purple_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/red_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/red_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/white_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/white_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/yellow_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `minecraft/loot_tables/blocks/yellow_wall_banner.json` — переопределение ванильной таблицы лута: запрещённый namespace, требуется реализация кодом
- `forge/loot_modifiers/global_loot_modifiers.json` — глобальный Forge loot modifier: механизма нет, требуется реализация кодом
- `structurize/tags/blocks/good_solid_for_placeholder.json` — чужой namespace: требуется согласование с владельцем Structurize

## structurize
Файлов: 16; размер: 4754 байт; пропущено исходных файлов: 0.

### Оставшиеся пропуски
- Нет.

## domum_ornamentum
Файлов: 221; размер: 114905 байт; пропущено исходных файлов: 82.

### Оставшиеся пропуски
- `domum_ornamentum/recipes/blockpaperwall.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/blockpillar.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/blocktiledpaperwall.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/blockypillar.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/center_light.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/crossed_light.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/dark_brick.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/dark_brick_stair.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/double_crossed.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/down_gated.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/dynamic_timberframe.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/fancy_door_creeper.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/fancy_door_full.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/fancy_light.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/fancy_trapdoors_creeper.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/fancy_trapdoors_full.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/four_light.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/framed.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/framed_light.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/horizontal_light.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/horizontal_plain.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/light_brick.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/light_brick_stair.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/one_crossed_lr.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/one_crossed_rl.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_boss.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_coffer.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_full.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_horizontal_bars.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_horizontally_squiggly_striped.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_horizontally_striped.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_moulding.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_port_manteau.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_porthole.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_roundel.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_slot.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_vertical_bars.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_vertically_squiggly_striped.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_vertically_striped.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/panel_waffle.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/plain.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/post_double.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/post_heavy.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/post_pinched.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/post_plain.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/post_quad.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/post_turned.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/shingle.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/shingle_flat.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/shingle_flat_lower.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/shingle_slab.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/shingle_steep.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/shingle_steep_lower.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/side_framed.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/side_framed_horizontal.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/squarepillar.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/up_gated.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_doors_compat_full.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_doors_compat_port_manteau.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_doors_compat_vertically_striped.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_doors_compat_waffle.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_fence_compat.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_fence_gate_compat.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_slab_compat.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_stairs_compat.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_boss.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_coffer.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_full.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_horizontal_bars.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_horizontally_squiggly_striped.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_horizontally_striped.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_moulding.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_port_manteau.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_porthole.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_roundel.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_slot.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_vertical_bars.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_vertically_squiggly_striped.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_vertically_striped.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_trapdoors_compat_waffle.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vanilla_wall_compat.json` — неподдерживаемый тип или ингредиент: []
- `domum_ornamentum/recipes/vertical_light.json` — неподдерживаемый тип или ингредиент: []

## blockui
Файлов: 1; размер: 364 байт; пропущено исходных файлов: 0.

### Оставшиеся пропуски
- Нет.

## Проверки и ограничения

- JSON проверены через `json.loads`; в перенесённых JSON нет строк `forge:`. Схемы и загрузка в игре не проверены.
- `loot_modifiers` и `forge/loot_modifiers/global_loot_modifiers.json` не перенесены: глобальным модификаторам лута нужна реализация кодом.
- 32 `minecraft/loot_tables/blocks/*_banner.json` не перенесены: упаковщик запрещает `minecraft` вне `tags/`, требуются переопределения кодом.
- Собственные типы рецептов, пользовательские loot-предикаты, worldgen и NBT требуют отдельной реализации или проверки в Horizon.
