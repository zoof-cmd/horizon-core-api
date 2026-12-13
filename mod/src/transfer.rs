//! Journalled transfers between item or fluid storage slots. Amounts use the handler's native units.
use mod_api::{ResourceHandler, ServerHost, HostTransaction};
use mod_api::{Compound, Host, ItemResource, ItemStack, Tag};
pub use crate::pure::inventory::{SimpleInventory, SimpleContainer, ItemStackHandler, InventoryStorage};
pub use crate::pure::menu::Stack;

/// Convert an SDK stack to a component-aware identity, preserving its count.
pub fn item_stack(host: &dyn Host, stack: &ItemStack) -> Option<Stack<ItemResource>> {
    let limit = match stack.components().and_then(|p| p.as_nbt().get(&"minecraft:max_stack_size".into())) {
        Some(Tag::Int(value)) => u32::try_from(*value).ok()?,
        Some(_) => return None,
        None => host.max_stack_size(stack.item())?,
    };
    Some(Stack::new(ItemResource::of(stack), stack.count(), limit))
}

impl ItemStackHandler<ItemResource> {
    /// NeoForge-shaped sparse Items list. The item payload uses the SDK saved-stack codec.
    pub fn serialize_nbt(&self, host: &dyn Host) -> Option<Compound> {
        let mut root = Compound::new();
        root.insert("Size".into(), Tag::Int(self.get_slots().try_into().ok()?));
        let mut entries = Vec::new();
        for (index, stack) in self.entries() {
            let mut item = stack.resource.to_stack(stack.count)?.to_saved_nbt(host)?;
            item.insert("Slot".into(), Tag::Int(index.try_into().ok()?));
            entries.push(Tag::Compound(item));
        }
        root.insert("Items".into(), Tag::List(entries));
        Some(root)
    }
    /// The target layout supplies slot limits and filters. Refuse size mismatches.
    pub fn deserialize_nbt(&mut self, host: &dyn Host, root: &Compound) -> bool {
        let Some(Tag::Int(size)) = root.get(&"Size".into()) else { return false };
        if usize::try_from(*size).ok() != Some(self.get_slots()) { return false; }
        let Some(Tag::List(items)) = root.get(&"Items".into()) else { return false };
        if items.len() > self.get_slots() { return false; }
        let mut entries = Vec::new();
        for item in items {
            let Tag::Compound(item) = item else { return false };
            let Some(Tag::Int(index)) = item.get(&"Slot".into()) else { return false };
            let Some(stack) = ItemStack::from_saved_nbt(host, item).and_then(|s| item_stack(host, &s)) else { return false };
            entries.push((*index as usize, stack));
        }
        self.restore(entries)
    }
}

/// Live view of journalled SDK slots; never mirror a world inventory in a detached copy.
pub struct HandlerStorage<'a>(pub &'a dyn ResourceHandler<ItemResource>);
impl HandlerStorage<'_> {
    pub fn get_stack_in_slot(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemStack> {
        self.0.resource(host, index)?.to_stack(self.0.amount(host, index))
    }
    pub fn get_slot_limit(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        self.0.capacity(host, index, resource)
    }
    pub fn insert_item(&self, host: &mut dyn ServerHost, index: usize, stack: &ItemStack, simulate: bool) -> Option<ItemStack> {
        let resource = ItemResource::of(stack);
        let moved = if simulate {
            simulate_insert(host, self.0, index, &resource, stack.count())
        } else {
            host.transaction(|h, tx| Ok::<_, ()>(self.0.insert(h, tx, index, &resource, stack.count()))).unwrap_or(0)
        };
        resource.to_stack(stack.count().saturating_sub(moved))
    }
    pub fn extract_item(&self, host: &mut dyn ServerHost, index: usize, amount: u32, simulate: bool) -> Option<ItemStack> {
        let resource = self.0.resource(host, index)?;
        let taken = host.transaction(|h, tx| {
            let count = self.0.extract(h, tx, index, &resource, amount);
            if simulate { Err(count) } else { Ok(count) }
        }).unwrap_or_else(|count| count);
        resource.to_stack(taken)
    }
}
/// Ask a journalled storage how much it really accepts; abort the probe even on full success.
pub fn simulate_insert<R>(host: &mut dyn ServerHost, storage: &dyn ResourceHandler<R>, index: usize, resource: &R, amount: u32) -> u32 {
    let result: Result<(), u32> = host.transaction(|host, tx| Err(storage.insert(host, tx, index, resource, amount)));
    result.unwrap_err()
}
/// Move exactly the requested amount between distinct slots. A partial extraction or insertion aborts both writes.
pub fn move_exact<R>(host: &mut dyn ServerHost, from: (&dyn ResourceHandler<R>, usize), to: (&dyn ResourceHandler<R>, usize), resource: &R, amount: u32) -> bool {
    host.transaction(|host, tx| {
        if from.0.extract(host, tx, from.1, resource, amount) == amount && to.0.insert(host, tx, to.1, resource, amount) == amount { Ok(()) } else { Err(()) }
    }).is_ok()
}
