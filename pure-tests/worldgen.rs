use horizon_core_api_pure::worldgen::*;

#[test]
fn copper_pack_links_modifier_to_placement_and_native_schema() {
    use horizon_core_api_pure::bedrock::json::{parse, Value};
    fn field<'a>(value: &'a Value, name: &str) -> &'a Value {
        let Value::Object(fields) = value else { panic!("expected object") };
        &fields.iter().find(|(key, _)| key == name).unwrap().1
    }
    let modifier = parse(include_str!("../examples/consumer/data/hca_consumer/neoforge/biome_modifier/add_copper_seam.json")).unwrap();
    let placement = parse(include_str!("../examples/consumer/data/hca_consumer/worldgen/placed_feature/copper_seam.json")).unwrap();
    let feature = parse(include_str!("../examples/consumer/data/hca_consumer/worldgen/feature/copper_seam.json")).unwrap();
    assert_eq!(field(&modifier, "features"), field(&placement, "feature"));
    assert_eq!(field(&placement, "feature"), &Value::String("hca_consumer:copper_seam".into()));
    assert_eq!(field(&feature, "type"), &Value::String("hca_consumer:seam".into()));
    assert!(matches!(field(&feature, "size"), Value::Number(n) if (1.0..=8.0).contains(n) && n.fract() == 0.));
    let Value::Array(steps) = field(&placement, "placement") else { panic!("missing modifiers") };
    assert_eq!(field(steps.last().unwrap(), "type"), &Value::String("minecraft:biome".into()));
}

#[test]
fn dimension_keys_and_non_finite_destinations() {
    let level = ResourceKey::<Level>::new("demo:moon").unwrap();
    assert_eq!(level.data_path(), "data/demo/dimension/moon.json");
    assert_eq!(ResourceKey::<DimensionType>::new(level.location()).unwrap().data_path(), "data/demo/dimension_type/moon.json");
    assert!(finite_destination([-42.5, 0., 1.], None));
    assert!(!finite_destination([1., f64::INFINITY, 0.], None));
    assert!(!finite_destination([0.; 3], Some([0., f32::NAN])));
}

#[test]
fn templates_keep_absolute_order_and_stop_after_failed_write() {
    let key = ResourceKey::<StructureTemplate>::new("demo:huts/red").unwrap();
    assert_eq!(key.data_path(), "data/demo/structure/huts/red.nbt");
    let mut seen = Vec::new();
    let result = place_snapshot([10, -7, 6, 5], |x| {
        seen.push(x);
        if x == 6 { Err("unloaded") } else { Ok(true) }
    });
    assert_eq!(result, Err("unloaded"));
    assert_eq!(seen, [10, -7, 6]);
    assert_eq!(place_snapshot([false, true, true], Ok::<_, ()>), Ok(2));
}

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
