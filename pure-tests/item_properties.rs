use horizon_core_api_pure::item_properties::Properties;
#[path = "../examples/ports/kapibaramod/src/groups.rs"]
mod kapibara;

#[test]
fn creative_tabs_match_shipped_order_and_escape_titles() {
    use horizon_core_api_pure::{bedrock::json::parse, item_group::FabricItemGroup};
    let files = [
        include_str!("../examples/ports/kapibaramod/data/kapibaramod/horizon/creative_tab/orange_items.json"),
        include_str!("../examples/ports/kapibaramod/data/kapibaramod/horizon/creative_tab/orangewood_blocks.json"),
    ];
    for (json, file) in kapibara::groups().iter().zip(files) {
        assert_eq!(parse(json).unwrap(), parse(file).unwrap());
    }
    let tab = FabricItemGroup::builder().display_name("A \"tab\"\n\\").icon("a:b").build().unwrap();
    assert!(parse(&tab).is_ok());
    assert!(FabricItemGroup::builder().build().is_err());
}

#[test]
fn food_rolls_are_independent_ordered_and_bounded() {
    use horizon_core_api_pure::item_properties::{FoodComponent, StatusEffectInstance};
    let a = StatusEffectInstance::new("minecraft:regeneration", 400, 1);
    let b = StatusEffectInstance::new("minecraft:resistance", 6000, 0);
    let food = FoodComponent::builder().saturation_modifier(1.2).nutrition(4).always_edible()
        .effect(a.clone(), 0.1).status_effect(b.clone(), 1.).build().unwrap();
    assert_eq!(food.properties().food, Some((4, 9.6, true)));
    assert_eq!(food.effects(), &[(a.clone(), 0.1), (b, 1.)]);
    for p in [-0.1, 1.1, f32::NAN] {
        assert!(FoodComponent::builder().effect(a.clone(), p).build().is_err());
    }
}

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
