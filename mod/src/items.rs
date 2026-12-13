//! Item stack operations backed by the SDK's effective component and item rules.
use mod_api::{ComponentId, Host, ItemResource, ItemStack, Tag};

/// Java-shaped operations on the SDK stack. Values depend on the host's registry.
pub trait ItemStackExt {
    fn is_damageable(&self, host: &dyn Host) -> bool;
    /// Effective `minecraft:max_damage`, including stack overrides and removals.
    fn get_max_damage(&self, host: &dyn Host) -> Option<u32>;
    /// Numeric stack override; unlike an effective component read this defaults to zero.
    fn get_damage_value(&self) -> u32;
    /// The game validates the damage against the effective maximum on write-back.
    fn set_damage_value(&mut self, damage: u32);
    fn is_valid_repair_item(&self, host: &dyn Host, material: &ItemStack) -> bool;
}

impl ItemStackExt for ItemStack {
    fn is_damageable(&self, host: &dyn Host) -> bool {
        ItemResource::of(self).damageable(host)
    }
    fn get_max_damage(&self, host: &dyn Host) -> Option<u32> {
        let id = ComponentId::new("minecraft:max_damage")?;
        match ItemResource::of(self).value(host, &id)? {
            Tag::Int(n) => u32::try_from(n).ok(),
            Tag::Long(n) => u32::try_from(n).ok(),
            _ => None,
        }
    }
    fn get_damage_value(&self) -> u32 { self.damage() }
    fn set_damage_value(&mut self, damage: u32) { self.set_damage(damage); }
    fn is_valid_repair_item(&self, host: &dyn Host, material: &ItemStack) -> bool {
        ItemResource::of(self).repairable(host, &ItemResource::of(material))
    }
}
