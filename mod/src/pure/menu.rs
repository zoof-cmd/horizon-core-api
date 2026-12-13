//! A menu snapshot. R is a stack identity (item *and* components), not just an item id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack<R> {
    pub resource: R,
    pub count: u32,
    pub max_stack_size: u32,
}

impl<R> Stack<R> {
    pub fn new(resource: R, count: u32, max_stack_size: u32) -> Self {
        Self { resource, count, max_stack_size }
    }
}

#[derive(Clone)]
pub struct Slot<R> {
    pub stack: Option<Stack<R>>,
    pub limit: u32,
    pub may_place: fn(&R) -> bool,
    pub may_pickup: bool,
}

impl<R> Slot<R> {
    pub fn new(limit: u32) -> Self {
        Self { stack: None, limit, may_place: |_| true, may_pickup: true }
    }
}

impl<R: Eq + Clone> Slot<R> {
    pub(crate) fn insert(&mut self, incoming: &Stack<R>, simulate: bool) -> u32 {
        if !(self.may_place)(&incoming.resource) { return 0; }
        let limit = self.limit.min(incoming.max_stack_size);
        let room = match &self.stack {
            Some(existing) if existing.resource == incoming.resource =>
                limit.min(existing.max_stack_size).saturating_sub(existing.count),
            Some(_) => 0,
            None => limit,
        };
        let moved = room.min(incoming.count);
        if moved > 0 && !simulate {
            match &mut self.stack {
                Some(existing) => existing.count += moved,
                None => self.stack = Some(Stack { count: moved, ..incoming.clone() }),
            }
        }
        moved
    }
}

pub struct AbstractContainerMenu<R> {
    pub slots: Vec<Slot<R>>,
    /// End of the machine slots; the rest are main inventory, then hotbar.
    pub container_slots: usize,
}

impl<R: Eq + Clone> AbstractContainerMenu<R> {
    pub fn new(container_slots: usize) -> Self { Self { slots: Vec::new(), container_slots } }
    pub fn add_slot(&mut self, slot: Slot<R>) -> usize {
        let index = self.slots.len();
        self.slots.push(slot);
        index
    }
    /// Merge compatible stacks first, then use at most one empty slot. End is exclusive.
    pub fn move_item_stack_to(&mut self, stack: &mut Stack<R>, start: usize, end: usize, reverse: bool) -> bool {
        let Some(targets) = self.slots.get_mut(start..end) else { return false };
        let initial = stack.count;
        for empty in [false, true] {
            if !empty && stack.max_stack_size <= 1 { continue; }
            for offset in 0..targets.len() {
                if stack.count == 0 { break; }
                let index = if reverse { targets.len() - 1 - offset } else { offset };
                let slot = &mut targets[index];
                if slot.stack.is_none() != empty { continue; }
                let moved = slot.insert(stack, false);
                stack.count -= moved;
                if empty && moved > 0 { break; }
            }
        }
        initial != stack.count
    }
    /// Chest-style routing. Return a copy of the original source only on progress.
    pub fn quick_move_stack(&mut self, source: usize) -> Option<Stack<R>> {
        if self.container_slots > self.slots.len() { return None; }
        let slot = self.slots.get(source)?;
        if !slot.may_pickup { return None; }
        let original = slot.stack.clone()?;
        let mut remaining = original.clone();
        let moved = if source < self.container_slots {
            self.move_item_stack_to(&mut remaining, self.container_slots, self.slots.len(), true)
        } else {
            self.move_item_stack_to(&mut remaining, 0, self.container_slots, false)
        };
        if !moved { return None; }
        self.slots[source].stack = (remaining.count != 0).then_some(remaining);
        Some(original)
    }
}

/// Additional distance gate. Preserve the engine's block identity and level checks.
pub fn still_valid(valid: bool, eye: [f64; 3], block: [i32; 3], distance: f64) -> bool {
    valid && super::entity_menu::within_distance(eye, block.map(|n| f64::from(n) + 0.5), distance)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataSlot(pub usize);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContainerData(pub Vec<i32>);

impl ContainerData {
    pub fn new(count: usize) -> Self { Self(vec![0; count]) }
    pub fn get_count(&self) -> usize { self.0.len() }
    pub fn get(&self, index: usize) -> Option<i32> { self.0.get(index).copied() }
    pub fn set(&mut self, index: usize, value: i32) -> bool {
        let Some(slot) = self.0.get_mut(index) else { return false };
        std::mem::replace(slot, value) != value
    }
    pub fn add_data_slot(&mut self, initial: i32) -> DataSlot {
        self.0.push(initial);
        DataSlot(self.0.len() - 1)
    }
}
