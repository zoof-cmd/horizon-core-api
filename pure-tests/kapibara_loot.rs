use serde_json::Value;

#[test]
fn block_loot_uses_26_3_condition_codec_and_drops_its_block() {
    for (name, json) in [
        ("orangewood_wood", include_str!("../examples/ports/kapibaramod/data/kapibaramod/loot_table/blocks/orangewood_wood.json")),
        ("orangewood_log", include_str!("../examples/ports/kapibaramod/data/kapibaramod/loot_table/blocks/orangewood_log.json")),
        ("stripped_orangewood_wood", include_str!("../examples/ports/kapibaramod/data/kapibaramod/loot_table/blocks/stripped_orangewood_wood.json")),
        ("stripped_orangewood_log", include_str!("../examples/ports/kapibaramod/data/kapibaramod/loot_table/blocks/stripped_orangewood_log.json")),
        ("orangewood_planks", include_str!("../examples/ports/kapibaramod/data/kapibaramod/loot_table/blocks/orangewood_planks.json")),
    ] {
        let table: Value = serde_json::from_str(json).unwrap();
        let pool = &table["pools"][0];
        assert_eq!(table["type"], "minecraft:block", "{name}");
        assert_eq!(pool["rolls"], 1, "{name}");
        assert_eq!(pool["condition"]["type"], "minecraft:survives_explosion", "{name}");
        assert_eq!(pool["entries"][0]["type"], "minecraft:item", "{name}");
        assert_eq!(pool["entries"][0]["name"], format!("kapibaramod:{name}"));
    }
}
