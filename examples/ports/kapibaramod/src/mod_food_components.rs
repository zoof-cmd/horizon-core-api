use horizon_core_api::items::{Properties, set_component};
use mod_api::{Item, Tag};

pub fn orange_fruit(item: &mut Item) {
    Properties::new().food_with_modifier(4, 1.2, true).apply(item).expect("fixed orange food values");
    let effects = [
        ("minecraft:regeneration", 400, 1),
        ("minecraft:resistance", 6000, 0),
        ("minecraft:fire_resistance", 6000, 0),
        ("minecraft:absorption", 2400, 3),
    ].into_iter().map(|(id, duration, amplifier)| Tag::compound([
        ("id", Tag::String(id.into())),
        ("duration", Tag::Int(duration)),
        ("amplifier", Tag::Int(amplifier)),
    ])).collect();
    let apply = Tag::compound([
        ("type", Tag::String("minecraft:apply_effects".into())),
        ("effects", Tag::List(effects)),
    ]);
    set_component(item, "minecraft:consumable", Tag::compound([
        ("on_consume_effects", Tag::List(vec![apply])),
    ]));
}
