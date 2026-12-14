//! Checks against Domum Ornamentum's data. Set `DOMUM_ORNAMENTUM_SRC` to the `src` directory of
//! the Java sources; skipped otherwise.

use std::collections::BTreeSet;
use std::path::PathBuf;

use domum_ornamentum::cutter::materialized_item;
use domum_ornamentum::{
    CutterMenu, ItemStack, MaterialTextureData, SimpleRegistry, TagFiles, all_blocks, block,
    item_groups, load_recipes,
};
use serde_json::json;

/// `src/datagen/generated/domum_ornamentum` (generated data and assets).
fn root() -> Option<PathBuf> {
    std::env::var_os("DOMUM_ORNAMENTUM_SRC")
        .map(|s| PathBuf::from(s).join("datagen/generated/domum_ornamentum"))
}

/// `src/main/resources` (hand-written assets).
fn resources() -> Option<PathBuf> {
    std::env::var_os("DOMUM_ORNAMENTUM_SRC").map(|s| PathBuf::from(s).join("main/resources"))
}

/// DO's tags plus stand-ins for the vanilla and Forge tags they reference: empty, except for
/// the vanilla 1.20.1 / Forge members the default materials come from.
fn registry(root: &std::path::Path) -> SimpleRegistry {
    let mut files = TagFiles::default();
    assert!(files.load_data_dir(&root.join("data")).is_empty());
    let referenced: BTreeSet<String> = files
        .entries
        .values()
        .flatten()
        .filter(|e| e.tag && !files.entries.contains_key(&e.id))
        .map(|e| e.id.clone())
        .collect();
    assert!(referenced.contains("minecraft:planks"));
    assert!(referenced.contains("forge:stone"));
    for t in &referenced {
        let values = match t.as_str() {
            "minecraft:planks" => json!([
                "oak_planks",
                "spruce_planks",
                "dark_oak_planks",
                "acacia_planks"
            ]),
            "minecraft:logs" => json!([
                "stripped_oak_wood",
                "stripped_spruce_wood",
                "stripped_jungle_wood"
            ]),
            "minecraft:terracotta" => json!(["white_terracotta"]),
            "minecraft:stone_bricks" => json!(["stone_bricks"]),
            "forge:glass" => json!(["glass"]),
            "forge:stone" => json!(["polished_andesite"]),
            "forge:storage_blocks" => json!(["copper_block"]),
            _ => json!([]),
        };
        files.add_json(t, &json!({ "values": values })).unwrap();
    }
    let (tags, failed) =
        files.resolve(&|b| !b.starts_with("domum_ornamentum:") || block(b).is_some());
    assert!(failed.is_empty(), "{failed:?}");
    SimpleRegistry { tags }
}

#[test]
fn registry_matches_blockstates_and_lang() {
    let Some(root) = root() else { return };
    let assets = root.join("assets/domum_ornamentum");
    let hand = resources()
        .unwrap()
        .join("assets/domum_ornamentum/blockstates");
    let states: BTreeSet<String> = std::fs::read_dir(assets.join("blockstates"))
        .unwrap()
        .chain(std::fs::read_dir(hand).unwrap())
        .flatten()
        .map(|e| {
            format!(
                "domum_ornamentum:{}",
                e.path().file_stem().unwrap().to_string_lossy()
            )
        })
        .collect();
    let ids: BTreeSet<String> = all_blocks().iter().map(|b| b.id.clone()).collect();
    assert_eq!(states, ids);
    let lang: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(assets.join("lang/en_us.json")).unwrap())
            .unwrap();
    for g in item_groups().keys() {
        let key = domum_ornamentum::cutter::group_translation_key(g);
        assert!(lang.get(&key).is_some(), "{key}");
    }
}

#[test]
fn tags_hold_every_default_material() {
    let Some(root) = root() else { return };
    let reg = registry(&root);
    // Since 1.0.2xx every default material is one its tag accepts (1.0.184's oak planks
    // weren't, for fences, fence gates, stairs and all-brick blocks).
    let mut outside = BTreeSet::new();
    for b in all_blocks() {
        for c in &b.components {
            assert!(
                !reg.tags.get(&c.valid_skins).is_empty(),
                "{}",
                c.valid_skins
            );
            if !reg.tags.contains(&c.valid_skins, &c.default) {
                outside.insert(c.valid_skins.as_str());
            }
        }
    }
    assert!(outside.is_empty(), "{outside:?}");
    assert!(reg.tags.get("domum_ornamentum:default").len() > 80);
}

#[test]
fn every_variant_has_a_recipe_that_makes_it() {
    let Some(root) = root() else { return };
    let reg = registry(&root);
    let (recipes, failed) = load_recipes(&root.join("data"));
    assert!(failed.is_empty(), "{failed:?}");
    assert_eq!(recipes.len(), 82);
    for r in &recipes {
        assert!(
            block(&r.block).is_some_and(|b| b.is_textured()),
            "{} makes {}",
            r.id,
            r.block
        );
    }
    let groups = item_groups();
    let variants: usize = groups.values().map(Vec::len).sum();
    assert_eq!(variants, 82);
    let mut menu = CutterMenu::new();
    for (gi, (_, list)) in groups.iter().enumerate() {
        menu.click_button(gi, &reg).unwrap();
        for (vi, v) in list.iter().enumerate() {
            let b = block(&v.item).unwrap();
            // the defaults go into the inputs; the output must be the variant itself
            menu.click_button(groups.len() + vi, &reg).unwrap();
            let mut expected = MaterialTextureData::default();
            for (i, c) in b.components.iter().enumerate() {
                let m = if reg.tags.contains(&c.valid_skins, &c.default) {
                    c.default.clone()
                } else {
                    reg.tags.get(&c.valid_skins)[0].clone()
                };
                expected.0.insert(c.id.clone(), m.clone());
                menu.set_input(i, ItemStack::new(&m, 64), &recipes, &reg);
            }
            for i in b.components.len()..menu.inputs.len() {
                menu.set_input(i, ItemStack::empty(), &recipes, &reg);
            }
            let out = &menu.output;
            assert_eq!(out.item, v.item, "{v:?}");
            let tag = out.tag.as_ref().unwrap();
            assert_eq!(
                tag.get("type"),
                v.tag.as_ref().unwrap().get("type"),
                "{v:?}"
            );
            assert!(out.count >= 1);
            let td = out.texture_data(&|_| true).unwrap();
            assert_eq!(td, expected);
            assert_eq!(
                materialized_item(&b.id, &td).tag.unwrap()["textureData"],
                tag["textureData"]
            );
            assert_eq!(
                v.texture_data(&|_| true).unwrap(),
                MaterialTextureData::defaults(b)
            );
        }
    }
}
