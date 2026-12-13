use mod_api::{Item, ItemsEvent};
use crate::mod_food_components;

pub const ORANGE_FRUIT: &str = "kapibaramod:orange_fruit";

pub fn register_mod_items(event: &mut ItemsEvent<'_>) {
    let mut orange = Item::new(ORANGE_FRUIT, "minecraft:apple");
    mod_food_components::orange_fruit(&mut orange);
    event.items.push(orange);
}
