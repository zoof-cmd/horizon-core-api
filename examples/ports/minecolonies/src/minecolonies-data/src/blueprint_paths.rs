//! Where MineColonies finds a building's blueprints: `BlueprintMapping` (styles and hut paths of
//! the old structure system), `Utils.getBlueprintLevel` and the level swap of work orders.

use std::collections::HashMap;
use std::sync::OnceLock;

const FOLDERS_TO_HUTS: &[(&str, &[&str])] = &[
    (
        "agriculture/horticulture",
        &["composter", "farmer", "florist", "plantation"],
    ),
    (
        "agriculture/husbandry",
        &[
            "beekeeper",
            "chickenherder",
            "cowboy",
            "fisherman",
            "rabbithutch",
            "shepherd",
            "swineherder",
        ],
    ),
    ("craftsmanship/carpentry", &["fletcher", "sawmill"]),
    (
        "craftsmanship/luxury",
        &["alchemist", "baker", "concretemixer", "dyer", "glassblower"],
    ),
    (
        "craftsmanship/masonry",
        &["crusher", "sifter", "stonemason", "stonesmeltery"],
    ),
    (
        "craftsmanship/metallurgy",
        &["blacksmith", "mechanic", "smeltery"],
    ),
    ("craftsmanship/storage", &["deliveryman", "warehouse"]),
    ("education", &["library", "school", "university"]),
    (
        "fundamentals",
        &[
            "builder",
            "residence",
            "cook",
            "hospital",
            "lumberjack",
            "miner",
            "tavern",
            "townhall",
        ],
    ),
    (
        "military",
        &[
            "archery",
            "barracks",
            "barrackstower",
            "combatacademy",
            "guardtower",
        ],
    ),
    (
        "mystic",
        &["enchanter", "netherworker", "mysticalsite", "graveyard"],
    ),
    (
        "infrastructure/mineshafts",
        &["simplequarry", "mediumquarry"],
    ),
];

/// Old style names → structure pack names.
const STYLES: &[(&str, &str)] = &[
    ("medievaloak", "Medieval Oak"),
    ("medievalspruce", "Medieval Spruce"),
    ("medievaldarkoak", "Medieval Dark Oak"),
    ("medievalbirch", "Medieval Birch"),
    ("caledonia", "Caledonia"),
    ("darkoak", "Dark Oak Treehouse"),
    ("fortress", "Fortress"),
    ("birch", "Urban Birch"),
    ("jungle", "Jungle Treehouse"),
    ("lostcity", "Lost Mesa City"),
    ("incan", "Incan"),
    ("nordic", "Nordic Spruce"),
    ("sandstone", "Desert Oasis"),
    ("spacewars", "Spacewars"),
    ("warped", "Warped Netherlands"),
    ("truedwarven", "Stalactite Caves"),
    ("stone", "Minecolonies Original"),
    ("acacia", "Urban Savanna"),
    ("wooden", "Minecolonies Original"),
    ("asian", "Pagoda"),
    ("asianalternative", "Pagoda"),
    ("fortressalternative", "Fortress"),
    ("junglealternative", "Jungle Treehouse"),
    ("woodalternative", "Minecolonies Original"),
    ("stonealternative", "Minecolonies Original"),
    ("medievaloakalternative", "Medieval Oak"),
    ("medievalsprucealternative", "Medieval Spruce"),
    ("medievaldarkoakalternative", "Medieval Dark Oak"),
    ("medievalbirchalternative", "Medieval Birch"),
    ("caledoniaalternative", "Caledonia"),
];

/// Styles given the plain hut paths; `medievaldarkoeak` is misspelt in Java and kept.
const PLAIN_STYLES: &[&str] = &[
    "medievaloak",
    "medievalspruce",
    "medievaldarkoak",
    "medievalbirch",
    "asian",
    "wooden",
    "stone",
    "spacewars",
    "sandstone",
    "nordic",
    "medievaldarkoeak",
    "lostcity",
    "jungle",
    "incan",
    "fortress",
    "darkoak",
    "caledonia",
    "birch",
    "acacia",
    "",
];

/// Styles whose huts use the `alt<hut>` paths.
const ALT_STYLES: &[&str] = &[
    "medievalbirchalternative",
    "medievaloakalternative",
    "medievaldarkoakalternative",
    "medievalsprucealternative",
    "fortressalternative",
    "asianalternative",
];

fn path_mapping() -> &'static HashMap<String, String> {
    static MAP: OnceLock<HashMap<String, String>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for style in PLAIN_STYLES {
            for (folder, huts) in FOLDERS_TO_HUTS {
                for hut in *huts {
                    m.insert(format!("{style}:{hut}"), format!("{folder}/{hut}"));
                }
            }
        }
        for style in ALT_STYLES {
            for (folder, huts) in FOLDERS_TO_HUTS {
                for hut in *huts {
                    m.insert(format!("{style}:{hut}"), format!("{folder}/alt{hut}"));
                }
            }
        }
        for (k, v) in [
            (":home", "fundamentals/residence"),
            (":citizen", "fundamentals/residence"),
            ("woodalternative:citizen", "fundamentals/altresidence"),
            (
                "woodalternative:shepherd",
                "agriculture/husbandry/shepherdalt",
            ),
            (
                "woodalternative:deliveryman",
                "craftsmanship/storage/deliverymanalt",
            ),
            (
                "woodalternative:warehouse",
                "craftsmanship/storage/warehousealt",
            ),
            (
                "junglealternative:farmer",
                "agriculture/horticulture/farmeralt",
            ),
            (
                "caledoniaalternative:farmer",
                "agriculture/horticulture/farmeralt",
            ),
            ("caledoniaalternative:guardtower", "military/guardtoweralt"),
        ] {
            m.insert(k.into(), v.into());
        }
        m
    })
}

/// `BlueprintMapping.getStyleMapping`: an old style's pack name, or the key itself.
pub fn style_mapping(key: &str) -> &str {
    STYLES
        .iter()
        .find(|(k, _)| *k == key)
        .map_or(key, |(_, v)| v)
}

/// `BlueprintMapping.getPathMapping`: the hut's folder path in a style, falling back to the
/// style-less entry; `None` (Java's `null`) for unknown huts.
pub fn path_mapping_for(style: &str, hut: &str) -> Option<&'static str> {
    let m = path_mapping();
    m.get(&format!("{style}:{hut}"))
        .or_else(|| m.get(&format!(":{hut}")))
        .map(String::as_str)
}

/// `getPathMapping(style, hut) + level + ".blueprint"`, as the hut block and building use it.
/// Java concatenates `null` for an unknown hut, giving `null1.blueprint`.
pub fn hut_blueprint_path(style: &str, hut: &str, level: i32) -> String {
    format!(
        "{}{level}.blueprint",
        path_mapping_for(style, hut).unwrap_or("null")
    )
}

/// `Utils.getBlueprintLevel`: the last digit of the name (every `.blueprint` removed), or `-1`.
pub fn blueprint_level(name: &str) -> i32 {
    name.replace(".blueprint", "")
        .chars()
        .last()
        .and_then(|c| c.to_digit(10))
        .map_or(-1, |d| d as i32)
}

/// `WorkOrderBuilding.create`: the building's path with its last character (the level digit)
/// replaced by `level`. Empty paths throw in Java (`substring(0, -1)`); here `None`.
pub fn path_for_level(path: &str, level: i32) -> Option<String> {
    let mut s = path.replace(".blueprint", "");
    s.pop()?;
    Some(format!("{s}{level}.blueprint"))
}

/// `BuildingUtils.getRotationFromBlueprint`'s fallback: a level-0 path is looked up as level 1.
pub fn level_zero_fallback(path: &str) -> Option<String> {
    path.ends_with("0.blueprint")
        .then(|| path.replacen("0.blueprint", "1.blueprint", usize::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mappings() {
        assert_eq!(style_mapping("acacia"), "Urban Savanna");
        assert_eq!(style_mapping("Shire"), "Shire");
        assert_eq!(
            path_mapping_for("", "builder"),
            Some("fundamentals/builder")
        );
        assert_eq!(
            path_mapping_for("acacia", "home"),
            Some("fundamentals/residence")
        );
        assert_eq!(
            path_mapping_for("fortressalternative", "farmer"),
            Some("agriculture/horticulture/altfarmer")
        );
        assert_eq!(
            path_mapping_for("caledoniaalternative", "farmer"),
            Some("agriculture/horticulture/farmeralt")
        );
        // styles without their own entries fall back to the style-less ones
        assert_eq!(
            path_mapping_for("caledoniaalternative", "baker"),
            Some("craftsmanship/luxury/baker")
        );
        assert_eq!(path_mapping_for("acacia", "nope"), None);
        assert_eq!(
            path_mapping_for("medievaldarkoeak", "baker"),
            Some("craftsmanship/luxury/baker")
        );
        assert_eq!(
            hut_blueprint_path("", "townhall", 1),
            "fundamentals/townhall1.blueprint"
        );
        assert_eq!(hut_blueprint_path("", "nope", 1), "null1.blueprint");
    }

    #[test]
    fn levels() {
        assert_eq!(blueprint_level("fundamentals/builder3.blueprint"), 3);
        assert_eq!(blueprint_level("decorations/well"), -1);
        assert_eq!(
            path_for_level("fundamentals/builder3.blueprint", 4).as_deref(),
            Some("fundamentals/builder4.blueprint")
        );
        assert_eq!(path_for_level("", 1), None);
        assert_eq!(
            level_zero_fallback("x/builder0.blueprint").as_deref(),
            Some("x/builder1.blueprint")
        );
        assert_eq!(level_zero_fallback("x/builder2.blueprint"), None);
    }
}
