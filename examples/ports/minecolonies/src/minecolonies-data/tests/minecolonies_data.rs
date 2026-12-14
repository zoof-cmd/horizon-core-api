//! Checks against MineColonies' own data. Run with
//! `MINECOLONIES_RESOURCES=<minecolonies>/src/main/resources`; skipped otherwise.

use std::path::PathBuf;

use minecolonies_data::datapack;
use minecolonies_data::names::NameStyles;
use minecolonies_data::rand::JavaRandom;

fn resources() -> Option<PathBuf> {
    std::env::var_os("MINECOLONIES_RESOURCES").map(PathBuf::from)
}

#[test]
fn name_styles() {
    let Some(root) = resources() else { return };
    let styles = NameStyles::from_json(&datapack::read(&[&root], "citizennames").unwrap());
    assert!(styles.errors.is_empty(), "{:?}", styles.errors);
    assert_eq!(styles.styles.len(), 22);
    assert!(
        styles.get("no-such-style").is_some(),
        "falls back to default"
    );
    let mut r = JavaRandom::new(1234);
    for (id, s) in &styles.styles {
        let mut names = std::collections::BTreeSet::new();
        for i in 0..200 {
            let n = s.generate(&mut r, i % 2 == 0, &|n| names.contains(n));
            assert!(!n.is_empty(), "{id}");
            names.insert(n);
        }
        // With hundreds of combinations, 200 names should all differ.
        assert_eq!(names.len(), 200, "{id}");
        let a: Vec<&String> = names.iter().take(2).collect();
        let child = s.generate_child(&mut r, true, a[0], a[1], &|_| false);
        assert!(!child.is_empty(), "{id}");
    }
}

/// Crafter recipes: generated ones need `MINECOLONIES_DATA=<minecolonies>/src/datagen/generated/minecolonies`
/// (research ids are checked against the research tree there), the lumberjack templates come
/// from `MINECOLONIES_RESOURCES`.
#[test]
fn crafter_recipes() {
    use minecolonies_data::recipes::{CustomRecipeManager, ItemLookup};
    let (Some(res), Some(generated)) = (
        resources(),
        std::env::var_os("MINECOLONIES_DATA").map(PathBuf::from),
    ) else {
        return;
    };
    let files = datapack::read(&[&generated, &res], "crafterrecipes").unwrap();
    assert_eq!(files.len(), 163);
    let mut m = CustomRecipeManager::from_json(&files);
    assert!(m.errors.is_empty(), "{:?}", m.errors);
    assert_eq!(m.len(), 161);
    assert_eq!(m.pending_templates().count(), 2);

    // Every input and output is a real id, every research id is a research or an effect.
    let tree = minecolonies_research::GlobalResearchTree::from_json(
        &minecolonies_research::read_datapacks(&[&generated]).unwrap(),
    );
    let research: std::collections::BTreeSet<&str> = tree.all().map(|r| r.id.as_str()).collect();
    for r in m.recipes.values().flat_map(|c| c.values()) {
        for id in r.research_ids.iter().chain(&r.excluded_research_ids) {
            assert!(
                research.contains(id.as_str()) || tree.effect_categories.contains_key(id),
                "{}: unknown research {id}",
                r.id
            );
        }
        assert!(!r.inputs.is_empty(), "{}", r.id);
        assert!(
            r.outputs().next().is_some() || r.loot_table.is_some(),
            "{}: no output",
            r.id
        );
        assert!(r.min_building_level <= r.max_building_level, "{}", r.id);
    }

    assert_eq!(m.recipes_for("baker_crafting").len(), 19);
    assert_eq!(m.recipes_for("baker_smelting").len(), 6);
    assert_eq!(m.recipes.len(), 16);
    assert!(!m.by_output("minecraft:bread").is_empty());

    // Templates with a few vanilla logs.
    struct Logs;
    const LOGS: &[&str] = &[
        "oak_log",
        "stripped_oak_log",
        "oak_wood",
        "stripped_oak_wood",
        "crimson_stem",
        "stripped_crimson_stem",
        "crimson_hyphae",
        "stripped_crimson_hyphae",
    ];
    impl ItemLookup for Logs {
        fn item_exists(&self, id: &str) -> bool {
            id.strip_prefix("minecraft:")
                .is_some_and(|p| LOGS.contains(&p))
        }
        fn tag_items(&self, tag: &str) -> Vec<String> {
            assert_eq!(tag, "minecraft:logs");
            LOGS.iter().map(|p| format!("minecraft:{p}")).collect()
        }
    }
    m.resolve_templates(&Logs);
    assert!(m.errors.is_empty(), "{:?}", m.errors);
    let lj: Vec<String> = m
        .recipes_for("lumberjack_custom")
        .iter()
        .map(|r| r.id.clone())
        .collect();
    // Bamboo block (plain recipe) + oak log + crimson stem; stripped and wood forms are filtered out.
    assert_eq!(lj.len(), 3, "{lj:?}");
    let oak = m.recipes["lumberjack_custom"]
        .values()
        .find(|r| r.id.ends_with("/minecraft/oak_log"))
        .unwrap();
    let alts: Vec<&str> = oak.alternates.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        alts,
        [
            "minecraft:stripped_oak_log",
            "minecraft:oak_wood",
            "minecraft:stripped_oak_wood"
        ]
    );
    assert_eq!(oak.tool, "minecolonies:axe");
}

#[test]
fn colony_lists() {
    use minecolonies_data::colony::{DamageType, Diseases, RecruitCosts, StudyItems};
    let (Some(res), Some(generated)) = (
        resources(),
        std::env::var_os("MINECOLONIES_DATA").map(PathBuf::from),
    ) else {
        return;
    };
    let roots = [generated.as_path(), res.as_path()];

    let d = Diseases::from_json(&datapack::read(&roots, "colony/diseases").unwrap());
    assert!(d.errors.is_empty(), "{:?}", d.errors);
    assert_eq!(d.diseases.len(), 3);
    assert!(
        d.diseases
            .iter()
            .all(|x| x.rarity > 0 && !x.cure_items.is_empty())
    );

    let c = RecruitCosts::from_json(&datapack::read(&roots, "colony/recruitment_items").unwrap());
    assert!(c.errors.is_empty(), "{:?}", c.errors);
    assert_eq!(c.by_rarity.values().map(Vec::len).sum::<usize>(), 52);
    // Every tavern level (1..=3) always finds a cost.
    let mut r = JavaRandom::new(9);
    for level in 1..=3 {
        for _ in 0..1000 {
            assert!(c.random(level, &mut r).is_some());
        }
    }

    let s = StudyItems::from_json(&datapack::read(&roots, "study_items").unwrap());
    assert!(s.warnings.is_empty(), "{:?}", s.warnings);
    assert!(s.is_study_item("minecraft:paper") && s.is_study_item("minecraft:book"));

    let dt = datapack::read(&roots, "damage_type").unwrap();
    assert_eq!(dt.len(), 47);
    for (id, v) in &dt {
        DamageType::parse(v).unwrap_or_else(|e| panic!("{id}: {e}"));
    }
}

#[test]
fn tags() {
    use minecolonies_data::tags::TagLoader;
    let (Some(res), Some(generated)) = (
        resources(),
        std::env::var_os("MINECOLONIES_DATA").map(PathBuf::from),
    ) else {
        return;
    };
    let mut l = TagLoader::default();
    l.add_pack(&generated).unwrap();
    l.add_pack(&res).unwrap();
    assert!(l.errors.is_empty(), "{:?}", l.errors);

    // Tags of vanilla and other mods are not in these packs: treat them as existing and empty.
    let ours = |id: &str| id.starts_with("minecolonies:") || id.starts_with("structurize:");
    let external = |id: &str| (!ours(id)).then(Vec::new);
    let mut total = 0;
    for registry in l.tags.keys() {
        let (tags, failed) = l.resolve(registry, &|_| true, &external);
        assert!(failed.is_empty(), "{registry}: {failed:?}");
        total += tags
            .keys()
            .filter(|t| l.tags[registry].contains_key(*t))
            .count();
    }
    // 130 files, `entity_type` `allowinteract` is in both packs, so 129 distinct tags.
    assert_eq!(total, 129);
    let (items, _) = l.resolve("item", &|_| true, &external);
    assert!(items.values().any(|v| !v.is_empty()));
}

#[test]
fn visitors() {
    use minecolonies_data::visitors::CustomVisitors;
    let Some(res) = resources() else { return };
    let v = CustomVisitors::from_json(&datapack::read(&[&res], "visitors").unwrap());
    assert!(v.errors.is_empty(), "{:?}", v.errors);
    assert_eq!(v.visitors.len(), 29);
    assert!(
        v.visitors
            .iter()
            .all(|x| x.chance > 0.0 && x.chance < 1.0 && x.recruit_cost.is_some())
    );
    // With chances around 0.1 %, most tavern visitors stay ordinary.
    let mut r = JavaRandom::new(4);
    let special = (0..10_000).filter(|_| v.roll(&mut r).is_some()).count();
    assert!(special < 2_000, "{special}");
}
