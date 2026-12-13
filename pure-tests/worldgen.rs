use horizon_core_api_pure::worldgen::*;

#[test]
fn biome_selection_preserves_tag_references_for_pack_resolution() {
    let ids = ["#minecraft:is_overworld", "demo:forest"];
    assert_eq!(BiomeSelector::matching(ids).unwrap().into_ids(), ids);
    assert!(BiomeSelector::matching([]).is_err());
    assert!(BiomeSelector::matching(["##demo:forest"]).is_err());
}

#[test]
fn same_id_different_registries_in_26_3() {
    let id = "demo:ores/tin";
    assert_eq!(ResourceKey::<ConfiguredFeature>::new(id).unwrap().data_path(), "data/demo/worldgen/feature/ores/tin.json");
    assert_eq!(ResourceKey::<PlacedFeature>::new(id).unwrap().data_path(), "data/demo/worldgen/placed_feature/ores/tin.json");
    for bad in ["tin", "demo:", ":tin", "demo:../tin", "demo:/tin", "demo:a//b", "demo:Tin", "demo:a:b"] {
        assert!(ResourceKey::<PlacedFeature>::new(bad).is_err(), "{bad}");
    }
}
