# Сверка Domum Ornamentum и Structurize — регистрация завершена

Регистрация охватывает шаблон, прочность, звук, свет, occlusion, состояния и формы; поведение учитывается отдельно. Закрыты 213/213 записей: 188 «перенесено», 25 `TODO(Library)`.

Материально-текстурируемые блоки DO получают материал из `MateriallyTexturedBlockEntity`: например, `PaperWallBlock.setPlacedBy` переносит `textureData` из предмета. Обычный статический шаблон не воспроизводит выбор текстур, динамические прочность и звук, перенос данных в предмет и обратно; это остаётся в колонке «Поведение». `TODO(Library)` отмечает только отсутствующие декларативные свойства и формы, проверенные по `crates/horizon-mod-vocab/src/content/content_declarations.rs`.

| Запись | Регистрация | Поведение |
| --- | --- | --- |
| block `domum_ornamentum:architectscutter` | перенесено | TODO(Port) ArchitectsCutterBlock |
| block `domum_ornamentum:beige_bricks` | перенесено | TODO(Port) BrickBlock |
| block `domum_ornamentum:beige_stone_bricks` | перенесено | TODO(Port) BrickBlock |
| block `domum_ornamentum:black_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:black_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:blockbarreldeco_onside` | перенесено | TODO(Port) BarrelBlock |
| block `domum_ornamentum:blockbarreldeco_standing` | перенесено | TODO(Port) BarrelBlock |
| block `domum_ornamentum:blockpaperwall` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor) | TODO(Port) PaperWallBlock |
| block `domum_ornamentum:blockpillar` | перенесено | TODO(Port) PillarBlock |
| block `domum_ornamentum:blocktiledpaperwall` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor) | TODO(Port) PaperWallBlock |
| block `domum_ornamentum:blockypillar` | перенесено | TODO(Port) PillarBlock |
| block `domum_ornamentum:blue_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:blue_cobblestone_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:blue_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:brown_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:brown_bricks` | перенесено | TODO(Port) BrickBlock |
| block `domum_ornamentum:brown_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:brown_stone_bricks` | перенесено | TODO(Port) BrickBlock |
| block `domum_ornamentum:cactus_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:center_light` | перенесено | TODO(Port) FramedLightBlock |
| block `domum_ornamentum:cobblestone_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:cream_bricks` | перенесено | TODO(Port) BrickBlock |
| block `domum_ornamentum:cream_stone_bricks` | перенесено | TODO(Port) BrickBlock |
| block `domum_ornamentum:crossed_light` | перенесено | TODO(Port) FramedLightBlock |
| block `domum_ornamentum:cyan_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:cyan_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:dark_brick` | перенесено | TODO(Port) AllBrickBlock |
| block `domum_ornamentum:dark_brick_stair` | перенесено | TODO(Port) AllBrickStairBlock |
| block `domum_ornamentum:double_crossed` | перенесено | TODO(Port) TimberFrameBlock |
| block `domum_ornamentum:down_gated` | перенесено | TODO(Port) TimberFrameBlock |
| block `domum_ornamentum:dynamic_timberframe` | перенесено | TODO(Port) DynamicTimberFrameBlock |
| block `domum_ornamentum:fancy_door` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isValidSpawn) | TODO(Port) FancyDoorBlock |
| block `domum_ornamentum:fancy_light` | перенесено | TODO(Port) FramedLightBlock |
| block `domum_ornamentum:fancy_trapdoors` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isValidSpawn) | TODO(Port) FancyTrapdoorBlock |
| block `domum_ornamentum:four_light` | перенесено | TODO(Port) FramedLightBlock |
| block `domum_ornamentum:framed` | перенесено | TODO(Port) TimberFrameBlock |
| block `domum_ornamentum:framed_light` | перенесено | TODO(Port) FramedLightBlock |
| block `domum_ornamentum:gray_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:gray_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:green_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:green_cactus_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:green_cobblestone_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:green_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:horizontal_light` | перенесено | TODO(Port) FramedLightBlock |
| block `domum_ornamentum:horizontal_plain` | перенесено | TODO(Port) TimberFrameBlock |
| block `domum_ornamentum:light_blue_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:light_blue_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:light_brick` | перенесено | TODO(Port) AllBrickBlock |
| block `domum_ornamentum:light_brick_stair` | перенесено | TODO(Port) AllBrickStairBlock |
| block `domum_ornamentum:light_gray_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:light_gray_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:lime_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:lime_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:magenta_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:magenta_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:mossy_cobblestone_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:one_crossed_lr` | перенесено | TODO(Port) TimberFrameBlock |
| block `domum_ornamentum:one_crossed_rl` | перенесено | TODO(Port) TimberFrameBlock |
| block `domum_ornamentum:orange_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:orange_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:panel` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isValidSpawn) | TODO(Port) PanelBlock |
| block `domum_ornamentum:paper_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:pink_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:pink_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:plain` | перенесено | TODO(Port) TimberFrameBlock |
| block `domum_ornamentum:post` | перенесено | TODO(Port) PostBlock |
| block `domum_ornamentum:purple_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:purple_cobblestone_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:purple_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:red_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:red_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:roan_bricks` | перенесено | TODO(Port) BrickBlock |
| block `domum_ornamentum:roan_stone_bricks` | перенесено | TODO(Port) BrickBlock |
| block `domum_ornamentum:sand_bricks` | перенесено | TODO(Port) BrickBlock |
| block `domum_ornamentum:sand_stone_bricks` | перенесено | TODO(Port) BrickBlock |
| block `domum_ornamentum:shingle` | перенесено | TODO(Port) ShingleBlock |
| block `domum_ornamentum:shingle_flat` | перенесено | TODO(Port) ShingleBlock |
| block `domum_ornamentum:shingle_flat_lower` | перенесено | TODO(Port) ShingleBlock |
| block `domum_ornamentum:shingle_slab` | перенесено | TODO(Port) ShingleSlabBlock |
| block `domum_ornamentum:shingle_steep` | перенесено | TODO(Port) ShingleBlock |
| block `domum_ornamentum:shingle_steep_lower` | перенесено | TODO(Port) ShingleBlock |
| block `domum_ornamentum:side_framed` | перенесено | TODO(Port) TimberFrameBlock |
| block `domum_ornamentum:side_framed_horizontal` | перенесено | TODO(Port) TimberFrameBlock |
| block `domum_ornamentum:squarepillar` | перенесено | TODO(Port) PillarBlock |
| block `domum_ornamentum:up_gated` | перенесено | TODO(Port) TimberFrameBlock |
| block `domum_ornamentum:vanilla_doors_compat` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isValidSpawn) | TODO(Port) DoorBlock |
| block `domum_ornamentum:vanilla_fence_compat` | перенесено | TODO(Port) FenceBlock |
| block `domum_ornamentum:vanilla_fence_gate_compat` | перенесено | TODO(Port) FenceGateBlock |
| block `domum_ornamentum:vanilla_slab_compat` | перенесено | TODO(Port) SlabBlock |
| block `domum_ornamentum:vanilla_stairs_compat` | перенесено | TODO(Port) StairBlock |
| block `domum_ornamentum:vanilla_trapdoors_compat` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isValidSpawn) | TODO(Port) TrapdoorBlock |
| block `domum_ornamentum:vanilla_wall_compat` | перенесено | TODO(Port) WallBlock |
| block `domum_ornamentum:vertical_light` | перенесено | TODO(Port) FramedLightBlock |
| block `domum_ornamentum:wheat_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:white_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:white_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| block `domum_ornamentum:white_paper_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:yellow_brick_extra` | перенесено | TODO(Port) ExtraBlock |
| block `domum_ornamentum:yellow_floating_carpet` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties (isRedstoneConductor, forceSolidOff) | TODO(Port) FloatingCarpetBlock |
| blockitem `domum_ornamentum:architectscutter` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:beige_bricks` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:beige_stone_bricks` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:black_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:black_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:blockbarreldeco_onside` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:blockbarreldeco_standing` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:blockpaperwall` | перенесено | TODO(Port) block item / PaperwallBlockItem |
| blockitem `domum_ornamentum:blockpillar` | перенесено | TODO(Port) block item / PillarBlockItem |
| blockitem `domum_ornamentum:blocktiledpaperwall` | перенесено | TODO(Port) block item / PaperwallBlockItem |
| blockitem `domum_ornamentum:blockypillar` | перенесено | TODO(Port) block item / PillarBlockItem |
| blockitem `domum_ornamentum:blue_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:blue_cobblestone_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:blue_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:brown_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:brown_bricks` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:brown_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:brown_stone_bricks` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:cactus_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:center_light` | перенесено | TODO(Port) block item / FramedLightBlockItem |
| blockitem `domum_ornamentum:cobblestone_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:cream_bricks` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:cream_stone_bricks` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:crossed_light` | перенесено | TODO(Port) block item / FramedLightBlockItem |
| blockitem `domum_ornamentum:cyan_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:cyan_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:dark_brick` | перенесено | TODO(Port) block item / AllBrickBlockItem |
| blockitem `domum_ornamentum:dark_brick_stair` | перенесено | TODO(Port) block item / AllBrickStairBlockItem |
| blockitem `domum_ornamentum:double_crossed` | перенесено | TODO(Port) block item / TimberFrameBlockItem |
| blockitem `domum_ornamentum:down_gated` | перенесено | TODO(Port) block item / TimberFrameBlockItem |
| blockitem `domum_ornamentum:dynamic_timberframe` | перенесено | TODO(Port) block item / DynamicTimberFrameBlockItem |
| blockitem `domum_ornamentum:fancy_door` | перенесено | TODO(Port) block item / FancyDoorBlockItem |
| blockitem `domum_ornamentum:fancy_light` | перенесено | TODO(Port) block item / FramedLightBlockItem |
| blockitem `domum_ornamentum:fancy_trapdoors` | перенесено | TODO(Port) block item / FancyTrapdoorBlockItem |
| blockitem `domum_ornamentum:four_light` | перенесено | TODO(Port) block item / FramedLightBlockItem |
| blockitem `domum_ornamentum:framed` | перенесено | TODO(Port) block item / TimberFrameBlockItem |
| blockitem `domum_ornamentum:framed_light` | перенесено | TODO(Port) block item / FramedLightBlockItem |
| blockitem `domum_ornamentum:gray_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:gray_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:green_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:green_cactus_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:green_cobblestone_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:green_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:horizontal_light` | перенесено | TODO(Port) block item / FramedLightBlockItem |
| blockitem `domum_ornamentum:horizontal_plain` | перенесено | TODO(Port) block item / TimberFrameBlockItem |
| blockitem `domum_ornamentum:light_blue_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:light_blue_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:light_brick` | перенесено | TODO(Port) block item / AllBrickBlockItem |
| blockitem `domum_ornamentum:light_brick_stair` | перенесено | TODO(Port) block item / AllBrickStairBlockItem |
| blockitem `domum_ornamentum:light_gray_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:light_gray_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:lime_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:lime_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:magenta_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:magenta_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:mossy_cobblestone_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:one_crossed_lr` | перенесено | TODO(Port) block item / TimberFrameBlockItem |
| blockitem `domum_ornamentum:one_crossed_rl` | перенесено | TODO(Port) block item / TimberFrameBlockItem |
| blockitem `domum_ornamentum:orange_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:orange_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:panel` | перенесено | TODO(Port) block item / PanelBlockItem |
| blockitem `domum_ornamentum:paper_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:pink_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:pink_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:plain` | перенесено | TODO(Port) block item / TimberFrameBlockItem |
| blockitem `domum_ornamentum:post` | перенесено | TODO(Port) block item / PostBlockItem |
| blockitem `domum_ornamentum:purple_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:purple_cobblestone_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:purple_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:red_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:red_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:roan_bricks` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:roan_stone_bricks` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:sand_bricks` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:sand_stone_bricks` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:shingle` | перенесено | TODO(Port) block item / ShingleBlockItem |
| blockitem `domum_ornamentum:shingle_flat` | перенесено | TODO(Port) block item / ShingleBlockItem |
| blockitem `domum_ornamentum:shingle_flat_lower` | перенесено | TODO(Port) block item / ShingleBlockItem |
| blockitem `domum_ornamentum:shingle_slab` | перенесено | TODO(Port) block item / ShingleSlabBlockItem |
| blockitem `domum_ornamentum:shingle_steep` | перенесено | TODO(Port) block item / ShingleBlockItem |
| blockitem `domum_ornamentum:shingle_steep_lower` | перенесено | TODO(Port) block item / ShingleBlockItem |
| blockitem `domum_ornamentum:side_framed` | перенесено | TODO(Port) block item / TimberFrameBlockItem |
| blockitem `domum_ornamentum:side_framed_horizontal` | перенесено | TODO(Port) block item / TimberFrameBlockItem |
| blockitem `domum_ornamentum:squarepillar` | перенесено | TODO(Port) block item / PillarBlockItem |
| blockitem `domum_ornamentum:up_gated` | перенесено | TODO(Port) block item / TimberFrameBlockItem |
| blockitem `domum_ornamentum:vanilla_doors_compat` | перенесено | TODO(Port) block item / DoorBlockItem |
| blockitem `domum_ornamentum:vanilla_fence_compat` | перенесено | TODO(Port) block item / FenceBlockItem |
| blockitem `domum_ornamentum:vanilla_fence_gate_compat` | перенесено | TODO(Port) block item / FenceGateBlockItem |
| blockitem `domum_ornamentum:vanilla_slab_compat` | перенесено | TODO(Port) block item / SlabBlockItem |
| blockitem `domum_ornamentum:vanilla_stairs_compat` | перенесено | TODO(Port) block item / StairsBlockItem |
| blockitem `domum_ornamentum:vanilla_trapdoors_compat` | перенесено | TODO(Port) block item / TrapdoorBlockItem |
| blockitem `domum_ornamentum:vanilla_wall_compat` | перенесено | TODO(Port) block item / WallBlockItem |
| blockitem `domum_ornamentum:vertical_light` | перенесено | TODO(Port) block item / FramedLightBlockItem |
| blockitem `domum_ornamentum:wheat_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:white_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:white_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `domum_ornamentum:white_paper_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:yellow_brick_extra` | перенесено | TODO(Port) block item / ExtraBlockItem |
| blockitem `domum_ornamentum:yellow_floating_carpet` | перенесено | TODO(Port) block item / BlockItem |
| block `structurize:blockfluidsubstitution` | перенесено | TODO(Port) BlockFluidSubstitution |
| block `structurize:blocksolidsubstitution` | перенесено | TODO(Port) BlockSolidSubstitution |
| block `structurize:blocksubstitution` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::Block (forceSolidOff, support shape, scan-tool collision) | TODO(Port) BlockSubstitution |
| block `structurize:blocktagsubstitution` | TODO(Library) crates/horizon-mod-vocab/src/content/content_declarations.rs::Block (forceSolidOff, support shape, scan-tool collision) | TODO(Port) BlockTagSubstitution |
| blockitem `structurize:blockfluidsubstitution` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `structurize:blocksolidsubstitution` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `structurize:blocksubstitution` | перенесено | TODO(Port) block item / BlockItem |
| blockitem `structurize:blocktagsubstitution` | перенесено | TODO(Port) block item / ItemTagSubstitution |
| item `structurize:caliper` | перенесено | TODO(Port) ItemCaliper |
| item `structurize:sceptergold` | перенесено | TODO(Port) ItemBuildTool |
| item `structurize:sceptersteel` | перенесено | TODO(Port) ItemScanTool |
| item `structurize:sceptertag` | перенесено | TODO(Port) ItemTagTool |
| item `structurize:shapetool` | перенесено | TODO(Port) ItemShapeTool |
