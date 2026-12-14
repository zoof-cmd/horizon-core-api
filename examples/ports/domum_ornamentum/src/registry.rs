//! Registrations derived from decl.tsv. Templates approximate Java behaviour.

const BLOCKS: &[(&str, &str, bool)] = &[
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("domum_ornamentum:architectscutter", "minecraft:stone", true),
    ("domum_ornamentum:beige_bricks", "minecraft:stone", true),
    (
        "domum_ornamentum:beige_stone_bricks",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:black_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:black_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:blockbarreldeco_onside",
        "minecraft:stone",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:blockbarreldeco_standing",
        "minecraft:stone",
        true,
    ),
    // Java blockstate: east, north, south, west; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:blockpaperwall",
        "minecraft:glass_pane",
        true,
    ),
    // Java blockstate: column; verify template inheritance and placement behaviour.
    ("domum_ornamentum:blockpillar", "minecraft:stone", true),
    // Java blockstate: east, north, south, west; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:blocktiledpaperwall",
        "minecraft:glass_pane",
        true,
    ),
    // Java blockstate: column; verify template inheritance and placement behaviour.
    ("domum_ornamentum:blockypillar", "minecraft:stone", true),
    ("domum_ornamentum:blue_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:blue_cobblestone_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:blue_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    ("domum_ornamentum:brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:brown_brick_extra",
        "minecraft:stone",
        true,
    ),
    ("domum_ornamentum:brown_bricks", "minecraft:stone", true),
    (
        "domum_ornamentum:brown_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    (
        "domum_ornamentum:brown_stone_bricks",
        "minecraft:stone",
        true,
    ),
    ("domum_ornamentum:cactus_extra", "minecraft:stone", true),
    ("domum_ornamentum:center_light", "minecraft:stone", true),
    (
        "domum_ornamentum:cobblestone_extra",
        "minecraft:stone",
        true,
    ),
    ("domum_ornamentum:cream_bricks", "minecraft:stone", true),
    (
        "domum_ornamentum:cream_stone_bricks",
        "minecraft:stone",
        true,
    ),
    ("domum_ornamentum:crossed_light", "minecraft:stone", true),
    ("domum_ornamentum:cyan_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:cyan_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    ("domum_ornamentum:dark_brick", "minecraft:stone", true),
    // Java blockstate: facing, half, shape; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:dark_brick_stair",
        "minecraft:oak_stairs",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("domum_ornamentum:double_crossed", "minecraft:stone", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("domum_ornamentum:down_gated", "minecraft:stone", true),
    (
        "domum_ornamentum:dynamic_timberframe",
        "minecraft:stone",
        true,
    ),
    // Java blockstate: facing, half, hinge, open, type; verify template inheritance and placement behaviour.
    ("domum_ornamentum:fancy_door", "minecraft:oak_door", true),
    ("domum_ornamentum:fancy_light", "minecraft:stone", true),
    // Java blockstate: facing, half, open, type; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:fancy_trapdoors",
        "minecraft:oak_trapdoor",
        true,
    ),
    ("domum_ornamentum:four_light", "minecraft:stone", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("domum_ornamentum:framed", "minecraft:stone", true),
    ("domum_ornamentum:framed_light", "minecraft:stone", true),
    ("domum_ornamentum:gray_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:gray_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    (
        "domum_ornamentum:green_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:green_cactus_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:green_cobblestone_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:green_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    ("domum_ornamentum:horizontal_light", "minecraft:stone", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("domum_ornamentum:horizontal_plain", "minecraft:stone", true),
    (
        "domum_ornamentum:light_blue_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:light_blue_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    ("domum_ornamentum:light_brick", "minecraft:stone", true),
    // Java blockstate: facing, half, shape; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:light_brick_stair",
        "minecraft:oak_stairs",
        true,
    ),
    (
        "domum_ornamentum:light_gray_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:light_gray_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    ("domum_ornamentum:lime_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:lime_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    (
        "domum_ornamentum:magenta_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:magenta_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    (
        "domum_ornamentum:mossy_cobblestone_extra",
        "minecraft:stone",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("domum_ornamentum:one_crossed_lr", "minecraft:stone", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("domum_ornamentum:one_crossed_rl", "minecraft:stone", true),
    (
        "domum_ornamentum:orange_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:orange_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    // Java blockstate: facing, half, open, type; verify template inheritance and placement behaviour.
    ("domum_ornamentum:panel", "minecraft:oak_trapdoor", true),
    ("domum_ornamentum:paper_extra", "minecraft:stone", true),
    ("domum_ornamentum:pink_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:pink_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("domum_ornamentum:plain", "minecraft:stone", true),
    // Java blockstate: conditional, facing, type; verify template inheritance and placement behaviour.
    ("domum_ornamentum:post", "minecraft:stone", true),
    (
        "domum_ornamentum:purple_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:purple_cobblestone_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:purple_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    ("domum_ornamentum:red_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:red_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    ("domum_ornamentum:roan_bricks", "minecraft:stone", true),
    (
        "domum_ornamentum:roan_stone_bricks",
        "minecraft:stone",
        true,
    ),
    ("domum_ornamentum:sand_bricks", "minecraft:stone", true),
    (
        "domum_ornamentum:sand_stone_bricks",
        "minecraft:stone",
        true,
    ),
    // Java blockstate: facing, half, shape; verify template inheritance and placement behaviour.
    ("domum_ornamentum:shingle", "minecraft:oak_stairs", true),
    // Java blockstate: facing, half, shape; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:shingle_flat",
        "minecraft:oak_stairs",
        true,
    ),
    // Java blockstate: facing, half, shape; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:shingle_flat_lower",
        "minecraft:oak_stairs",
        true,
    ),
    // Java blockstate: facing, shape; verify template inheritance and placement behaviour.
    ("domum_ornamentum:shingle_slab", "minecraft:oak_slab", true),
    // Java blockstate: facing, half, shape; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:shingle_steep",
        "minecraft:oak_stairs",
        true,
    ),
    // Java blockstate: facing, half, shape; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:shingle_steep_lower",
        "minecraft:oak_stairs",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("domum_ornamentum:side_framed", "minecraft:stone", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:side_framed_horizontal",
        "minecraft:stone",
        true,
    ),
    // Java blockstate: column; verify template inheritance and placement behaviour.
    ("domum_ornamentum:squarepillar", "minecraft:stone", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("domum_ornamentum:up_gated", "minecraft:stone", true),
    // Java blockstate: facing, half, hinge, open, type; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:vanilla_doors_compat",
        "minecraft:oak_door",
        true,
    ),
    // Java blockstate: east, north, south, west; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:vanilla_fence_compat",
        "minecraft:oak_fence",
        true,
    ),
    // Java blockstate: facing, in_wall, open; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:vanilla_fence_gate_compat",
        "minecraft:oak_fence_gate",
        true,
    ),
    // Java blockstate: type; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:vanilla_slab_compat",
        "minecraft:oak_slab",
        true,
    ),
    // Java blockstate: facing, half, shape; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:vanilla_stairs_compat",
        "minecraft:oak_stairs",
        true,
    ),
    // Java blockstate: facing, half, open, type; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:vanilla_trapdoors_compat",
        "minecraft:oak_trapdoor",
        true,
    ),
    // Java blockstate: east, north, south, up, west; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:vanilla_wall_compat",
        "minecraft:cobblestone_wall",
        true,
    ),
    ("domum_ornamentum:vertical_light", "minecraft:stone", true),
    ("domum_ornamentum:wheat_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:white_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:white_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
    (
        "domum_ornamentum:white_paper_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:yellow_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:yellow_floating_carpet",
        "minecraft:white_carpet",
        true,
    ),
];

const ITEMS: &[(&str, &str)] = &[];

pub(crate) fn blocks(event: &mut mod_api::BlocksEvent<'_>) {
    for &(id, template, has_item) in BLOCKS {
        let mut block = mod_api::Block::new(id, template).with_item(has_item);
        // Properties.of() starts with SoundType.STONE unless the constructor changes it.
        block.properties.sounds = Some("minecraft:stone".into());
        // BlockBehaviour.Properties from the corresponding Java block constructors.
        match id {
            // ArchitectsCutterBlock
            "domum_ornamentum:architectscutter" => {
                block.properties.hardness = Some(3.5);
                block.properties.explosion_resistance = Some(3.5);
                block.properties.requires_tool = Some(true);
                block.properties.sounds = Some("minecraft:stone".into());
                let shape = mod_api::BlockShapes {
                    properties: Vec::new(),
                    values: Default::default(),
                    default: Some(vec![[0.000625, 0.000625, 0.000625, 0.999375, 0.61875, 0.999375]]),
                };
                block.shapes = Some(shape.clone());
                block.collision_shapes = Some(shape);
            }
            // BarrelBlock
            "domum_ornamentum:blockbarreldeco_onside"
            | "domum_ornamentum:blockbarreldeco_standing" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.sounds = Some("minecraft:oak_planks".into());
                let shape = mod_api::BlockShapes {
                    properties: Vec::new(),
                    values: Default::default(),
                    default: Some(vec![[0.0, 0.0, 0.0, 0.9375, 0.9375, 0.9375]]),
                };
                block.shapes = Some(shape.clone());
                block.collision_shapes = Some(shape);
                // TODO(Port): BarrelBlock's waterlogged fluid and placement behaviour.
                block.state_properties.insert("waterlogged".into(), mod_api::BlockStateProperty::Boolean);
                block.default_state.insert("waterlogged".into(), "false".into());
                block.default_state.insert("facing".into(), "north".into());
            }
            // BrickBlock
            "domum_ornamentum:beige_bricks"
            | "domum_ornamentum:beige_stone_bricks"
            | "domum_ornamentum:brown_bricks"
            | "domum_ornamentum:brown_stone_bricks"
            | "domum_ornamentum:cream_bricks"
            | "domum_ornamentum:cream_stone_bricks"
            | "domum_ornamentum:roan_bricks"
            | "domum_ornamentum:roan_stone_bricks"
            | "domum_ornamentum:sand_bricks"
            | "domum_ornamentum:sand_stone_bricks" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.sounds = Some("minecraft:stone".into());
            }
            // AllBrickStairBlock
            "domum_ornamentum:dark_brick_stair" | "domum_ornamentum:light_brick_stair" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.sounds = Some("minecraft:stone".into());
            }
            // AllBrickBlock
            "domum_ornamentum:dark_brick" | "domum_ornamentum:light_brick" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
            }
            // ExtraBlock
            "domum_ornamentum:black_brick_extra"
            | "domum_ornamentum:blue_brick_extra"
            | "domum_ornamentum:blue_cobblestone_extra"
            | "domum_ornamentum:brick_extra"
            | "domum_ornamentum:brown_brick_extra"
            | "domum_ornamentum:cactus_extra"
            | "domum_ornamentum:cobblestone_extra"
            | "domum_ornamentum:cyan_brick_extra"
            | "domum_ornamentum:gray_brick_extra"
            | "domum_ornamentum:green_brick_extra"
            | "domum_ornamentum:green_cactus_extra"
            | "domum_ornamentum:green_cobblestone_extra"
            | "domum_ornamentum:light_blue_brick_extra"
            | "domum_ornamentum:light_gray_brick_extra"
            | "domum_ornamentum:lime_brick_extra"
            | "domum_ornamentum:magenta_brick_extra"
            | "domum_ornamentum:mossy_cobblestone_extra"
            | "domum_ornamentum:orange_brick_extra"
            | "domum_ornamentum:paper_extra"
            | "domum_ornamentum:pink_brick_extra"
            | "domum_ornamentum:purple_brick_extra"
            | "domum_ornamentum:purple_cobblestone_extra"
            | "domum_ornamentum:red_brick_extra"
            | "domum_ornamentum:wheat_extra"
            | "domum_ornamentum:white_brick_extra"
            | "domum_ornamentum:white_paper_extra"
            | "domum_ornamentum:yellow_brick_extra" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
            }
            // PillarBlock
            "domum_ornamentum:blockpillar"
            | "domum_ornamentum:blockypillar"
            | "domum_ornamentum:squarepillar" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                block.shapes = Some(mod_api::BlockShapes {
                    properties: Vec::new(),
                    values: Default::default(),
                    default: Some(vec![[0.25, 0.0, 0.25, 0.75, 1.0, 0.75]]),
                });
                block.collision_shapes = Some(mod_api::BlockShapes {
                    properties: Vec::new(),
                    values: Default::default(),
                    default: Some(vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]),
                });
                block.default_state.insert("column".into(), "full_pillar".into());
            }
            // PaperWallBlock
            "domum_ornamentum:blockpaperwall" | "domum_ornamentum:blocktiledpaperwall" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
            }
            // ShingleSlabBlock
            "domum_ornamentum:shingle_slab" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
            }
            // ShingleBlock
            "domum_ornamentum:shingle"
            | "domum_ornamentum:shingle_flat"
            | "domum_ornamentum:shingle_flat_lower"
            | "domum_ornamentum:shingle_steep"
            | "domum_ornamentum:shingle_steep_lower" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.occludes = Some(false);
            }
            // TimberFrameBlock
            "domum_ornamentum:double_crossed"
            | "domum_ornamentum:down_gated"
            | "domum_ornamentum:framed"
            | "domum_ornamentum:horizontal_plain"
            | "domum_ornamentum:one_crossed_lr"
            | "domum_ornamentum:one_crossed_rl"
            | "domum_ornamentum:plain"
            | "domum_ornamentum:side_framed"
            | "domum_ornamentum:side_framed_horizontal"
            | "domum_ornamentum:up_gated" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.occludes = Some(false);
                block.properties.push_reaction = Some(mod_api::PushReaction::Push);
            }
            // DynamicTimberFrameBlock
            "domum_ornamentum:dynamic_timberframe" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.occludes = Some(false);
                block.properties.push_reaction = Some(mod_api::PushReaction::Push);
            }
            // FramedLightBlock
            "domum_ornamentum:center_light"
            | "domum_ornamentum:crossed_light"
            | "domum_ornamentum:fancy_light"
            | "domum_ornamentum:four_light"
            | "domum_ornamentum:framed_light"
            | "domum_ornamentum:horizontal_light"
            | "domum_ornamentum:vertical_light" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.occludes = Some(false);
                block.properties.push_reaction = Some(mod_api::PushReaction::Push);
                block.properties.light = Some(15);
            }
            // FloatingCarpetBlock
            "domum_ornamentum:black_floating_carpet"
            | "domum_ornamentum:blue_floating_carpet"
            | "domum_ornamentum:brown_floating_carpet"
            | "domum_ornamentum:cyan_floating_carpet"
            | "domum_ornamentum:gray_floating_carpet"
            | "domum_ornamentum:green_floating_carpet"
            | "domum_ornamentum:light_blue_floating_carpet"
            | "domum_ornamentum:light_gray_floating_carpet"
            | "domum_ornamentum:lime_floating_carpet"
            | "domum_ornamentum:magenta_floating_carpet"
            | "domum_ornamentum:orange_floating_carpet"
            | "domum_ornamentum:pink_floating_carpet"
            | "domum_ornamentum:purple_floating_carpet"
            | "domum_ornamentum:red_floating_carpet"
            | "domum_ornamentum:white_floating_carpet"
            | "domum_ornamentum:yellow_floating_carpet" => {
                block.properties.hardness = Some(0.1);
                block.properties.explosion_resistance = Some(0.1);
                block.properties.sounds = Some("minecraft:white_wool".into());
            }
            // PanelBlock
            "domum_ornamentum:panel" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(3.0);
                block.properties.occludes = Some(false);
            }
            // PostBlock
            "domum_ornamentum:post" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(3.0);
            }
            // DoorBlock
            "domum_ornamentum:vanilla_doors_compat" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(3.0);
                block.properties.occludes = Some(false);
            }
            // TrapdoorBlock
            "domum_ornamentum:vanilla_trapdoors_compat" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(3.0);
                block.properties.occludes = Some(false);
            }
            // FancyDoorBlock
            "domum_ornamentum:fancy_door" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(3.0);
                block.properties.occludes = Some(false);
            }
            // FancyTrapdoorBlock
            "domum_ornamentum:fancy_trapdoors" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(3.0);
                block.properties.occludes = Some(false);
            }
            // FenceBlock
            "domum_ornamentum:vanilla_fence_compat" => {
                block.properties.hardness = Some(2.0);
                block.properties.explosion_resistance = Some(3.0);
            }
            // FenceGateBlock
            "domum_ornamentum:vanilla_fence_gate_compat" => {
                block.properties.hardness = Some(2.0);
                block.properties.explosion_resistance = Some(3.0);
            }
            // SlabBlock
            "domum_ornamentum:vanilla_slab_compat" => {
                block.properties.hardness = Some(2.0);
                block.properties.explosion_resistance = Some(3.0);
                block.properties.occludes = Some(false);
            }
            // StairBlock
            "domum_ornamentum:vanilla_stairs_compat" => {
                block.properties.hardness = Some(2.0);
                block.properties.explosion_resistance = Some(3.0);
                block.properties.occludes = Some(false);
            }
            // WallBlock
            "domum_ornamentum:vanilla_wall_compat" => {
                block.properties.hardness = Some(2.0);
                block.properties.explosion_resistance = Some(3.0);
            }
            _ => {}
        }
        // ExtraBlockType supplies a sound per material.
        match id {
            "domum_ornamentum:cactus_extra" | "domum_ornamentum:green_cactus_extra" => {
                block.properties.sounds = Some("minecraft:oak_planks".into())
            }
            "domum_ornamentum:paper_extra" | "domum_ornamentum:white_paper_extra" => {
                block.properties.sounds = Some("minecraft:white_wool".into())
            }
            "domum_ornamentum:wheat_extra" => {
                block.properties.sounds = Some("minecraft:grass_block".into())
            }
            _ => {}
        }
        if id == "domum_ornamentum:white_paper_extra" {
            block.collision_shapes = Some(mod_api::BlockShapes {
                properties: Vec::new(),
                values: Default::default(),
                default: Some(Vec::new()),
            });
            block.properties.occludes = Some(false);
        }
        // TODO(Library): isRedstoneConductor/isValidSpawn and forceSolidOff are absent from
        // crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties
        // and crates/horizon-gameplay/src/api_values/content_declarations.rs::TryIntoEngine::try_into_engine.
        match id {
            "domum_ornamentum:architectscutter" => {
                block.default_state.insert("facing".into(), "north".into());
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
                    },
                );
            }
            "domum_ornamentum:blockbarreldeco_onside" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
                    },
                );
            }
            "domum_ornamentum:blockbarreldeco_standing" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
                    },
                );
            }
            "domum_ornamentum:blockpillar" => {
                block.state_properties.insert(
                    "column".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "full_pillar".into(),
                            "pillar_base".into(),
                            "pillar_capital".into(),
                            "pillar_column".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:blockypillar" => {
                block.state_properties.insert(
                    "column".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "full_pillar".into(),
                            "pillar_base".into(),
                            "pillar_capital".into(),
                            "pillar_column".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:double_crossed" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:down_gated" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:framed" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:horizontal_plain" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:one_crossed_lr" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:one_crossed_rl" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:plain" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:post" => {
                block
                    .state_properties
                    .insert("conditional".into(), mod_api::BlockStateProperty::Boolean);
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
                block.state_properties.insert(
                    "type".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "double".into(),
                            "heavy".into(),
                            "pinched".into(),
                            "plain".into(),
                            "quad".into(),
                            "turned".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:side_framed" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:side_framed_horizontal" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:squarepillar" => {
                block.state_properties.insert(
                    "column".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "full_pillar".into(),
                            "pillar_base".into(),
                            "pillar_capital".into(),
                            "pillar_column".into(),
                        ],
                    },
                );
            }
            "domum_ornamentum:up_gated" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "down".into(),
                            "east".into(),
                            "north".into(),
                            "south".into(),
                            "up".into(),
                            "west".into(),
                        ],
                    },
                );
            }
            _ => {}
        }
        // TODO(Fork): variants only expose rendered values; compare Java state definitions
        // and inherited template properties before implementing all states and placement.
        event.blocks.push(block);
    }
}

pub(crate) fn items(event: &mut mod_api::ItemsEvent<'_>) {
    for &(id, template) in ITEMS {
        let item = mod_api::Item::new(id, template);
        event.items.push(item);
    }
}
