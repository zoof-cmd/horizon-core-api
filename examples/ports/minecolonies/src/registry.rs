//! Registrations derived from decl.tsv. Templates approximate Java behaviour.

const BLOCKS: &[(&str, &str, bool)] = &[
    // Java blockstate: facing, variant; verify template inheritance and placement behaviour.
    ("minecolonies:barrel_block", "minecraft:barrel", true),
    // Java blockstate: age; verify template inheritance and placement behaviour.
    ("minecolonies:bell_pepper", "minecraft:wheat", true),
    // Java blockstate: east, facing, north, south, west; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockconstructiontape",
        "minecraft:oak_fence",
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
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockminecoloniesnamedgrave",
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing, variant; verify template inheritance and placement behaviour.
    (
        "minecolonies:blockminecoloniesrack",
        "minecraft:barrel",
        true,
    ),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockpostbox", "minecraft:barrel", true),
    // Java blockstate: facing; verify template inheritance and placement behaviour.
    ("minecolonies:blockstash", "minecraft:barrel", true),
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

// TODO(Library): crates/horizon-client/src/block_entity_item.rs::spawn_egg_type
// only recognises IDs ending in `_spawn_egg`; the MineColonies Forge egg IDs
// do not. Registering the template alone does not implement their spawn behaviour.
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
    ("minecolonies:chiefsword", "minecraft:diamond_sword"),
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
    ("minecolonies:firearrow", "minecraft:arrow"),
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
    ("minecolonies:pharaoscepter", "minecraft:bow"),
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
    ("minecolonies:spear", "minecraft:trident"),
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
        if matches!(
            id,
            "minecolonies:barrel_block"
                | "minecolonies:blockconstructiontape"
                | "minecolonies:blockminecoloniesgrave"
                | "minecolonies:blockminecoloniesnamedgrave"
                | "minecolonies:blockminecoloniesrack"
                | "minecolonies:blockpostbox"
                | "minecolonies:blockstash"
                | "minecolonies:blockwaypoint"
                | "minecolonies:colony_banner"
                | "minecolonies:colony_wall_banner"
                | "minecolonies:colonysign"
                | "minecolonies:composted_dirt"
                | "minecolonies:decorationcontroller"
                | "minecolonies:gate_iron"
                | "minecolonies:gate_wood"
        ) {
            block.properties.requires_tool = Some(false);
        }
        if matches!(id, "minecolonies:colony_banner" | "minecolonies:colony_wall_banner") {
            block.properties.hardness = Some(1.0);
            block.properties.explosion_resistance = Some(1.0);
            block.properties.sounds = Some("minecraft:oak_planks".into());
            block.properties.occludes = Some(false);
            block.collision_shapes = Some(mod_api::BlockShapes {
                properties: Vec::new(),
                values: Default::default(),
                default: Some(Vec::new()),
            });
        }
        if id == "minecolonies:colony_banner" {
            // ItemColonyFlagBanner limits its standing/wall item to 16.
            block.components.push((
                "minecraft:max_stack_size".into(),
                Some(mod_api::Tag::Int(16)),
            ));
            // TODO(Library): crates/horizon-mod-package/src/content.rs::check_block
            // admits wall_block only for signs, not StandingAndWallBlockItem banners.
        }
        match id {
            "minecolonies:bell_pepper" | "minecolonies:butternut_squash" | "minecolonies:cabbage"
            | "minecolonies:chickpea" | "minecolonies:corn" | "minecolonies:durum"
            | "minecolonies:eggplant" | "minecolonies:garlic" | "minecolonies:mint"
            | "minecolonies:nether_pepper" | "minecolonies:onion" | "minecolonies:peas"
            | "minecolonies:rice" | "minecolonies:soybean" | "minecolonies:tomato" => {
                crate::items::configure_crop(&mut block);
            }
            "minecolonies:blockstash" | "minecolonies:blockpostbox" => crate::blocks::configure_half_hut(&mut block),
            "minecolonies:blockhutfield" => {
                block.state_properties.insert(
                    "half".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["lower".into(), "upper".into()],
                    },
                );
                block.state_properties.insert(
                    "lantern".into(),
                    mod_api::BlockStateProperty::Boolean,
                );
                // TODO(Port): BlockScarecrow::getLightEmission depends on lantern.
            }
            "minecolonies:blockhutplantationfield" => {
                block.state_properties.insert(
                    "mirror".into(),
                    mod_api::BlockStateProperty::Boolean,
                );
            }
            "minecolonies:farmland" | "minecolonies:floodedfarmland" => {
                crate::items::configure_farmland(&mut block, id == "minecolonies:floodedfarmland");
                block.state_properties.insert(
                    "waterlogged".into(),
                    mod_api::BlockStateProperty::Boolean,
                );
                block.default_state.insert(
                    "waterlogged".into(),
                    (id == "minecolonies:floodedfarmland").to_string(),
                );
            }
            "minecolonies:barrel_block" => {
                crate::blocks::configure_barrel(&mut block);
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
                crate::construction_tape::configure(&mut block);
            }
            "minecolonies:blockminecoloniesgrave" => {
                crate::blocks::configure_grave(&mut block);
                block.state_properties.insert(
                    "variant".into(),
                    mod_api::BlockStateProperty::Enum {
                        values: vec!["blockgravedecayed".into(), "blockgravedefault".into()],
                    },
                );
            }
            "minecolonies:blockminecoloniesrack" => {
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
                block
                    .state_properties
                    .insert("waterlogged".into(), mod_api::BlockStateProperty::Boolean);
            }
            _ => {}
        }
        match id {
            "minecolonies:barrel_block" => {
                block.properties.hardness = Some(5.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.sounds = Some("minecraft:oak_planks".into());
            }
            "minecolonies:blockminecoloniesgrave" => {
                block.properties.hardness = Some(1.5);
                block.properties.explosion_resistance = Some(5.0);
                block.properties.sounds = Some("minecraft:stone".into());
            }
            "minecolonies:blockminecoloniesnamedgrave" => {
                crate::blocks::configure_named_grave(&mut block);
                block.properties.hardness = Some(5.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.sounds = Some("minecraft:stone".into());
            }
            "minecolonies:blockminecoloniesrack" => {
                block.properties.hardness = Some(10.0);
                block.properties.sounds = Some("minecraft:oak_planks".into());
                // TODO(Library): crates/horizon-mod-package/src/content.rs::check_block
                // rejects Java's infinite explosion resistance; the barrel value remains.
            }
            _ => {}
        }
        // AbstractBlockHut -> AbstractColonyBlock and the postbox/stash constructors.
        if matches!(
            id,
            "minecolonies:blockhutalchemist"
                | "minecolonies:blockhutarchery"
                | "minecolonies:blockhutbaker"
                | "minecolonies:blockhutbarracks"
                | "minecolonies:blockhutbarrackstower"
                | "minecolonies:blockhutbeekeeper"
                | "minecolonies:blockhutblacksmith"
                | "minecolonies:blockhutbuilder"
                | "minecolonies:blockhutchickenherder"
                | "minecolonies:blockhutcitizen"
                | "minecolonies:blockhutcombatacademy"
                | "minecolonies:blockhutcomposter"
                | "minecolonies:blockhutconcretemixer"
                | "minecolonies:blockhutcook"
                | "minecolonies:blockhutcowboy"
                | "minecolonies:blockhutcrusher"
                | "minecolonies:blockhutdeliveryman"
                | "minecolonies:blockhutdyer"
                | "minecolonies:blockhutenchanter"
                | "minecolonies:blockhutfarmer"
                | "minecolonies:blockhutfisherman"
                | "minecolonies:blockhutfletcher"
                | "minecolonies:blockhutflorist"
                | "minecolonies:blockhutgatehouse"
                | "minecolonies:blockhutglassblower"
                | "minecolonies:blockhutgraveyard"
                | "minecolonies:blockhutguardtower"
                | "minecolonies:blockhuthospital"
                | "minecolonies:blockhutkitchen"
                | "minecolonies:blockhutlibrary"
                | "minecolonies:blockhutlumberjack"
                | "minecolonies:blockhutmechanic"
                | "minecolonies:blockhutminer"
                | "minecolonies:blockhutmysticalsite"
                | "minecolonies:blockhutnetherworker"
                | "minecolonies:blockhutplantation"
                | "minecolonies:blockhutrabbithutch"
                | "minecolonies:blockhutsawmill"
                | "minecolonies:blockhutschool"
                | "minecolonies:blockhutshepherd"
                | "minecolonies:blockhutsifter"
                | "minecolonies:blockhutsmeltery"
                | "minecolonies:blockhutstable"
                | "minecolonies:blockhutstonemason"
                | "minecolonies:blockhutstonesmeltery"
                | "minecolonies:blockhutswineherder"
                | "minecolonies:blockhuttavern"
                | "minecolonies:blockhuttownhall"
                | "minecolonies:blockhutuniversity"
                | "minecolonies:blockhutwarehouse"
                | "minecolonies:mediumquarry"
                | "minecolonies:simplequarry"
                | "minecolonies:blockpostbox"
                | "minecolonies:blockstash"
        ) {
            if !matches!(id, "minecolonies:blockpostbox" | "minecolonies:blockstash") {
                crate::blocks::configure_hut(&mut block, id == "minecolonies:blockhutgraveyard");
            }
            block.properties.hardness = Some(10.0);
            block.properties.sounds = Some("minecraft:oak_planks".into());
            block.properties.occludes = Some(false);
            // TODO(Library): crates/horizon-mod-package/src/content.rs::check_block
            // rejects the Java base class's infinite explosion resistance.
        }
        match id {
            "minecolonies:blockconstructiontape" => {
                block.properties.hardness = Some(0.0);
                block.properties.explosion_resistance = Some(0.0);
                block.properties.sounds = Some("minecraft:oak_planks".into());
                block.properties.push_reaction = Some(mod_api::PushReaction::Popped);
            }
            "minecolonies:blockhutfield" => {
                block.properties.hardness = Some(10.0);
                block.properties.explosion_resistance = Some(10.0);
                block.properties.sounds = Some("minecraft:oak_planks".into());
            }
            "minecolonies:blockhutplantationfield"
            | "minecolonies:colonysign"
            | "minecolonies:decorationcontroller" => {
                block.properties.hardness = Some(5.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.sounds = Some("minecraft:oak_planks".into());
            }
            "minecolonies:blockwaypoint" => {
                block.properties.hardness = Some(0.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.sounds = Some("minecraft:oak_planks".into());
            }
            "minecolonies:composted_dirt" => {
                block.properties.hardness = Some(5.0);
                block.properties.explosion_resistance = Some(1.0);
                block.properties.sounds = Some("minecraft:gravel".into());
            }
            "minecolonies:farmland" | "minecolonies:floodedfarmland" => {
                block.properties.hardness = Some(0.6);
                block.properties.explosion_resistance = Some(0.6);
                block.properties.sounds = Some("minecraft:gravel".into());
                block.properties.random_ticks = Some(mod_api::RandomTicks::All(true));
            }
            "minecolonies:gate_iron" | "minecolonies:gate_wood" => {
                crate::blocks::configure_gate(&mut block);
                let hardness = if id == "minecolonies:gate_iron" {
                    10.0
                } else {
                    7.0
                };
                block.properties.hardness = Some(hardness);
                block.properties.explosion_resistance = Some(hardness * 5.0);
                block.properties.sounds = Some("minecraft:oak_planks".into());
                block.properties.occludes = Some(false);
            }
            "minecolonies:bell_pepper"
            | "minecolonies:butternut_squash"
            | "minecolonies:cabbage"
            | "minecolonies:chickpea"
            | "minecolonies:corn"
            | "minecolonies:durum"
            | "minecolonies:eggplant"
            | "minecolonies:garlic"
            | "minecolonies:mint"
            | "minecolonies:nether_pepper"
            | "minecolonies:onion"
            | "minecolonies:peas"
            | "minecolonies:rice"
            | "minecolonies:soybean"
            | "minecolonies:tomato" => {
                // TODO(Library): Java AGE is 0..6, but wheat supplies 0..7;
                // crates/horizon-client/src/mod_content.rs::Plan::new rejects
                // redeclaring a template property with a different domain.
                block.properties.hardness = Some(0.0);
                block.properties.explosion_resistance = Some(0.0);
                block.properties.sounds = Some("minecraft:wheat".into());
                block.properties.push_reaction = Some(mod_api::PushReaction::Popped);
                // ItemCrop adds food properties to the block item.
                block.components.push((
                    "minecraft:food".into(),
                    Some(mod_api::Tag::compound([
                        ("nutrition", mod_api::Tag::Int(1)),
                        ("saturation", mod_api::Tag::Float(0.6_f32.to_bits())),
                    ])),
                ));
                block.components.push((
                    "minecraft:consumable".into(),
                    Some(mod_api::Tag::compound(Vec::<(&str, mod_api::Tag)>::new())),
                ));
            }
            _ => {}
        }
        if matches!(
            id,
            "minecolonies:blockconstructiontape"
                | "minecolonies:blockwaypoint"
                | "minecolonies:colonysign"
                | "minecolonies:decorationcontroller"
        ) {
            block.collision_shapes = Some(mod_api::BlockShapes {
                properties: Vec::new(),
                values: Default::default(),
                default: Some(Vec::new()),
            });
            block.properties.occludes = Some(false);
        }
        // TODO(Library): Java replaceable, forceSolidOff, isRedstoneConductor,
        // isViewBlocking and isSuffocating predicates are absent from
        // crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties
        // and crates/horizon-gameplay/src/api_values/content_declarations.rs::TryIntoEngine::try_into_engine.
        // TODO(Fork): variants only expose rendered values; compare Java state definitions
        // and inherited template properties before implementing all states and placement.
        event.blocks.push(block);
    }
}

pub(crate) fn items(event: &mut mod_api::ItemsEvent<'_>) {
    for &(id, template) in ITEMS {
        let mut item = mod_api::Item::new(id, template);
        crate::items::configure_armor(&mut item, id);
        if matches!(
            id,
            "minecolonies:chorus_bread"
                | "minecolonies:golden_bread"
                | "minecolonies:milky_bread"
                | "minecolonies:sugary_bread"
        ) {
            let (nutrition, saturation, always_eat) = match id {
                "minecolonies:chorus_bread" => (5, 20.0_f32, true),
                "minecolonies:sugary_bread" => (6, 8.4_f32, false),
                _ => (5, 6.0_f32, false),
            };
            item.components.push((
                "minecraft:food".into(),
                Some(mod_api::Tag::compound([
                    ("nutrition", mod_api::Tag::Int(nutrition)),
                    ("saturation", mod_api::Tag::Float(saturation.to_bits())),
                    ("can_always_eat", mod_api::Tag::Byte(i8::from(always_eat))),
                ])),
            ));
            let mut consumable = vec![(
                "consume_seconds",
                mod_api::Tag::Float(if always_eat { 3.2_f32 } else { 1.6_f32 }.to_bits()),
            )];
            if id == "minecolonies:sugary_bread" {
                consumable.push((
                    "on_consume_effects",
                    mod_api::Tag::List(vec![mod_api::Tag::compound([
                        ("type", mod_api::Tag::String("minecraft:apply_effects".into())),
                        ("effects", mod_api::Tag::List(vec![mod_api::Tag::compound([
                            ("id", mod_api::Tag::String("minecraft:speed".into())),
                            ("duration", mod_api::Tag::Int(600)),
                        ])])),
                    ])]),
                ));
            }
            item.components.push(("minecraft:consumable".into(), Some(mod_api::Tag::compound(consumable))));
        }
        // MineColoniesArmorMaterial multiplies 11/16/15/13 by its material factor.
        let armor_durability = match id {
            "minecolonies:pirate_hat" => Some(363),
            "minecolonies:pirate_top" => Some(528),
            "minecolonies:pirate_leggins" => Some(495),
            "minecolonies:pirate_boots" => Some(429),
            "minecolonies:pirate_cap" => Some(165),
            "minecolonies:pirate_chest" => Some(240),
            "minecolonies:pirate_legs" => Some(225),
            "minecolonies:pirate_shoes" => Some(195),
            "minecolonies:plate_armor_helmet" => Some(407),
            "minecolonies:plate_armor_chest" => Some(592),
            "minecolonies:plate_armor_legs" => Some(555),
            "minecolonies:plate_armor_boots" => Some(481),
            "minecolonies:santa_hat" => Some(5500),
            _ => None,
        };
        if let Some(durability) = armor_durability {
            item.max_stack_size = Some(1);
            item.components.push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(durability))));
            if id.starts_with("minecolonies:pirate_") {
                item.components.push((
                    "minecraft:repairable".into(),
                    Some(mod_api::Tag::compound([("items", mod_api::Tag::String("minecraft:diamond".into()))])),
                ));
            } else if id == "minecolonies:santa_hat" {
                item.components.push(("minecraft:repairable".into(), None));
            }
        }
        match id {
            "minecolonies:large_milk_bottle"
            | "minecolonies:large_soy_milk_bottle"
            | "minecolonies:large_water_bottle" => {
                item.crafting_remainder = Some("minecolonies:large_empty_bottle".into());
            }
            "minecolonies:scan_analyzer" | "minecolonies:build_goggles" => {
                item.max_stack_size = Some(1);
                item.rarity = Some(mod_api::Rarity::Uncommon);
                item.components.push(("minecraft:repairable".into(), None));
                if id == "minecolonies:build_goggles" {
                    item.components.push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(22))));
                }
            }
            "minecolonies:scepterbeekeeper"
            | "minecolonies:scepterlumberjack"
            | "minecolonies:supplycampdeployer"
            | "minecolonies:supplychestdeployer"
            | "minecolonies:banner_rally_guards" => item.max_stack_size = Some(1),
            "minecolonies:magicpotion" => item.max_stack_size = Some(16),
            "minecolonies:scepterguard"
            | "minecolonies:scepterpermission"
            | "minecolonies:spear"
            | "minecolonies:pharaoscepter" => {
                item.max_stack_size = Some(1);
                let durability = match id {
                    "minecolonies:scepterguard" | "minecolonies:scepterpermission" => 2,
                    "minecolonies:spear" => 250,
                    _ => 384,
                };
                item.components.push((
                    "minecraft:max_damage".into(),
                    Some(mod_api::Tag::Int(durability)),
                ));
            }
            _ => {}
        }
        if matches!(
            id,
            "minecolonies:sifter_mesh_diamond"
                | "minecolonies:sifter_mesh_flint"
                | "minecolonies:sifter_mesh_iron"
                | "minecolonies:sifter_mesh_string"
        ) {
            item.components.push(("minecraft:repairable".into(), None));
        }
        match id {
            "minecolonies:scroll_tp"
            | "minecolonies:scroll_area_tp"
            | "minecolonies:scroll_buff"
            | "minecolonies:scroll_guard_help"
            | "minecolonies:scroll_highlight" => item.max_stack_size = Some(16),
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
        // Java ItemFood / ItemBowlFood multiply the default 32-tick eating time by tier.
        let (food_tier, returns_bowl) = match id {
            "minecolonies:cheddar_cheese"
            | "minecolonies:feta_cheese"
            | "minecolonies:tofu"
            | "minecolonies:flatbread"
            | "minecolonies:cheese_ravioli"
            | "minecolonies:chicken_broth"
            | "minecolonies:meat_ravioli"
            | "minecolonies:mint_jelly"
            | "minecolonies:mint_tea"
            | "minecolonies:polenta"
            | "minecolonies:potato_soup"
            | "minecolonies:veggie_ravioli"
            | "minecolonies:yogurt"
            | "minecolonies:manchet_bread"
            | "minecolonies:squash_soup"
            | "minecolonies:pea_soup"
            | "minecolonies:corn_chowder"
            | "minecolonies:tortillas"
            | "minecolonies:spicy_grilled_chicken" => (1, false),
            "minecolonies:cooked_rice" => (1, true),
            "minecolonies:lembas_scone"
            | "minecolonies:muffin"
            | "minecolonies:apple_pie"
            | "minecolonies:plain_cheesecake"
            | "minecolonies:baked_salmon"
            | "minecolonies:eggdrop_soup"
            | "minecolonies:fish_n_chips"
            | "minecolonies:pierogi"
            | "minecolonies:veggie_soup"
            | "minecolonies:borscht"
            | "minecolonies:veggie_quiche"
            | "minecolonies:rice_ball"
            | "minecolonies:mutton_dinner"
            | "minecolonies:cheese_pizza"
            | "minecolonies:pepper_hummus"
            | "minecolonies:kebab"
            | "minecolonies:kimchi" => (2, false),
            "minecolonies:pottage"
            | "minecolonies:pasta_plain"
            | "minecolonies:yogurt_with_berries"
            | "minecolonies:cabochis"
            | "minecolonies:pasta_tomato"
            | "minecolonies:congee" => (2, true),
            "minecolonies:hand_pie"
            | "minecolonies:mintchoco_cheesecake"
            | "minecolonies:schnitzel"
            | "minecolonies:steak_dinner"
            | "minecolonies:fish_dinner"
            | "minecolonies:sushi_roll"
            | "minecolonies:ramen"
            | "minecolonies:fried_rice"
            | "minecolonies:eggplant_dolma"
            | "minecolonies:stuffed_pita"
            | "minecolonies:mushroom_pizza"
            | "minecolonies:pita_hummus"
            | "minecolonies:spicy_eggplant"
            | "minecolonies:stew_trencher"
            | "minecolonies:stuffed_pepper"
            | "minecolonies:tacos" => (3, false),
            "minecolonies:lamb_stew" => (3, true),
            _ => (0, false),
        };
        if food_tier != 0 {
            item.components.push(("minecraft:consumable".into(), Some(mod_api::Tag::compound([
                ("consume_seconds", mod_api::Tag::Float((1.6_f32 * food_tier as f32).to_bits())),
            ]))));
        }
        if returns_bowl {
            item.components.push(("minecraft:use_remainder".into(), Some(mod_api::Tag::compound([
                ("id", mod_api::Tag::String("minecraft:bowl".into())),
            ]))));
        }
        // TODO(Fork): port armour material attributes, food tiers/tooltips and
        // other Java item behaviour; component patches alone do not implement it.
        event.items.push(item);
    }
}

/// Whether the port declares a block item for this id.
pub(crate) fn has_block_item(id: &str) -> bool {
    BLOCKS.iter().any(|&(block, _, item)| block == id && item)
}

/// The model stores Java `ModBlocks` field names, not always registry ids.
pub(crate) fn building_block_id(java_field: &str) -> String {
    let name = match java_field {
        "blockHutHome" => "blockhutcitizen",
        "blockSimpleQuarry" => "simplequarry",
        "blockMediumQuarry" => "mediumquarry",
        other => return format!("minecolonies:{}", other.to_ascii_lowercase()),
    };
    format!("minecolonies:{name}")
}
