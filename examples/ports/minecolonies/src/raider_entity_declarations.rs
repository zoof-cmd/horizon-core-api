use serde_json::Value;
use std::{fs, path::Path};

#[test]
fn java_raider_and_camp_entity_ids_have_declared_base_attributes() {
    let ids = [
        "barbarian", "archerbarbarian", "chiefbarbarian",
        "pirate", "archerpirate", "chiefpirate",
        "mummy", "archermummy", "pharao",
        "amazon", "amazonspearman", "amazonchief",
        "shieldmaiden", "norsemenarcher", "norsemenchief",
        "drownedpirate", "drownedarcherpirate", "drownedchiefpirate",
    ];
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data/minecolonies/horizon/entity_type");
    for id in ids {
        for name in [id.to_string(), format!("camp{id}")] {
            let raw = fs::read_to_string(dir.join(format!("{name}.json"))).unwrap();
            let value: Value = serde_json::from_str(&raw).unwrap();
            assert_eq!(value["template"], "minecraft:zombie", "{name}");
            assert_eq!(value["attributes"]["minecraft:max_health"], 20.0, "{name}");
            assert_eq!(value["attributes"]["minecraft:armor"], 0.0, "{name}");
            assert_eq!(value["attributes"]["minecraft:movement_speed"], 0.25, "{name}");
            assert_eq!(value["attributes"]["minecraft:follow_range"], 70.0, "{name}");
            assert_eq!(value["attributes"]["minecraft:attack_damage"], 2.0, "{name}");
        }
    }
}
