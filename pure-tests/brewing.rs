use horizon_core_api_pure::brewing::BrewingRecipeRegistry;
use serde_json::Value;

#[test]
fn potion_mix_produces_engine_recipes_for_each_bottle_kind() {
    let mut r = BrewingRecipeRegistry::default();
    r.add_mix("mymod:swift", "minecraft:water", "minecraft:sugar", "minecraft:swiftness").unwrap();
    let files = r.into_files();
    assert_eq!(files.len(), 3);
    for (path, bytes) in files {
        let json: Value = serde_json::from_slice(&bytes).unwrap();
        let kind = json["input"]["item"].as_str().unwrap();
        assert!(path.starts_with("recipe/mymod:brewing/swift_"));
        assert_eq!(json["type"], "minecraft:brewing");
        assert_eq!(json["input"]["potion_contents"]["potions"], "minecraft:water");
        assert_eq!(json["reagent"]["item"], "minecraft:sugar");
        assert_eq!(json["output"]["id"], kind);
        assert_eq!(json["output"]["components"]["minecraft:potion_contents"]["potion"], "minecraft:swiftness");
    }
}

#[test]
fn invalid_or_duplicate_ids_leave_the_registry_unchanged() {
    let mut r = BrewingRecipeRegistry::default();
    assert!(r.add_mix("x:nested/name", "minecraft:water", "minecraft:sugar", "minecraft:awkward").is_err());
    assert!(r.add_mix("x:name", "bad", "minecraft:sugar", "minecraft:awkward").is_err());
    r.add_mix("x:name", "minecraft:water", "minecraft:sugar", "minecraft:awkward").unwrap();
    assert!(r.add_mix("x:name", "minecraft:water", "minecraft:sugar", "minecraft:awkward").is_err());
    assert_eq!(r.into_files().len(), 3);
}
