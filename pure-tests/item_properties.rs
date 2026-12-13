use horizon_core_api_pure::item_properties::Properties;

#[test]
fn java_food_modifier_does_not_change_absolute_food_units() {
    let orange = Properties::new().food_with_modifier(4, 1.2, true);
    assert_eq!(orange, Properties::new().food(4, 9.6, true));
    assert_eq!(Properties::new().food_with_modifier(0, 0.3, false).food, Some((0, 0., false)));
    assert!(Properties::new().food_with_modifier(4, f32::MAX, false).validate().is_err());
}

#[test]
fn durability_sets_stack_size_one_and_order_remains_visible() {
    let props = Properties::new().stacks_to(32).durability(100);
    assert_eq!((props.max_stack_size, props.durability), (Some(1), Some(100)));
    let overridden = props.stacks_to(2);
    assert_eq!((overridden.max_stack_size, overridden.durability), (Some(2), Some(100)));
}

#[test]
fn optional_food_rarity_and_fire_resistance_are_retained() {
    use horizon_core_api_pure::item_properties::Rarity;
    let p = Properties::new().food(4, 0.3, true).rarity(Rarity::Rare).fire_resistant();
    assert_eq!(p.food, Some((4, 0.3, true)));
    assert_eq!(p.rarity, Some(Rarity::Rare));
    assert!(p.fire_resistant);
}

#[test]
fn invalid_component_values_and_stackable_durability_are_refused() {
    assert!(Properties::new().stacks_to(0).validate().is_err());
    assert!(Properties::new().stacks_to(100).validate().is_err());
    assert!(Properties::new().durability(0).validate().is_err());
    assert!(Properties::new().durability(u32::MAX).validate().is_err());
    assert!(Properties::new().durability(3).stacks_to(2).validate().is_err());
    assert!(Properties::new().food(2, f32::NAN, false).validate().is_err());
    assert!(Properties::new().food(u32::MAX, 1.0, false).validate().is_err());
    assert!(Properties::new().durability(3).food(2, 0.3, false).validate().is_ok());
}
