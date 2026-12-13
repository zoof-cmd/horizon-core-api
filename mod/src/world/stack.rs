use crate::components::DataComponentType;
use mod_api::*;

/// Keep the SDK's get/set, grow and consuming shrink. Empty slots are None.
pub trait ItemStackExt: Sized {
    fn is(&self, item: ItemKey) -> bool;
    fn is_empty(&self) -> bool;
    fn get_count(&self) -> u32;
    fn copy(&self) -> Self;
    fn has<T>(&self, component: &DataComponentType<T>) -> bool;
    /// Damage the live equipped slot, never a detached inventory snapshot.
    fn hurt_and_break(host: &mut dyn ServerHost, owner: LivingRef, slot: EquipmentSlot,
        amount: i32) -> Option<ItemStack> {
        owner.hurt_and_break(host, slot, amount)
    }
}

impl ItemStackExt for ItemStack {
    fn is(&self, item: ItemKey) -> bool { self.item() == item }
    fn is_empty(&self) -> bool { self.count() == 0 }
    fn get_count(&self) -> u32 { self.count() }
    fn copy(&self) -> Self { self.clone() }
    fn has<T>(&self, component: &DataComponentType<T>) -> bool { self.get(component).is_some() }
}

impl ItemStackExt for Option<ItemStack> {
    fn is(&self, item: ItemKey) -> bool { self.as_ref().is_some_and(|s| s.is(item)) }
    fn is_empty(&self) -> bool { self.get_count() == 0 }
    fn get_count(&self) -> u32 { self.as_ref().map_or(0, ItemStack::count) }
    fn copy(&self) -> Self { self.clone() }
    fn has<T>(&self, component: &DataComponentType<T>) -> bool {
        self.as_ref().is_some_and(|s| s.has(component))
    }
}
