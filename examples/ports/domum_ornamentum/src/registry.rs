//! Registrations derived from decl.tsv. Dynamic material behaviour is ported separately.

const BLOCKS: &[(&str, &str, bool)] = &[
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
        "minecraft:black_wool",
        true,
    ),
    (
        "domum_ornamentum:blockbarreldeco_onside",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:blockbarreldeco_standing",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:blockpaperwall",
        "minecraft:glass_pane",
        true,
    ),
    ("domum_ornamentum:blockpillar", "minecraft:stone", true),
    (
        "domum_ornamentum:blocktiledpaperwall",
        "minecraft:glass_pane",
        true,
    ),
    ("domum_ornamentum:blockypillar", "minecraft:stone", true),
    ("domum_ornamentum:blue_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:blue_cobblestone_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:blue_floating_carpet",
        "minecraft:blue_wool",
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
        "minecraft:brown_wool",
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
        "minecraft:cyan_wool",
        true,
    ),
    ("domum_ornamentum:dark_brick", "minecraft:stone", true),
    (
        "domum_ornamentum:dark_brick_stair",
        "minecraft:oak_stairs",
        true,
    ),
    ("domum_ornamentum:double_crossed", "minecraft:stone", true),
    ("domum_ornamentum:down_gated", "minecraft:stone", true),
    (
        "domum_ornamentum:dynamic_timberframe",
        "minecraft:stone",
        true,
    ),
    ("domum_ornamentum:fancy_door", "minecraft:oak_door", true),
    ("domum_ornamentum:fancy_light", "minecraft:stone", true),
    (
        "domum_ornamentum:fancy_trapdoors",
        "minecraft:oak_trapdoor",
        true,
    ),
    ("domum_ornamentum:four_light", "minecraft:stone", true),
    ("domum_ornamentum:framed", "minecraft:stone", true),
    ("domum_ornamentum:framed_light", "minecraft:stone", true),
    ("domum_ornamentum:gray_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:gray_floating_carpet",
        "minecraft:gray_wool",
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
        "minecraft:green_wool",
        true,
    ),
    ("domum_ornamentum:horizontal_light", "minecraft:stone", true),
    ("domum_ornamentum:horizontal_plain", "minecraft:stone", true),
    (
        "domum_ornamentum:light_blue_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:light_blue_floating_carpet",
        "minecraft:light_blue_wool",
        true,
    ),
    ("domum_ornamentum:light_brick", "minecraft:stone", true),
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
        "minecraft:light_gray_wool",
        true,
    ),
    ("domum_ornamentum:lime_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:lime_floating_carpet",
        "minecraft:lime_wool",
        true,
    ),
    (
        "domum_ornamentum:magenta_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:magenta_floating_carpet",
        "minecraft:magenta_wool",
        true,
    ),
    (
        "domum_ornamentum:mossy_cobblestone_extra",
        "minecraft:stone",
        true,
    ),
    ("domum_ornamentum:one_crossed_lr", "minecraft:stone", true),
    ("domum_ornamentum:one_crossed_rl", "minecraft:stone", true),
    (
        "domum_ornamentum:orange_brick_extra",
        "minecraft:stone",
        true,
    ),
    (
        "domum_ornamentum:orange_floating_carpet",
        "minecraft:orange_wool",
        true,
    ),
    ("domum_ornamentum:panel", "minecraft:stone", true),
    ("domum_ornamentum:paper_extra", "minecraft:stone", true),
    ("domum_ornamentum:pink_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:pink_floating_carpet",
        "minecraft:pink_wool",
        true,
    ),
    ("domum_ornamentum:plain", "minecraft:stone", true),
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
        "minecraft:purple_wool",
        true,
    ),
    ("domum_ornamentum:red_brick_extra", "minecraft:stone", true),
    (
        "domum_ornamentum:red_floating_carpet",
        "minecraft:red_wool",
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
    ("domum_ornamentum:shingle", "minecraft:oak_stairs", true),
    (
        "domum_ornamentum:shingle_flat",
        "minecraft:oak_stairs",
        true,
    ),
    (
        "domum_ornamentum:shingle_flat_lower",
        "minecraft:oak_stairs",
        true,
    ),
    ("domum_ornamentum:shingle_slab", "minecraft:stone", true),
    (
        "domum_ornamentum:shingle_steep",
        "minecraft:oak_stairs",
        true,
    ),
    (
        "domum_ornamentum:shingle_steep_lower",
        "minecraft:oak_stairs",
        true,
    ),
    ("domum_ornamentum:side_framed", "minecraft:stone", true),
    (
        "domum_ornamentum:side_framed_horizontal",
        "minecraft:stone",
        true,
    ),
    ("domum_ornamentum:squarepillar", "minecraft:stone", true),
    ("domum_ornamentum:up_gated", "minecraft:stone", true),
    (
        "domum_ornamentum:vanilla_doors_compat",
        "minecraft:oak_door",
        true,
    ),
    (
        "domum_ornamentum:vanilla_fence_compat",
        "minecraft:oak_fence",
        true,
    ),
    (
        "domum_ornamentum:vanilla_fence_gate_compat",
        "minecraft:oak_fence_gate",
        true,
    ),
    (
        "domum_ornamentum:vanilla_slab_compat",
        "minecraft:oak_slab",
        true,
    ),
    (
        "domum_ornamentum:vanilla_stairs_compat",
        "minecraft:oak_stairs",
        true,
    ),
    (
        "domum_ornamentum:vanilla_trapdoors_compat",
        "minecraft:oak_trapdoor",
        true,
    ),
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
        "minecraft:white_wool",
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
        "minecraft:yellow_wool",
        true,
    ),
];

const ITEMS: &[(&str, &str)] = &[];
const HORIZONTAL: &[&str] = &["north", "south", "west", "east"];
const DIRECTIONS: &[&str] = &["down", "up", "north", "south", "west", "east"];
const POST_TYPES: &[&str] = &["plain", "heavy", "turned", "pinched", "double", "quad"];
const TRAPDOOR_TYPES: &[&str] = &[
    "boss",
    "coffer",
    "full",
    "horizontal_bars",
    "horizontally_squiggly_striped",
    "horizontally_striped",
    "moulding",
    "port_manteau",
    "porthole",
    "roundel",
    "slot",
    "vertical_bars",
    "vertically_squiggly_striped",
    "vertically_striped",
    "waffle",
];

const POST_Y: &[[f64; 6]] = &[[0.375, 0.0, 0.375, 0.625, 1.0, 0.625]];
const POST_Z: &[[f64; 6]] = &[[0.375, 0.375, 0.0, 0.625, 0.625, 1.0]];
const POST_X: &[[f64; 6]] = &[[0.0, 0.375, 0.375, 1.0, 0.625, 0.625]];
const POST_X_DOUBLE: &[[f64; 6]] = &[
    [0.0, 0.421875, 0.171875, 1.0, 0.578125, 0.328125],
    [0.0, 0.421875, 0.671875, 1.0, 0.578125, 0.828125],
];
const POST_Y_DOUBLE: &[[f64; 6]] = &[
    [0.171875, 0.0, 0.421875, 0.328125, 1.0, 0.578125],
    [0.671875, 0.0, 0.421875, 0.828125, 1.0, 0.578125],
];
const POST_Z_DOUBLE: &[[f64; 6]] = &[
    [0.171875, 0.421875, 0.0, 0.328125, 0.578125, 1.0],
    [0.671875, 0.421875, 0.0, 0.828125, 0.578125, 1.0],
];
const POST_XY_DOUBLE: &[[f64; 6]] = &[
    [0.421875, 0.0, 0.671875, 0.578125, 1.0, 0.828125],
    [0.421875, 0.0, 0.171875, 0.578125, 1.0, 0.328125],
];
const POST_X_QUAD: &[[f64; 6]] = &[
    [0.0, 0.046875, 0.046875, 1.0, 0.203125, 0.203125],
    [0.0, 0.796875, 0.046875, 1.0, 0.953125, 0.203125],
    [0.0, 0.046875, 0.796875, 1.0, 0.203125, 0.953125],
    [0.0, 0.796875, 0.796875, 1.0, 0.953125, 0.953125],
];
const POST_Y_QUAD: &[[f64; 6]] = &[
    [0.046875, 0.0, 0.796875, 0.203125, 1.0, 0.953125],
    [0.046875, 0.0, 0.046875, 0.203125, 1.0, 0.203125],
    [0.796875, 0.0, 0.796875, 0.953125, 1.0, 0.953125],
    [0.796875, 0.0, 0.046875, 0.953125, 1.0, 0.203125],
];
const POST_Z_QUAD: &[[f64; 6]] = &[
    [0.046875, 0.046875, 0.0, 0.203125, 0.203125, 1.0],
    [0.046875, 0.796875, 0.0, 0.203125, 0.953125, 1.0],
    [0.796875, 0.046875, 0.0, 0.953125, 0.203125, 1.0],
    [0.796875, 0.796875, 0.0, 0.953125, 0.953125, 1.0],
];

const PANEL_TOP: &[[f64; 6]] = &[[0.0, 0.8125, 0.0, 1.0, 1.0, 1.0]];
const PANEL_BOTTOM: &[[f64; 6]] = &[[0.0, 0.0, 0.0, 1.0, 0.1875, 1.0]];
const PANEL_NORTH: &[[f64; 6]] = &[[0.0, 0.0, 0.8125, 1.0, 1.0, 1.0]];
const PANEL_SOUTH: &[[f64; 6]] = &[[0.0, 0.0, 0.0, 1.0, 1.0, 0.1875]];
const PANEL_WEST: &[[f64; 6]] = &[[0.8125, 0.0, 0.0, 1.0, 1.0, 1.0]];
const PANEL_EAST: &[[f64; 6]] = &[[0.0, 0.0, 0.0, 0.1875, 1.0, 1.0]];

fn add_enum(block: &mut mod_api::Block, name: &str, values: &[&str], default: &str) {
    block.state_properties.insert(
        name.into(),
        mod_api::BlockStateProperty::Enum {
            values: values.iter().map(|value| (*value).into()).collect(),
        },
    );
    block.default_state.insert(name.into(), default.into());
}

fn add_bool(block: &mut mod_api::Block, name: &str, default: bool) {
    block
        .state_properties
        .insert(name.into(), mod_api::BlockStateProperty::Boolean);
    block.default_state.insert(name.into(), default.to_string());
}

fn shape_table(properties: &[&str], default: Option<Vec<[f64; 6]>>) -> mod_api::BlockShapes {
    mod_api::BlockShapes {
        properties: properties
            .iter()
            .map(|property| (*property).into())
            .collect(),
        values: Default::default(),
        default,
    }
}

fn set_shape(block: &mut mod_api::Block, shape: mod_api::BlockShapes) {
    block.shapes = Some(shape.clone());
    block.collision_shapes = Some(shape);
}

fn constant_shape(boxes: &[[f64; 6]]) -> mod_api::BlockShapes {
    shape_table(&[], Some(boxes.to_vec()))
}

fn post_shapes() -> mod_api::BlockShapes {
    let mut shape = shape_table(&["type", "facing", "conditional"], None);
    for ty in POST_TYPES {
        for facing in DIRECTIONS {
            for upright in [false, true] {
                let boxes = match *ty {
                    "double" => match (*facing, upright) {
                        ("east" | "west", true) => POST_XY_DOUBLE,
                        ("east" | "west", false) => POST_X_DOUBLE,
                        ("north" | "south", false) => POST_Z_DOUBLE,
                        _ => POST_Y_DOUBLE,
                    },
                    "quad" => match (*facing, upright) {
                        ("east" | "west", false) => POST_X_QUAD,
                        ("north" | "south", false) => POST_Z_QUAD,
                        _ => POST_Y_QUAD,
                    },
                    _ => match (*facing, upright) {
                        ("east" | "west", false) => POST_X,
                        ("north" | "south", false) => POST_Z,
                        _ => POST_Y,
                    },
                };
                shape
                    .values
                    .insert(format!("{ty},{facing},{upright}"), boxes.to_vec());
            }
        }
    }
    shape
}

fn panel_shapes() -> mod_api::BlockShapes {
    let mut shape = shape_table(&["open", "half", "facing"], None);
    for open in [false, true] {
        for half in ["top", "bottom"] {
            for facing in HORIZONTAL {
                let boxes = if !open {
                    if half == "top" {
                        PANEL_TOP
                    } else {
                        PANEL_BOTTOM
                    }
                } else {
                    match *facing {
                        "north" => PANEL_NORTH,
                        "south" => PANEL_SOUTH,
                        "west" => PANEL_WEST,
                        _ => PANEL_EAST,
                    }
                };
                shape
                    .values
                    .insert(format!("{open},{half},{facing}"), boxes.to_vec());
            }
        }
    }
    shape
}

pub(crate) fn blocks(event: &mut mod_api::BlocksEvent<'_>) {
    for &(id, template, has_item) in BLOCKS {
        let mut block = mod_api::Block::new(id, template).with_item(has_item);
        // Properties.of() starts with STONE, normal piston reaction and no tool requirement.
        block.properties.sounds = Some("minecraft:stone".into());
        block.properties.requires_tool = Some(false);
        block.properties.push_reaction = Some(mod_api::PushReaction::PushPull);
        match id {
            // ArchitectsCutterBlock
            "domum_ornamentum:architectscutter" => {
                block.properties.hardness = Some(3.5);
                block.properties.explosion_resistance = Some(3.5);
                block.properties.requires_tool = Some(true);
                set_shape(
                    &mut block,
                    constant_shape(&[[0.000625, 0.000625, 0.000625, 0.999375, 0.61875, 0.999375]]),
                );
            }
            // BarrelBlock
            "domum_ornamentum:blockbarreldeco_onside"
            | "domum_ornamentum:blockbarreldeco_standing" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.sounds = Some("minecraft:oak_planks".into());
                set_shape(
                    &mut block,
                    constant_shape(&[[0.0, 0.0, 0.0, 0.9375, 0.9375, 0.9375]]),
                );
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
            }
            // AllBrickStairBlock
            "domum_ornamentum:dark_brick_stair" | "domum_ornamentum:light_brick_stair" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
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
                block.shapes = Some(constant_shape(&[[0.25, 0.0, 0.25, 0.75, 1.0, 0.75]]));
                block.collision_shapes = Some(constant_shape(&[[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]));
            }
            // PaperWallBlock
            "domum_ornamentum:blockpaperwall" | "domum_ornamentum:blocktiledpaperwall" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                // TODO(Library): isRedstoneConductor(false) has no BlockProperties field.
            }
            // ShingleSlabBlock
            "domum_ornamentum:shingle_slab" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(1.0);
                set_shape(
                    &mut block,
                    constant_shape(&[[0.0, 0.0, 0.0, 0.99375, 0.49375, 0.99375]]),
                );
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
            // TimberFrameBlock and DynamicTimberFrameBlock
            "domum_ornamentum:double_crossed"
            | "domum_ornamentum:down_gated"
            | "domum_ornamentum:dynamic_timberframe"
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
            // FloatingCarpetBlock: wool supplies the static base; the Java outline is explicit.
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
                set_shape(
                    &mut block,
                    constant_shape(&[[0.0, 0.0, 0.0, 1.0, 0.0625, 1.0]]),
                );
                // TODO(Library): isRedstoneConductor(false) and forceSolidOff have no fields.
            }
            // PanelBlock
            "domum_ornamentum:panel" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(3.0);
                block.properties.occludes = Some(false);
                // TODO(Library): isValidSpawn(false) has no BlockProperties field.
            }
            // PostBlock
            "domum_ornamentum:post" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(3.0);
            }
            // DoorBlock, TrapdoorBlock, FancyDoorBlock and FancyTrapdoorBlock
            "domum_ornamentum:vanilla_doors_compat"
            | "domum_ornamentum:vanilla_trapdoors_compat"
            | "domum_ornamentum:fancy_door"
            | "domum_ornamentum:fancy_trapdoors" => {
                block.properties.hardness = Some(3.0);
                block.properties.explosion_resistance = Some(3.0);
                block.properties.occludes = Some(false);
                // TODO(Library): isValidSpawn(false) has no BlockProperties field.
            }
            // FenceBlock and FenceGateBlock
            "domum_ornamentum:vanilla_fence_compat"
            | "domum_ornamentum:vanilla_fence_gate_compat" => {
                block.properties.hardness = Some(2.0);
                block.properties.explosion_resistance = Some(3.0);
            }
            // SlabBlock and StairBlock
            "domum_ornamentum:vanilla_slab_compat" | "domum_ornamentum:vanilla_stairs_compat" => {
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
            // ExtraBlockType.LIGHT_PAPER uses noCollission(), not noOcclusion().
            block.collision_shapes = Some(constant_shape(&[]));
        }
        // TODO(Library): isRedstoneConductor/isValidSpawn and forceSolidOff are absent from
        // crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties
        // and crates/horizon-gameplay/src/api_values/content_declarations.rs::TryIntoEngine::try_into_engine.
        match id {
            "domum_ornamentum:architectscutter" => {
                add_enum(&mut block, "facing", HORIZONTAL, "north");
            }
            "domum_ornamentum:blockbarreldeco_onside"
            | "domum_ornamentum:blockbarreldeco_standing" => {
                add_enum(&mut block, "facing", HORIZONTAL, "north");
                add_bool(&mut block, "waterlogged", false);
            }
            "domum_ornamentum:blockpillar"
            | "domum_ornamentum:blockypillar"
            | "domum_ornamentum:squarepillar" => {
                add_enum(
                    &mut block,
                    "column",
                    &[
                        "full_pillar",
                        "pillar_base",
                        "pillar_capital",
                        "pillar_column",
                    ],
                    "full_pillar",
                );
            }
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
                add_enum(&mut block, "facing", DIRECTIONS, "down");
            }
            "domum_ornamentum:post" => {
                add_enum(&mut block, "facing", DIRECTIONS, "north");
                add_enum(&mut block, "type", POST_TYPES, "plain");
                add_bool(&mut block, "conditional", true);
                add_bool(&mut block, "waterlogged", false);
                let shape = post_shapes();
                set_shape(&mut block, shape);
            }
            "domum_ornamentum:panel" => {
                add_enum(&mut block, "facing", HORIZONTAL, "north");
                add_enum(&mut block, "half", &["top", "bottom"], "top");
                add_bool(&mut block, "open", false);
                add_bool(&mut block, "waterlogged", false);
                add_enum(&mut block, "type", TRAPDOOR_TYPES, "full");
                let shape = panel_shapes();
                set_shape(&mut block, shape);
            }
            "domum_ornamentum:shingle_slab" => {
                add_enum(&mut block, "facing", HORIZONTAL, "north");
                add_enum(
                    &mut block,
                    "shape",
                    &[
                        "top",
                        "one_way",
                        "two_way",
                        "three_way",
                        "four_way",
                        "curved",
                    ],
                    "top",
                );
                add_bool(&mut block, "waterlogged", false);
            }
            "domum_ornamentum:vanilla_doors_compat" => {
                add_enum(
                    &mut block,
                    "type",
                    &["full", "port_manteau", "vertically_striped", "waffle"],
                    "full",
                );
            }
            "domum_ornamentum:fancy_door" => {
                add_enum(&mut block, "type", &["full", "creeper"], "full");
            }
            "domum_ornamentum:vanilla_trapdoors_compat" => {
                add_enum(&mut block, "type", TRAPDOOR_TYPES, "full");
            }
            "domum_ornamentum:fancy_trapdoors" => {
                add_enum(&mut block, "type", &["full", "creeper"], "full");
            }
            "domum_ornamentum:shingle_flat_lower" => {
                let mut shape = shape_table(&["half"], None);
                shape
                    .values
                    .insert("bottom".into(), vec![[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]);
                shape
                    .values
                    .insert("top".into(), vec![[0.0, 0.5, 0.0, 1.0, 1.0, 1.0]]);
                set_shape(&mut block, shape);
            }
            "domum_ornamentum:shingle_steep_lower" => {
                let mut shape = shape_table(&["facing"], None);
                shape
                    .values
                    .insert("north".into(), vec![[0.0, 0.0, 0.0, 1.0, 1.0, 0.5]]);
                shape
                    .values
                    .insert("east".into(), vec![[0.5, 0.0, 0.0, 1.0, 1.0, 1.0]]);
                shape
                    .values
                    .insert("south".into(), vec![[0.0, 0.0, 0.5, 1.0, 1.0, 1.0]]);
                shape
                    .values
                    .insert("west".into(), vec![[0.0, 0.0, 0.0, 0.5, 1.0, 1.0]]);
                set_shape(&mut block, shape);
            }
            _ => {}
        }
        event.blocks.push(block);
    }
}

pub(crate) fn items(event: &mut mod_api::ItemsEvent<'_>) {
    for &(id, template) in ITEMS {
        let item = mod_api::Item::new(id, template);
        event.items.push(item);
    }
}
