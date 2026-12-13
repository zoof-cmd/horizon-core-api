use horizon_core_api_pure::enchantments::{ItemEnchantments, Level};

#[test]
fn parses_stored_levels_and_exposes_keys() {
    let levels = ItemEnchantments::parse([
        ("minecraft:sharpness".to_owned(), Level::Integer(3)),
        ("example:effect".to_owned(), Level::Integer(255)),
    ]).unwrap();
    assert_eq!(levels.get_level("minecraft:sharpness"), 3);
    assert_eq!(levels.get_level("minecraft:unknown"), 0);
    assert_eq!(levels.size(), 2);
    assert!(!levels.is_empty());
    assert_eq!(levels.keys().collect::<Vec<_>>(), vec!["minecraft:sharpness", "example:effect"]);
}

#[test]
fn rejects_invalid_component_values_instead_of_losing_them() {
    for level in [Level::Integer(0), Level::Integer(-1), Level::Integer(256), Level::Invalid] {
        assert!(ItemEnchantments::parse([("minecraft:x".to_owned(), level)]).is_err());
    }
    assert!(ItemEnchantments::parse([("x".to_owned(), Level::Integer(1)), ("x".to_owned(), Level::Integer(2))]).is_err());
    assert!(ItemEnchantments::parse([]).unwrap().is_empty());
}

#[test]
fn upgrade_never_lowers_an_existing_level() {
    let mut levels = ItemEnchantments::parse([("minecraft:x".to_owned(), Level::Integer(3))]).unwrap();
    levels.upgrade("minecraft:x", 1).unwrap();
    assert_eq!(levels.get_level("minecraft:x"), 3);
    levels.upgrade("minecraft:x", 5).unwrap();
    assert_eq!(levels.get_level("minecraft:x"), 5);
    assert!(levels.upgrade("minecraft:x", 0).is_err());
    assert!(levels.upgrade("minecraft:x", 256).is_err());
}
