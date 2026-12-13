use horizon_core_api_pure::worldgen::*;

#[test]
fn same_id_different_registries_in_26_3() {
    let id = "demo:ores/tin";
    assert_eq!(ResourceKey::<ConfiguredFeature>::new(id).unwrap().data_path(), "data/demo/worldgen/feature/ores/tin.json");
    assert_eq!(ResourceKey::<PlacedFeature>::new(id).unwrap().data_path(), "data/demo/worldgen/placed_feature/ores/tin.json");
    for bad in ["tin", "demo:", ":tin", "demo:../tin", "demo:/tin", "demo:a//b", "demo:Tin", "demo:a:b"] {
        assert!(ResourceKey::<PlacedFeature>::new(bad).is_err(), "{bad}");
    }
}
