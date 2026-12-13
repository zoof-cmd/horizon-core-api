//! Item behavior and item declaration helpers over the SDK.
/// SDK's item-scoped behavior trait; implement it with `#[mod_api::horizon_part]`.
pub use mod_api::ItemPart as Item;
pub use crate::pure::item_properties::Properties;

/// Attach an item behavior in the consumer's own registration hook.
pub fn register<P: Item>(registrar: &mut dyn mod_api::Registrar, id: &str, item: P) {
    let key = registrar.item_key(id);
    registrar.item_part(key, item);
}

impl Properties {
    /// Apply to an SDK declaration; SDK admission validates the resulting values.
    pub fn apply(&self, item: &mut mod_api::Item) -> Result<(), &'static str> {
        if self.durability.is_some_and(|n| n == 0 || n > i32::MAX as u32) {
            return Err("durability must fit a positive signed integer");
        }
        if self.max_stack_size.is_some_and(|n| n == 0 || n > 99) {
            return Err("stack size must be between 1 and 99");
        }
        if self.durability.is_some() && self.max_stack_size != Some(1) {
            return Err("durable items must have stack size 1");
        }
        item.max_stack_size = self.max_stack_size;
        if let Some(damage) = self.durability {
            item.components.retain(|(id, _)| id != "minecraft:max_damage");
            item.components.push(("minecraft:max_damage".into(), Some(mod_api::Tag::Int(damage as i32))));
        }
        Ok(())
    }
}
