//! Incremental bridge to Structurize's Java-stage material iterator.
use std::collections::BTreeMap;
use structurize::structurize_blueprint::{BlockState, Blueprint, Pos};
use structurize::structurize_placement::{
    BlockRules, Builder, ItemStack, MaterialRequest, Structure, WorkerBuilder, World,
};

const BLOCKS_PER_TICK: usize = 32;

/// Bounds both matching-block traversal and requirement checks per call.
struct BoundedBuilder(WorkerBuilder);
impl Builder for BoundedBuilder {
    fn creative(&self) -> bool { self.0.creative() }
    fn fancy(&self) -> bool { self.0.fancy() }
    fn allow_replace(&self) -> bool { self.0.allow_replace() }
    fn steps_per_call(&self) -> usize { 1 }
    fn max_blocks_checked_per_call(&self) -> usize { (BLOCKS_PER_TICK / 2) - 1 }
    fn is_stack_free(&self, stack: &ItemStack) -> bool { self.0.is_stack_free(stack) }
    fn has_items(&self, items: &[ItemStack]) -> bool { self.0.has_items(items) }
    fn consume(&mut self, items: &[ItemStack]) { self.0.consume(items) }
    fn receive(&mut self, items: Vec<ItemStack>) { self.0.receive(items) }
    fn solid_block_for(&self, pos: Pos) -> BlockState { self.0.solid_block_for(pos) }
}

/// No borrowed host is retained across ticks; a failed scan is restarted by
/// the caller rather than committing partial resource totals.
pub(super) struct IncrementalScan {
    cursor: usize,
    states: BTreeMap<String, BlockState>,
    rules: Option<structurize::builder_bridge::ResourceRules>,
    material: Option<MaterialRequest>,
    items: Vec<ItemStack>,
}

impl IncrementalScan {
    pub(super) fn new(blueprint: &Blueprint) -> Self {
        let mut states = BTreeMap::new();
        for state in blueprint.palette.iter().cloned().chain([BlockState::new("minecraft:dirt")]) {
            states.insert(state.to_string(), state);
        }
        Self { cursor: 0, states, rules: None, material: None, items: Vec::new() }
    }

    pub(super) fn tick(
        &mut self, host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef,
        blueprint: &Blueprint, anchor: [i32; 3], building_level: i32,
    ) -> Result<bool, String> {
        let (sx, sy, sz) = blueprint.size();
        if sx == 0 || sy == 0 || sz == 0 { return Err("empty blueprint".into()); }
        let offset = blueprint.primary_offset();
        let origin = [
            anchor[0].checked_sub(offset.x).ok_or("blueprint origin overflow")?,
            anchor[1].checked_sub(offset.y).ok_or("blueprint origin overflow")?,
            anchor[2].checked_sub(offset.z).ok_or("blueprint origin overflow")?,
        ];
        for (axis, size) in [sx, sy, sz].into_iter().enumerate() {
            origin[axis].checked_add(i32::from(size) - 1).ok_or("blueprint bounds overflow")?;
        }
        let volume = blueprint.volume();
        if self.cursor < volume {
            let end = self.cursor.saturating_add(BLOCKS_PER_TICK).min(volume);
            for index in self.cursor..end {
                let x = index % usize::from(sx);
                let z = (index / usize::from(sx)) % usize::from(sz);
                let y = index / (usize::from(sx) * usize::from(sz));
                let pos = [origin[0] + x as i32, origin[1] + y as i32, origin[2] + z as i32];
                if !level.is_loaded(host, pos) {
                    self.cursor = index;
                    return Ok(false);
                }
                let state = level.block_state(host, pos).and_then(|state| host.block_state_string(state))
                    .and_then(|state| structurize::builder_bridge::parse_state(&state))
                    .ok_or("blueprint world state unavailable")?;
                self.states.insert(state.to_string(), state);
            }
            self.cursor = end;
            return Ok(false);
        }
        if self.rules.is_none() {
            self.rules = Some(structurize::builder_bridge::ResourceRules::load(host, self.states.values().cloned())?);
        }
        let rules = self.rules.as_ref().ok_or("resource rules missing")?;
        let structure = Structure::new(blueprint, Pos::new(anchor[0], anchor[1], anchor[2]), rules);
        let material = self.material.get_or_insert_with(|| MaterialRequest::new(&structure, building_level));
        let mut world = structurize::builder_bridge::ServerWorld::new(host, level);
        let (items, done) = material.step(&mut world, &structure, &mut BoundedBuilder(WorkerBuilder::default()));
        if let Some(error) = world.error().or_else(|| rules.error()) { return Err(error); }
        self.items.extend(items);
        Ok(done)
    }

    pub(super) fn take_items(&mut self) -> Vec<ItemStack> { std::mem::take(&mut self.items) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_iterator_scans_large_blueprint_in_multiple_bounded_calls() {
        let blueprint = Blueprint::new(9, 9, 9);
        let rules = structurize::structurize_placement::HeuristicRules;
        let structure = Structure::new(&blueprint, Pos::new(0, 0, 0), &rules);
        let mut scanner = MaterialRequest::new(&structure, 0);
        let mut world = structurize::structurize_placement::MemoryWorld::default();
        let mut calls = 0;
        loop {
            calls += 1;
            let (_, done) = scanner.step(&mut world, &structure, &mut BoundedBuilder(WorkerBuilder::default()));
            if done { break; }
            assert!(calls < 1000);
        }
        assert!(calls > 5);
    }
}
