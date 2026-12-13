use horizon_core_api_pure::item_properties::Properties;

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
