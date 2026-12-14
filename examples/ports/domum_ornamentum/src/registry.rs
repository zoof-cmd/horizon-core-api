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
        "minecraft:cobblestone_wall",
        true,
    ),
    // Java blockstate: column; verify template inheritance and placement behaviour.
    ("domum_ornamentum:blockpillar", "minecraft:stone", true),
    // Java blockstate: east, north, south, west; verify template inheritance and placement behaviour.
    (
        "domum_ornamentum:blocktiledpaperwall",
        "minecraft:cobblestone_wall",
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
        match id {
            "domum_ornamentum:architectscutter" => {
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
