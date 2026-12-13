use horizon_core_api::items::{FoodComponent, StatusEffectInstance as Effect};

pub fn orange_fruit(item: &mut mod_api::Item) {
    FoodComponent::builder().nutrition(4).saturation_modifier(1.2)
        .status_effect(Effect::new("minecraft:regeneration", 400, 1), 1.)
        .status_effect(Effect::new("minecraft:resistance", 6000, 0), 1.)
        .status_effect(Effect::new("minecraft:fire_resistance", 6000, 0), 1.)
        .status_effect(Effect::new("minecraft:absorption", 2400, 3), 1.)
        .always_edible().build().and_then(|food| food.apply(item)).expect("orange food declaration");
}
