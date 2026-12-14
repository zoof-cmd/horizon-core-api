//! Staged, transactional player inventory for a quest delivery response.
use minecolonies_quests::Inventory;
use mod_api::{Identifier, ItemResource, ItemStack, ResourceHandler, ServerHost, Transaction};

struct Slot { index: usize, resource: ItemResource, count: u32 }

fn allocation(available: &[(bool, u32)], qty: u32) -> Option<Vec<u32>> {
    let mut remaining = qty;
    let mut result = Vec::with_capacity(available.len());
    for &(matched, count) in available {
        let take = if matched { count.min(remaining) } else { 0 };
        result.push(take);
        remaining -= take;
    }
    (remaining == 0).then_some(result)
}

/// This snapshot never changes the real inventory; `extract` is called only
/// inside the same host transaction that saves the new quest state.
pub(crate) struct Delivery {
    item: String,
    nbt: Option<String>,
    any_nbt: bool,
    expected: ItemResource,
    slots: Vec<Slot>,
    deductions: Vec<(usize, ItemResource, u32)>,
}

impl Delivery {
    pub(crate) fn snapshot(
        host: &mut dyn ServerHost,
        inventory: &dyn ResourceHandler<ItemResource>,
        item: &str,
        nbt: Option<&str>,
        any_nbt: bool,
    ) -> Result<Self, String> {
        let id = Identifier::parse(item).map_err(|e| e.to_string())?;
        let key = host.item_key(&id).ok_or("delivery item unavailable")?;
        let stack = ItemStack::new(key, 1).ok_or("invalid delivery item")?;
        let mut expected = ItemResource::of(&stack);
        if !any_nbt {
            if let Some(nbt) = nbt {
                let parts = crate::research_data::quest_components(nbt).ok_or("unsupported delivery SNBT")?;
                for (id, value) in parts {
                    let component = mod_api::ComponentId::new(&id).ok_or("invalid component id")?;
                    expected = expected.with_component(host, &component, value).map_err(|e| format!("{e:?}"))?;
                }
            }
        }
        let mut slots = Vec::new();
        for index in 0..inventory.size(host) {
            if let Some(resource) = inventory.resource(host, index) {
                let count = inventory.amount(host, index);
                if count != 0 { slots.push(Slot { index, resource, count }); }
            }
        }
        Ok(Self { item: item.into(), nbt: nbt.map(str::to_owned), any_nbt, expected, slots, deductions: Vec::new() })
    }

    fn matches(&self, slot: &Slot, item: &str, nbt: Option<&str>, any_nbt: bool) -> bool {
        self.item == item && self.nbt.as_deref() == nbt && self.any_nbt == any_nbt
            && slot.resource.item() == self.expected.item()
            && (any_nbt || slot.resource.matches(self.expected.as_stack()))
    }

    pub(crate) fn extract(
        &self, host: &mut dyn ServerHost, tx: &Transaction,
        inventory: &dyn ResourceHandler<ItemResource>,
    ) -> Result<(), String> {
        for (index, resource, count) in &self.deductions {
            if inventory.extract(host, tx, *index, resource, *count) != *count {
                return Err("delivery inventory changed".into());
            }
        }
        Ok(())
    }
}

impl Inventory for Delivery {
    fn count(&self, item: &str, nbt: Option<&str>, any_nbt: bool) -> u32 {
        self.slots.iter().filter(|s| self.matches(s, item, nbt, any_nbt))
            .fold(0_u32, |sum, s| sum.saturating_add(s.count))
    }

    fn take(&mut self, item: &str, nbt: Option<&str>, any_nbt: bool, qty: u32) -> bool {
        let available: Vec<_> = self.slots.iter()
            .map(|slot| (self.matches(slot, item, nbt, any_nbt), slot.count)).collect();
        let Some(plan) = allocation(&available, qty) else { return false };
        for (slot, amount) in self.slots.iter_mut().zip(plan) {
            if amount == 0 { continue; }
            slot.count -= amount;
            self.deductions.push((slot.index, slot.resource.clone(), amount));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn splits_delivery_without_consuming_unmatched_slots() {
        assert_eq!(allocation(&[(true, 2), (false, 9), (true, 5)], 6), Some(vec![2, 0, 4]));
    }
    #[test]
    fn insufficient_inventory_does_not_produce_a_partial_plan() {
        assert_eq!(allocation(&[(true, 2), (false, 10)], 3), None);
    }
}
