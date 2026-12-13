use horizon_core_api_pure::abilities::{ItemAbility, ItemAbilities, ToolActions};

#[test]
fn names_are_case_sensitive_and_old_names_are_aliases() {
    assert_eq!(ItemAbilities::SHIELD_BLOCK.name(), "shield_block");
    assert_eq!(ToolActions::SHEARS_HARVEST, ItemAbilities::SHEARS_HARVEST);
    assert_ne!(ItemAbility("Shears_carve"), ItemAbilities::SHEARS_CARVE);
    assert_eq!(ItemAbility("example_chop").name(), "example_chop");
}
