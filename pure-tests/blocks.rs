use horizon_core_api_pure::blocks::*;

#[test]
fn limits_and_canonical_spelling() {
    assert_eq!(IntegerProperty::create("age", 3, 3), Err(PropertyError::Range));
    let age = IntegerProperty::create("age", 1, 3).unwrap();
    assert_eq!(age.values(), ["1", "2", "3"]);
    for invalid in ["0", "01", "4", "-1"] { assert!(!age.accepts(invalid)); }
}

#[test]
fn states_are_independent_and_properties_have_domains() {
    let mut def = StateDefinition::default();
    let facing = BlockStateProperties::HORIZONTAL_FACING;
    def.add(facing, "north").unwrap();
    assert_eq!(def.add(BlockStateProperties::FACING, "up"), Err(PropertyError::Duplicate));
    let base = def.default_block_state();
    assert!(base.clone().set_value(facing, "up").is_err());
    assert!(base.clone().set_value(BlockStateProperties::FACING, "up").is_err());
    let east = base.clone().set_value(facing, "east").unwrap();
    assert_eq!(east.get_value(facing), Some("east"));
    assert_eq!(base.get_value(facing), Some("north"));
}

#[test]
fn invalid_defaults_leave_no_entry() {
    let mut def = StateDefinition::default();
    assert_eq!(def.add(BooleanProperty::create("Bad"), true), Err(PropertyError::Name));
    let lit = BlockStateProperties::LIT;
    assert_eq!(def.add(lit, "yes"), Err(PropertyError::Value));
    def.add(lit, false).unwrap();
    assert_eq!(def.default_block_state().set_value(lit, true).unwrap().get_value(lit), Some("true"));
}
