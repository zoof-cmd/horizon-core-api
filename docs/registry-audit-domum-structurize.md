# Сверка Domum Ornamentum и Structurize — не завершена

Автоматическое извлечение ниже — **не подтверждение полного соответствия**: выражения Java могут ссылаться на константы, наследуемые конструкторы и динамические свойства. Неполные и неоднозначные случаи требуют ручной проверки. Источник записей: `decl.tsv`; состояния извлечены из variants/multipart blockstates и могут не включать неотрисованные Java-состояния.

У материально-текстурируемых блоков DO материал хранится в `MateriallyTexturedBlockEntity`, а не определяется идентификатором шаблона. Например, `PaperWallBlock.setPlacedBy` переносит `textureData` из предмета в block entity; сам шаблон панели не воспроизводит динамическую текстуру. Также материалы могут влиять на прочность и звук; это не сводится к одному статическому значению.

Частично вручную проверены `blockpaperwall` и `blocktiledpaperwall` (наследуют
панель, а не стену), а также четыре блока Structurize: только
`blocksubstitution` и `blocktagsubstitution` имеют уменьшенную форму. Их
условное прохождение с scan tool и отдельная форма опоры пока не перенесены;
данные block entity и clone item также требуют отдельной реализации.

| Тип и ID | Java-класс → прямой базовый класс | Свойства в исходнике класса | Значения в blockstate | Статус |
| --- | --- | --- | --- | --- |
| block `domum_ornamentum:architectscutter` | `ArchitectsCutterBlock` → `AbstractBlock` | `.sound(SoundType.STONE); .strength(3.5F)` | facing=east/north/south/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:beige_bricks` | `BrickBlock` → `AbstractBlock` | `.sound(SoundType.STONE); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:beige_stone_bricks` | `BrickBlock` → `AbstractBlock` | `.sound(SoundType.STONE); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:black_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:black_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:blockbarreldeco_onside` | `BarrelBlock` → `AbstractBlock` | `.strength(3f, 1f)` | facing=east/north/south/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:blockbarreldeco_standing` | `BarrelBlock` → `AbstractBlock` | `.strength(3f, 1f)` | facing=east/north/south/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:blockpaperwall` | `PaperWallBlock` → `AbstractBlockPane` | `.strength(BLOCK_HARDNESS, RESISTANCE)` | north=false/true, south=false/true, west=false/true, east=false/true | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:blockpillar` | `PillarBlock` → `AbstractBlock` | `.strength(BLOCK_HARDNESS, RESISTANCE)` | column=full_pillar/pillar_base/pillar_capital/pillar_column | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:blocktiledpaperwall` | `PaperWallBlock` → `AbstractBlockPane` | `.strength(BLOCK_HARDNESS, RESISTANCE)` | north=false/true, south=false/true, west=false/true, east=false/true | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:blockypillar` | `PillarBlock` → `AbstractBlock` | `.strength(BLOCK_HARDNESS, RESISTANCE)` | column=full_pillar/pillar_base/pillar_capital/pillar_column | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:blue_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:blue_cobblestone_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:blue_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:brown_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:brown_bricks` | `BrickBlock` → `AbstractBlock` | `.sound(SoundType.STONE); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:brown_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:brown_stone_bricks` | `BrickBlock` → `AbstractBlock` | `.sound(SoundType.STONE); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:cactus_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:center_light` | `FramedLightBlock` → `AbstractBlock` | `.lightLevel(state -> 15); .noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:cobblestone_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:cream_bricks` | `BrickBlock` → `AbstractBlock` | `.sound(SoundType.STONE); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:cream_stone_bricks` | `BrickBlock` → `AbstractBlock` | `.sound(SoundType.STONE); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:crossed_light` | `FramedLightBlock` → `AbstractBlock` | `.lightLevel(state -> 15); .noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:cyan_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:cyan_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:dark_brick` | `AllBrickBlock` → `AbstractBlock` | `.strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:dark_brick_stair` | `AllBrickStairBlock` → `AbstractBlockStairs` | `.sound(SoundType.STONE); .strength(BLOCK_HARDNESS, RESISTANCE)` | facing=east/north/south/west, half=bottom/top, shape=inner_left/inner_right/outer_left/outer_right/straight | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:double_crossed` | `TimberFrameBlock` → `AbstractBlock` | `.noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | facing=down/east/north/south/up/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:down_gated` | `TimberFrameBlock` → `AbstractBlock` | `.noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | facing=down/east/north/south/up/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:dynamic_timberframe` | `DynamicTimberFrameBlock` → `AbstractBlock` | `.noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:fancy_door` | `FancyDoorBlock` → `AbstractBlockDoor` | `.noOcclusion(); .strength(3.0F)` | facing=east/north/south/west, half=lower/upper, hinge=left/right, open=false/true, type=creeper/full | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:fancy_light` | `FramedLightBlock` → `AbstractBlock` | `.lightLevel(state -> 15); .noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:fancy_trapdoors` | `FancyTrapdoorBlock` → `AbstractBlockTrapdoor` | `.noOcclusion(); .strength(3.0F)` | type=creeper/full, facing=east/north/south/west, half=bottom/top, open=false/true | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:four_light` | `FramedLightBlock` → `AbstractBlock` | `.lightLevel(state -> 15); .noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:framed` | `TimberFrameBlock` → `AbstractBlock` | `.noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | facing=down/east/north/south/up/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:framed_light` | `FramedLightBlock` → `AbstractBlock` | `.lightLevel(state -> 15); .noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:gray_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:gray_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:green_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:green_cactus_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:green_cobblestone_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:green_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:horizontal_light` | `FramedLightBlock` → `AbstractBlock` | `.lightLevel(state -> 15); .noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:horizontal_plain` | `TimberFrameBlock` → `AbstractBlock` | `.noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | facing=down/east/north/south/up/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:light_blue_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:light_blue_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:light_brick` | `AllBrickBlock` → `AbstractBlock` | `.strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:light_brick_stair` | `AllBrickStairBlock` → `AbstractBlockStairs` | `.sound(SoundType.STONE); .strength(BLOCK_HARDNESS, RESISTANCE)` | facing=east/north/south/west, half=bottom/top, shape=inner_left/inner_right/outer_left/outer_right/straight | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:light_gray_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:light_gray_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:lime_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:lime_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:magenta_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:magenta_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:mossy_cobblestone_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:one_crossed_lr` | `TimberFrameBlock` → `AbstractBlock` | `.noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | facing=down/east/north/south/up/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:one_crossed_rl` | `TimberFrameBlock` → `AbstractBlock` | `.noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | facing=down/east/north/south/up/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:orange_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:orange_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:panel` | `PanelBlock` → `AbstractPanelBlockTrapdoor` | `.noOcclusion(); .strength(3.0F)` | type=boss/coffer/full/horizontal_bars/horizontally_squiggly_striped/horizontally_striped/moulding/port_manteau/porthole/roundel/slot/vertical_bars/vertically_squiggly_striped/vertically_striped/waffle, facing=east/north/south/west, half=bottom/top, open=false/true | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:paper_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:pink_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:pink_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:plain` | `TimberFrameBlock` → `AbstractBlock` | `.noOcclusion(); .strength(BLOCK_HARDNESS, RESISTANCE)` | facing=down/east/north/south/up/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:post` | `PostBlock` → `AbstractPostBlock` | `.strength(3.0F)` | type=double/heavy/pinched/plain/quad/turned, conditional=false/true, facing=down/east/north/south/up/west | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:purple_brick_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:purple_cobblestone_extra` | `ExtraBlock` → `AbstractBlock` | `.sound(type.getSoundType(); .strength(BLOCK_HARDNESS, RESISTANCE)` | нет условий | Автоизвлечение; сверка не завершена |
| block `domum_ornamentum:purple_floating_carpet` | `FloatingCarpetBlock` → `AbstractBlock` | `.sound(SoundType.WOOL); .strength(0.1F)` | нет условий | Автоизвлечение; сверка не завершена |

Показано 70 из 213 записей; дальнейшая проверка обязательна.
