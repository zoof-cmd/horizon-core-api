//! Sided capabilities. Empty stacks and empty remainders are `None`.
use mod_api::{Capability, CapabilityKey, Direction, ItemResource, ItemStack, LevelRef,
    ResourceHandler, ServerHost};
use crate::fabric::Transaction;

#[allow(non_snake_case)]
pub mod Capabilities {
    pub mod ItemHandler { pub use mod_api::ITEMS as BLOCK; }
    pub mod FluidHandler { pub use mod_api::FLUIDS as BLOCK; }
    pub mod EnergyStorage { pub use mod_api::ENERGY as BLOCK; }
}
pub trait LevelCapabilities {
    fn get_capability<T: ?Sized + 'static>(self, host: &mut dyn ServerHost,
        key: &CapabilityKey<T>, pos: [i32; 3], side: Option<Direction>) -> Option<Capability<T>>;
}
impl LevelCapabilities for LevelRef {
    fn get_capability<T: ?Sized + 'static>(self, host: &mut dyn ServerHost,
        key: &CapabilityKey<T>, pos: [i32; 3], side: Option<Direction>) -> Option<Capability<T>> {
        self.capability(host, key, pos, side)
    }
}

pub trait IItemHandler: ResourceHandler<ItemResource> {
    fn get_slots(&self, host: &mut dyn ServerHost) -> usize { self.size(host) }
    fn get_stack_in_slot(&self, host: &mut dyn ServerHost, slot: usize) -> Option<ItemStack> {
        self.resource(host, slot)?.to_stack(self.amount(host, slot))
    }
    fn insert_item(&self, host: &mut dyn ServerHost, slot: usize, stack: &ItemStack, simulate: bool)
        -> Option<ItemStack> {
        let mut tx = Transaction::open_outer(host);
        let resource = ItemResource::of(stack);
        let (host, token) = tx.parts();
        let inserted = self.insert(host, token, slot, &resource, stack.count());
        let Some(left) = stack.count().checked_sub(inserted) else { return Some(stack.clone()); };
        if !simulate { tx.commit(); }
        resource.to_stack(left)
    }
    fn extract_item(&self, host: &mut dyn ServerHost, slot: usize, amount: u32, simulate: bool)
        -> Option<ItemStack> {
        let resource = self.resource(host, slot)?;
        let mut tx = Transaction::open_outer(host);
        let (host, token) = tx.parts();
        let taken = self.extract(host, token, slot, &resource, amount);
        if taken > amount { return None; }
        let result = resource.to_stack(taken)?;
        if !simulate { tx.commit(); }
        Some(result)
    }
}
impl<T: ResourceHandler<ItemResource> + ?Sized> IItemHandler for T {}

pub struct ItemHandlerHelper;
impl ItemHandlerHelper {
    /// Fill compatible stacks before empty slots, simulating the whole pass together.
    pub fn insert_item_stacked(host: &mut dyn ServerHost, handler: &dyn ResourceHandler<ItemResource>,
        stack: &ItemStack, simulate: bool) -> Option<ItemStack> {
        let mut tx = Transaction::open_outer(host);
        let (host, token) = tx.parts();
        let item = ItemResource::of(stack);
        let mut left = stack.count();
        let size = handler.size(host);
        for empty in [false, true] {
            for slot in 0..size {
                if left == 0 { break; }
                match handler.resource(host, slot) {
                    Some(existing) if !empty && existing.matches(stack) => (),
                    None if empty => (),
                    _ => continue,
                }
                let accepted = handler.insert(host, token, slot, &item, left);
                let Some(rest) = left.checked_sub(accepted) else { return Some(stack.clone()); };
                left = rest;
            }
        }
        if !simulate { tx.commit(); }
        item.to_stack(left)
    }
}
