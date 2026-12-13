//! Fixed-size inventory; item identity includes components. None is the empty stack.
use super::menu::{Slot, Stack};

#[derive(Clone)]
pub struct ItemStackHandler<R> {
    slots: Vec<Slot<R>>,
}

pub type SimpleContainer<R> = ItemStackHandler<R>;
pub type SimpleInventory<R> = ItemStackHandler<R>;

impl<R: Clone + Eq> ItemStackHandler<R> {
    pub fn new(size: usize) -> Self { Self::with_slots(vec![Slot::new(64); size]) }
    pub fn with_slots(slots: Vec<Slot<R>>) -> Self { Self { slots } }
    pub fn get_slots(&self) -> usize { self.slots.len() }
    pub fn get_stack_in_slot(&self, index: usize) -> Option<&Stack<R>> {
        self.slots.get(index)?.stack.as_ref()
    }
    pub fn get_slot_limit(&self, index: usize) -> u32 {
        self.slots.get(index).map_or(0, |slot| slot.limit)
    }
    pub fn is_item_valid(&self, index: usize, resource: &R) -> bool {
        self.slots.get(index).is_some_and(|slot| (slot.may_place)(resource))
    }
    /// Returns the remainder, including the entire stack for a refused insert.
    pub fn insert_item(&mut self, index: usize, mut stack: Stack<R>, simulate: bool) -> Option<Stack<R>> {
        if let Some(slot) = self.slots.get_mut(index) {
            stack.count -= slot.insert(&stack, simulate);
        }
        (stack.count != 0).then_some(stack)
    }
    pub fn extract_item(&mut self, index: usize, amount: u32, simulate: bool) -> Option<Stack<R>> {
        let slot = self.slots.get_mut(index)?;
        if !slot.may_pickup { return None; }
        let stored = slot.stack.as_mut()?;
        let count = amount.min(stored.count).min(stored.max_stack_size);
        if count == 0 { return None; }
        let result = Stack { count, ..stored.clone() };
        if !simulate {
            stored.count -= count;
            if stored.count == 0 { slot.stack = None; }
        }
        Some(result)
    }
    pub fn entries(&self) -> impl Iterator<Item = (usize, &Stack<R>)> {
        self.slots.iter().enumerate().filter_map(|(i, s)| Some((i, s.stack.as_ref()?)))
    }
    /// Replace the complete sparse contents or leave them untouched. Output-only
    /// slots can contain saved items even when interactive insertion is denied.
    pub fn restore(&mut self, entries: impl IntoIterator<Item = (usize, Stack<R>)>) -> bool {
        let mut next = vec![None; self.get_slots()];
        for (index, stack) in entries {
            let Some(slot) = next.get_mut(index) else { return false };
            if slot.is_some() || stack.count == 0 || stack.count > stack.max_stack_size.min(self.get_slot_limit(index)) {
                return false;
            }
            *slot = Some(stack);
        }
        for (slot, value) in self.slots.iter_mut().zip(next) { slot.stack = value; }
        true
    }
}

/// Fabric-style amount-returning view over the same inventory.
pub struct InventoryStorage<'a, R>(&'a mut SimpleInventory<R>);
impl<'a, R: Clone + Eq> InventoryStorage<'a, R> {
    pub fn of(inventory: &'a mut SimpleInventory<R>) -> Self { Self(inventory) }
    pub fn insert(&mut self, mut stack: Stack<R>, simulate: bool) -> u32 {
        let initial = stack.count;
        for empty in [false, true] {
            for slot in &mut self.0.slots {
                if slot.stack.is_none() != empty { continue; }
                stack.count -= slot.insert(&stack, simulate);
                if stack.count == 0 { return initial; }
            }
        }
        initial - stack.count
    }
    pub fn extract(&mut self, resource: &R, amount: u32, simulate: bool) -> u32 {
        let mut left = amount;
        for index in 0..self.0.get_slots() {
            if left == 0 { break; }
            if self.0.get_stack_in_slot(index).is_some_and(|s| &s.resource == resource)
                && let Some(stack) = self.0.extract_item(index, left, simulate) {
                left -= stack.count;
            }
        }
        amount - left
    }
}
