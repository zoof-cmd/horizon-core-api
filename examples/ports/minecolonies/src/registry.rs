//! Registrations derived from decl.tsv. Templates approximate Java behaviour.

const BLOCKS: &[(&str, &str, bool)] = &[
    // Java blockstate: facing, variant; verify template inheritance and placement behaviour.
    ("minecolonies:barrel_block", "minecraft:stone", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:bell_pepper", "minecraft:wheat", true),
    // Java blockstate: east, facing, north, south, west; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockconstructiontape",
        "minecraft:stone",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutalchemist", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutarchery", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutbaker", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutbarracks", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockhutbarrackstower",
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutbeekeeper", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutblacksmith", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutbuilder", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockhutchickenherder",
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutcitizen", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockhutcombatacademy",
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutcomposter", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockhutconcretemixer",
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutcook", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutcowboy", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutcrusher", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutdeliveryman", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutdyer", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutenchanter", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutfarmer", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutfield", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutfisherman", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutfletcher", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutflorist", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutgatehouse", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutglassblower", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutgraveyard", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutguardtower", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhuthospital", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutkitchen", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutlibrary", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutlumberjack", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutmechanic", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutminer", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockhutmysticalsite",
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockhutnetherworker",
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutplantation", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockhutplantationfield",
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutrabbithutch", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutsawmill", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutschool", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutshepherd", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutsifter", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutsmeltery", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutstable", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutstonemason", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockhutstonesmeltery",
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutswineherder", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhuttavern", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhuttownhall", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutuniversity", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockhutwarehouse", "minecraft:barrel", true),
    // Java blockstate: facing, variant; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockminecoloniesgrave",
        "minecraft:stone",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockminecoloniesnamedgrave",
        "minecraft:stone",
        true,
    ),
    // Java blockstate: facing, variant; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockminecoloniesrack",
        "minecraft:stone",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockpostbox", "minecraft:stone", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockstash", "minecraft:stone", true),
    ("minecolonies:blockwaypoint", "minecraft:stone", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:butternut_squash", "minecraft:wheat", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:cabbage", "minecraft:wheat", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:chickpea", "minecraft:wheat", true),
    ("minecolonies:colony_banner", "minecraft:white_banner", true),
    (
        "minecolonies:colony_wall_banner",
        "minecraft:white_wall_banner",
        false,
    ),
    // Java blockstate: connected; verify template inheritance and placement behaviour.
    ("minecolonies:colonysign", "minecraft:stone", true),
    ("minecolonies:composted_dirt", "minecraft:stone", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:corn", "minecraft:wheat", true),
    // Java blockstate: facing, mirror; verify template inheritance and placement behaviour.
    ("minecolonies:decorationcontroller", "minecraft:stone", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:durum", "minecraft:wheat", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:eggplant", "minecraft:wheat", true),
    // Java blockstate: moisture; verify template inheritance and placement behaviour.
    ("minecolonies:farmland", "minecraft:farmland", true),
    // Java blockstate: moisture; verify template inheritance and placement behaviour.
    ("minecolonies:floodedfarmland", "minecraft:farmland", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:garlic", "minecraft:wheat", true),
    // Java blockstate: facing, hinge; verify template inheritance and placement behaviour.
    ("minecolonies:gate_iron", "minecraft:oak_door", true),
    // Java blockstate: facing, hinge; verify template inheritance and placement behaviour.
    ("minecolonies:gate_wood", "minecraft:oak_door", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:mediumquarry", "minecraft:barrel", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:mint", "minecraft:wheat", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:nether_pepper", "minecraft:wheat", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:onion", "minecraft:wheat", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:peas", "minecraft:wheat", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:rice", "minecraft:wheat", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:simplequarry", "minecraft:barrel", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:soybean", "minecraft:wheat", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:tomato", "minecraft:wheat", true),
];

const ITEMS: &[(&str, &str)] = &[
    ("minecolonies:adventure_token", "minecraft:stick"),
    ("minecolonies:amazonchiefegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:amazonegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:amazonspearmanegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:ancienttome", "minecraft:stick"),
    ("minecolonies:apple_pie", "minecraft:bread"),
    ("minecolonies:assistanthammer_diamond", "minecraft:stick"),
    ("minecolonies:assistanthammer_gold", "minecraft:stick"),
    ("minecolonies:assistanthammer_iron", "minecraft:stick"),
    ("minecolonies:baked_salmon", "minecraft:bread"),
    ("minecolonies:banner_rally_guards", "minecraft:stick"),
    ("minecolonies:barbarcheregg", "minecraft:pig_spawn_egg"),
    ("minecolonies:barbarianegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:barbchiefegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:borscht", "minecraft:bread"),
    ("minecolonies:bread_dough", "minecraft:stick"),
    ("minecolonies:build_goggles", "minecraft:stick"),
    ("minecolonies:butter", "minecraft:stick"),
    ("minecolonies:cabochis", "minecraft:bread"),
    ("minecolonies:cake_batter", "minecraft:stick"),
    ("minecolonies:cheddar_cheese", "minecraft:bread"),
    ("minecolonies:cheese_pizza", "minecraft:bread"),
    ("minecolonies:cheese_ravioli", "minecraft:bread"),
    ("minecolonies:chicken_broth", "minecraft:bread"),
    ("minecolonies:chiefsword", "minecraft:iron_sword"),
    ("minecolonies:chorus_bread", "minecraft:bread"),
    ("minecolonies:clipboard", "minecraft:stick"),
    ("minecolonies:colonymap", "minecraft:stick"),
    ("minecolonies:compost", "minecraft:stick"),
    ("minecolonies:congee", "minecraft:bread"),
    ("minecolonies:cooked_rice", "minecraft:bread"),
    ("minecolonies:cookie_dough", "minecraft:stick"),
    ("minecolonies:corn_chowder", "minecraft:bread"),
    ("minecolonies:cornmeal", "minecraft:stick"),
    ("minecolonies:creamcheese", "minecraft:stick"),
    (
        "minecolonies:drownedpiratearcheregg",
        "minecraft:pig_spawn_egg",
    ),
    (
        "minecolonies:drownedpiratecaptainegg",
        "minecraft:pig_spawn_egg",
    ),
    ("minecolonies:drownedpirateegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:eggdrop_soup", "minecraft:bread"),
    ("minecolonies:eggplant_dolma", "minecraft:bread"),
    ("minecolonies:feta_cheese", "minecraft:bread"),
    ("minecolonies:firearrow", "minecraft:stick"),
    ("minecolonies:fish_dinner", "minecraft:bread"),
    ("minecolonies:fish_n_chips", "minecraft:bread"),
    ("minecolonies:flatbread", "minecraft:bread"),
    ("minecolonies:fried_rice", "minecraft:bread"),
    ("minecolonies:golden_bread", "minecraft:bread"),
    ("minecolonies:hand_pie", "minecraft:bread"),
    ("minecolonies:iron_scimitar", "minecraft:iron_sword"),
    ("minecolonies:kebab", "minecraft:bread"),
    ("minecolonies:kimchi", "minecraft:bread"),
    ("minecolonies:lamb_stew", "minecraft:bread"),
    ("minecolonies:large_empty_bottle", "minecraft:stick"),
    ("minecolonies:large_milk_bottle", "minecraft:stick"),
    ("minecolonies:large_soy_milk_bottle", "minecraft:stick"),
    ("minecolonies:large_water_bottle", "minecraft:stick"),
    ("minecolonies:lembas_scone", "minecraft:bread"),
    ("minecolonies:magicpotion", "minecraft:stick"),
    ("minecolonies:manchet_bread", "minecraft:bread"),
    ("minecolonies:manchet_dough", "minecraft:stick"),
    ("minecolonies:meat_ravioli", "minecraft:bread"),
    ("minecolonies:milky_bread", "minecraft:bread"),
    ("minecolonies:mint_jelly", "minecraft:bread"),
    ("minecolonies:mint_tea", "minecraft:bread"),
    ("minecolonies:mintchoco_cheesecake", "minecraft:bread"),
    ("minecolonies:mistletoe", "minecraft:stick"),
    ("minecolonies:muffin", "minecraft:bread"),
    ("minecolonies:muffin_dough", "minecraft:stick"),
    ("minecolonies:mummyarcheregg", "minecraft:pig_spawn_egg"),
    ("minecolonies:mummyegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:mushroom_pizza", "minecraft:bread"),
    ("minecolonies:mutton_dinner", "minecraft:bread"),
    ("minecolonies:norsemenarcheregg", "minecraft:pig_spawn_egg"),
    ("minecolonies:norsemenchiefegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:pasta_plain", "minecraft:bread"),
    ("minecolonies:pasta_tomato", "minecraft:bread"),
    ("minecolonies:pea_soup", "minecraft:bread"),
    ("minecolonies:pepper_hummus", "minecraft:bread"),
    ("minecolonies:pharaoegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:pharaoscepter", "minecraft:stick"),
    ("minecolonies:pierogi", "minecraft:bread"),
    ("minecolonies:pirate_boots", "minecraft:iron_boots"),
    ("minecolonies:pirate_cap", "minecraft:iron_helmet"),
    ("minecolonies:pirate_chest", "minecraft:iron_chestplate"),
    ("minecolonies:pirate_hat", "minecraft:iron_helmet"),
    ("minecolonies:pirate_leggins", "minecraft:iron_leggings"),
    ("minecolonies:pirate_legs", "minecraft:iron_leggings"),
    ("minecolonies:pirate_shoes", "minecraft:iron_boots"),
    ("minecolonies:pirate_top", "minecraft:iron_chestplate"),
    ("minecolonies:piratearcheregg", "minecraft:pig_spawn_egg"),
    ("minecolonies:piratecaptainegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:pirateegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:pita_hummus", "minecraft:bread"),
    ("minecolonies:plain_cheesecake", "minecraft:bread"),
    ("minecolonies:plate_armor_boots", "minecraft:iron_boots"),
    (
        "minecolonies:plate_armor_chest",
        "minecraft:iron_chestplate",
    ),
    ("minecolonies:plate_armor_helmet", "minecraft:iron_helmet"),
    ("minecolonies:plate_armor_legs", "minecraft:iron_leggings"),
    ("minecolonies:polenta", "minecraft:bread"),
    ("minecolonies:potato_soup", "minecraft:bread"),
    ("minecolonies:pottage", "minecraft:bread"),
    ("minecolonies:questlog", "minecraft:stick"),
    ("minecolonies:ramen", "minecraft:bread"),
    ("minecolonies:raw_noodle", "minecraft:stick"),
    ("minecolonies:raw_pumpkin_pie", "minecraft:stick"),
    ("minecolonies:resourcescroll", "minecraft:stick"),
    ("minecolonies:rice_ball", "minecraft:bread"),
    ("minecolonies:santa_hat", "minecraft:iron_helmet"),
    ("minecolonies:scan_analyzer", "minecraft:stick"),
    ("minecolonies:scepterbeekeeper", "minecraft:stick"),
    ("minecolonies:scepterguard", "minecraft:stick"),
    ("minecolonies:scepterlumberjack", "minecraft:stick"),
    ("minecolonies:scepterpermission", "minecraft:stick"),
    ("minecolonies:schnitzel", "minecraft:bread"),
    ("minecolonies:scroll_area_tp", "minecraft:stick"),
    ("minecolonies:scroll_buff", "minecraft:stick"),
    ("minecolonies:scroll_guard_help", "minecraft:stick"),
    ("minecolonies:scroll_highlight", "minecraft:stick"),
    ("minecolonies:scroll_tp", "minecraft:stick"),
    ("minecolonies:shieldmaidenegg", "minecraft:pig_spawn_egg"),
    ("minecolonies:sifter_mesh_diamond", "minecraft:stick"),
    ("minecolonies:sifter_mesh_flint", "minecraft:stick"),
    ("minecolonies:sifter_mesh_iron", "minecraft:stick"),
    ("minecolonies:sifter_mesh_string", "minecraft:stick"),
    ("minecolonies:soysauce", "minecraft:stick"),
    ("minecolonies:spear", "minecraft:stick"),
    ("minecolonies:spicy_eggplant", "minecraft:bread"),
    ("minecolonies:spicy_grilled_chicken", "minecraft:bread"),
    ("minecolonies:squash_soup", "minecraft:bread"),
    ("minecolonies:steak_dinner", "minecraft:bread"),
    ("minecolonies:stew_trencher", "minecraft:bread"),
    ("minecolonies:stuffed_pepper", "minecraft:bread"),
    ("minecolonies:stuffed_pita", "minecraft:bread"),
    ("minecolonies:sugary_bread", "minecraft:bread"),
    ("minecolonies:supplycampdeployer", "minecraft:stick"),
    ("minecolonies:supplychestdeployer", "minecraft:stick"),
    ("minecolonies:sushi_roll", "minecraft:bread"),
    ("minecolonies:tacos", "minecraft:bread"),
    ("minecolonies:tofu", "minecraft:bread"),
    ("minecolonies:tortillas", "minecraft:bread"),
    ("minecolonies:veggie_quiche", "minecraft:bread"),
    ("minecolonies:veggie_ravioli", "minecraft:bread"),
    ("minecolonies:veggie_soup", "minecraft:bread"),
    ("minecolonies:yogurt", "minecraft:bread"),
    ("minecolonies:yogurt_with_berries", "minecraft:bread"),
];

pub(crate) fn blocks(event: &mut mod_api::BlocksEvent<'_>) {
    for &(id, template, has_item) in BLOCKS {
        let mut block = mod_api::Block::new(id, template).with_item(has_item);
        match id {
            "minecolonies:barrel_block" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
                    },
                );
                block.state_properties.insert(
                    "variant".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "0perc".into(),
                            "100perc".into(),
                            "20perc".into(),
                            "40perc".into(),
                            "60perc".into(),
                            "80perc".into(),
                            "done".into(),
                            "working".into(),
                        ],
                    },
                );
            }
            "minecolonies:blockconstructiontape" => {
                block
                    .state_properties
                    .insert("east".into(), mod_api::BlockStateProperty::Boolean);
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
                    },
                );
                block
                    .state_properties
                    .insert("north".into(), mod_api::BlockStateProperty::Boolean);
                block
                    .state_properties
                    .insert("south".into(), mod_api::BlockStateProperty::Boolean);
                block
                    .state_properties
                    .insert("west".into(), mod_api::BlockStateProperty::Boolean);
            }
            "minecolonies:blockminecoloniesgrave" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
                    },
                );
                block.state_properties.insert(
                    "variant".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["blockgravedecayed".into(), "blockgravedefault".into()],
                    },
                );
            }
            "minecolonies:blockminecoloniesnamedgrave" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
                    },
                );
            }
            "minecolonies:blockminecoloniesrack" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
                    },
                );
                block.state_properties.insert(
                    "variant".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec![
                            "blockrackair".into(),
                            "blockrackempty".into(),
                            "blockrackemptysingle".into(),
                            "blockrackfull".into(),
                            "blockrackfullsingle".into(),
                        ],
                    },
                );
            }
            "minecolonies:blockpostbox" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
                    },
                );
            }
            "minecolonies:blockstash" => {
                block.state_properties.insert(
                    "facing".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["east".into(), "north".into(), "south".into(), "west".into()],
                    },
                );
            }
            "minecolonies:colonysign" => {
                block
                    .state_properties
                    .insert("connected".into(), mod_api::BlockStateProperty::Boolean);
            }
            "minecolonies:decorationcontroller" => {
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
                block
                    .state_properties
                    .insert("mirror".into(), mod_api::BlockStateProperty::Boolean);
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
        let mut item = mod_api::Item::new(id, template);
        match id {
            "minecolonies:apple_pie" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(7)),
                        ("saturation", mod_api::Tag::Float(3.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:baked_salmon" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(9)),
                        ("saturation", mod_api::Tag::Float(4.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:borscht" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(9)),
                        ("saturation", mod_api::Tag::Float(4.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:cabochis" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(11)),
                        ("saturation", mod_api::Tag::Float(5.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:cheddar_cheese" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:cheese_pizza" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:cheese_ravioli" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(7)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.4000000000000001_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:chicken_broth" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:congee" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(9)),
                        ("saturation", mod_api::Tag::Float(4.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:cooked_rice" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:corn_chowder" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(7)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.4000000000000001_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:eggdrop_soup" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:eggplant_dolma" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(12)),
                        ("saturation", mod_api::Tag::Float(6.0_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:feta_cheese" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:fish_dinner" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(12)),
                        ("saturation", mod_api::Tag::Float(6.0_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:fish_n_chips" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:flatbread" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:fried_rice" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:hand_pie" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:kebab" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(8)),
                        ("saturation", mod_api::Tag::Float(4.0_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:kimchi" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(11)),
                        ("saturation", mod_api::Tag::Float(5.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:lamb_stew" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:lembas_scone" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(8)),
                        ("saturation", mod_api::Tag::Float(4.0_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:manchet_bread" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:meat_ravioli" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(7)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.4000000000000001_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:mint_jelly" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(7)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.4000000000000001_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:mint_tea" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(7)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.4000000000000001_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:mintchoco_cheesecake" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:muffin" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(8)),
                        ("saturation", mod_api::Tag::Float(4.0_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:mushroom_pizza" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(12)),
                        ("saturation", mod_api::Tag::Float(6.0_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:mutton_dinner" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(8)),
                        ("saturation", mod_api::Tag::Float(4.0_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:pasta_plain" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(11)),
                        ("saturation", mod_api::Tag::Float(5.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:pasta_tomato" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(11)),
                        ("saturation", mod_api::Tag::Float(5.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:pea_soup" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(7)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.4000000000000001_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:pepper_hummus" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(9)),
                        ("saturation", mod_api::Tag::Float(4.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:pierogi" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(11)),
                        ("saturation", mod_api::Tag::Float(5.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:pita_hummus" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(12)),
                        ("saturation", mod_api::Tag::Float(6.0_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:plain_cheesecake" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(11)),
                        ("saturation", mod_api::Tag::Float(5.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:polenta" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:potato_soup" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:pottage" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(9)),
                        ("saturation", mod_api::Tag::Float(4.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:ramen" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:rice_ball" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(9)),
                        ("saturation", mod_api::Tag::Float(4.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:schnitzel" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:spicy_eggplant" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(12)),
                        ("saturation", mod_api::Tag::Float(6.0_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:spicy_grilled_chicken" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(7)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.4000000000000001_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:squash_soup" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:steak_dinner" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(12)),
                        ("saturation", mod_api::Tag::Float(6.0_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:stew_trencher" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:stuffed_pepper" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:stuffed_pita" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:sushi_roll" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:tacos" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(13)),
                        ("saturation", mod_api::Tag::Float(6.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:tofu" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:tortillas" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:veggie_quiche" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(7)),
                        ("saturation", mod_api::Tag::Float(3.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:veggie_ravioli" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:veggie_soup" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(11)),
                        ("saturation", mod_api::Tag::Float(5.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:yogurt" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(6)),
                        (
                            "saturation",
                            mod_api::Tag::Float(1.2000000000000002_f32.to_bits()),
                        ),
                    ])),
                ));
            }
            "minecolonies:yogurt_with_berries" => {
                item.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(9)),
                        ("saturation", mod_api::Tag::Float(4.5_f32.to_bits())),
                    ])),
                ));
            }
            "minecolonies:assistanthammer_diamond" => {
                item.max_stack_size = Some(1);
                item.components
                    .push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(1000))));
            }
            "minecolonies:assistanthammer_gold" => {
                item.max_stack_size = Some(1);
                item.components
                    .push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(200))));
            }
            "minecolonies:assistanthammer_iron" => {
                item.max_stack_size = Some(1);
                item.components
                    .push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(400))));
            }
            "minecolonies:sifter_mesh_diamond" => {
                item.max_stack_size = Some(1);
                item.components
                    .push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(2000))));
            }
            "minecolonies:sifter_mesh_flint" => {
                item.max_stack_size = Some(1);
                item.components
                    .push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(1000))));
            }
            "minecolonies:sifter_mesh_iron" => {
                item.max_stack_size = Some(1);
                item.components
                    .push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(1500))));
            }
            "minecolonies:sifter_mesh_string" => {
                item.max_stack_size = Some(1);
                item.components
                    .push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(500))));
            }
            _ => {}
        }
        // TODO(Fork): port armour material attributes, food consumable/remainders and
        // other Java item behaviour; component patches alone do not implement it.
        event.items.push(item);
    }
}
