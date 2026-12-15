//! Structure placement: blueprint iteration and the per-block placement step.
//! Port of Structurize's `StructurePlacer`, `AbstractBlueprintIterator`, `BlueprintIteratorDefault`
//! and the parts of `IStructureHandler` that describe the builder.

use std::collections::HashMap;

use fastnbt::Value;
use structurize_blueprint::{BlockState, Blueprint, Compound, Pos, te_pos};

use crate::handlers::{Handler, world_matches_blueprint};
use crate::rules::{BlockRules, ItemStack};
use crate::world::World;

/// `AbstractBlueprintIterator.NULL_POS`.
pub const NULL_POS: Pos = Pos::new(-1, -1, -1);

/// A blueprint placed in the world: its anchor sits at `center`.
pub struct Structure<'a> {
    pub blueprint: &'a Blueprint,
    pub center: Pos,
    pub rules: &'a dyn BlockRules,
    tile_entities: HashMap<Pos, Compound>,
    entities: HashMap<Pos, Vec<Compound>>,
    origin: Pos,
}

impl<'a> Structure<'a> {
    /// `blueprint` must already be rotated/mirrored as wanted.
    pub fn new(blueprint: &'a Blueprint, center: Pos, rules: &'a dyn BlockRules) -> Self {
        let tile_entities = blueprint
            .tile_entities
            .iter()
            .filter_map(|te| Some((te_pos(te)?, te.clone())))
            .collect();
        let mut entities: HashMap<Pos, Vec<Compound>> = HashMap::new();
        for e in &blueprint.entities {
            if let Some(Value::List(p)) = e.get("Pos") {
                // Blueprint.isAtPos: (int) cast of each coordinate
                let c: Vec<i32> = p
                    .iter()
                    .filter_map(|v| {
                        if let Value::Double(d) = v {
                            Some(*d as i32)
                        } else {
                            None
                        }
                    })
                    .collect();
                if c.len() == 3 {
                    entities
                        .entry(Pos::new(c[0], c[1], c[2]))
                        .or_default()
                        .push(e.clone());
                }
            }
        }
        let a = blueprint.primary_offset();
        let origin = Pos::new(center.x - a.x, center.y - a.y, center.z - a.z);
        Self {
            blueprint,
            center,
            rules,
            tile_entities,
            entities,
            origin,
        }
    }

    /// `IStructureHandler.getProgressPosInWorld`.
    pub fn world_pos(&self, local: Pos) -> Pos {
        Pos::new(
            self.origin.x + local.x,
            self.origin.y + local.y,
            self.origin.z + local.z,
        )
    }

    /// `IStructureHandler.getStructurePosFromWorld`.
    pub fn local_from_world(&self, world: Pos) -> Pos {
        Pos::new(
            world.x - self.origin.x,
            world.y - self.origin.y,
            world.z - self.origin.z,
        )
    }

    pub fn size(&self) -> Pos {
        let (x, y, z) = self.blueprint.size();
        Pos::new(x.into(), y.into(), z.into())
    }

    pub fn state_at(&self, local: Pos) -> Option<&BlockState> {
        let (Ok(x), Ok(y), Ok(z)) = (
            u16::try_from(local.x),
            u16::try_from(local.y),
            u16::try_from(local.z),
        ) else {
            return None;
        };
        self.blueprint.block_at(x, y, z)
    }

    pub fn tile_entity_at(&self, local: Pos) -> Option<&Compound> {
        self.tile_entities.get(&local)
    }

    pub fn entities_at(&self, local: Pos) -> &[Compound] {
        self.entities.get(&local).map_or(&[], Vec::as_slice)
    }

    pub fn has_entities(&self) -> bool {
        !self.blueprint.entities.is_empty()
    }
}

/// The builder side of `IStructureHandler`: inventory, policies and callbacks.
pub trait Builder {
    fn creative(&self) -> bool;
    /// Survival-style placement: placeholders resolve to real blocks, items are charged.
    fn fancy(&self) -> bool;
    /// Whether non-air blocks may be replaced directly (otherwise they must be broken first).
    fn allow_replace(&self) -> bool;
    fn steps_per_call(&self) -> usize;
    fn max_blocks_checked_per_call(&self) -> usize;
    fn is_stack_free(&self, stack: &ItemStack) -> bool;
    fn has_items(&self, items: &[ItemStack]) -> bool;
    fn consume(&mut self, items: &[ItemStack]);
    /// Drops from removed blocks.
    fn receive(&mut self, items: Vec<ItemStack>);
    /// `getSolidBlockForPos`: the block used for solid placeholders and falling-block support.
    fn solid_block_for(&self, world_pos: Pos) -> BlockState;
    fn pre_placement(&mut self, _world_pos: Pos, _state: &BlockState, _items: &[ItemStack]) {}
    fn on_success(&mut self, _local: Pos, _items: &[ItemStack], _placement: bool) {}
    fn on_entity_success(&mut self, _local: Pos, _items: &[ItemStack]) {}
}

/// `CreativeStructureHandler`: free blocks, replaces anything.
#[derive(Debug, Clone)]
pub struct CreativeBuilder {
    pub fancy: bool,
    pub steps_per_call: usize,
    pub solid: BlockState,
}

impl Default for CreativeBuilder {
    fn default() -> Self {
        Self {
            fancy: false,
            steps_per_call: usize::MAX,
            solid: BlockState::new("minecraft:dirt"),
        }
    }
}

impl Builder for CreativeBuilder {
    fn creative(&self) -> bool {
        true
    }
    fn fancy(&self) -> bool {
        self.fancy
    }
    fn allow_replace(&self) -> bool {
        true
    }
    fn steps_per_call(&self) -> usize {
        self.steps_per_call
    }
    fn max_blocks_checked_per_call(&self) -> usize {
        usize::MAX
    }
    fn is_stack_free(&self, _stack: &ItemStack) -> bool {
        true
    }
    fn has_items(&self, _items: &[ItemStack]) -> bool {
        true
    }
    fn consume(&mut self, _items: &[ItemStack]) {}
    fn receive(&mut self, _items: Vec<ItemStack>) {}
    fn solid_block_for(&self, _world_pos: Pos) -> BlockState {
        self.solid.clone()
    }
}

/// `BlockPlacementResult.Result`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultKind {
    Success,
    Fail,
    MissingItems,
    BreakBlock,
    LimitReached,
    Finished,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockPlacementResult {
    pub world_pos: Pos,
    pub kind: ResultKind,
    pub required_items: Vec<ItemStack>,
}

impl BlockPlacementResult {
    fn new(world_pos: Pos, kind: ResultKind) -> Self {
        Self {
            world_pos,
            kind,
            required_items: Vec::new(),
        }
    }
}

/// `StructurePhasePlacementResult`.
#[derive(Debug, Clone, PartialEq)]
pub struct PhaseResult {
    pub iterator_pos: Pos,
    pub block: BlockPlacementResult,
}

/// `StructurePlacer.Operation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    WaterRemoval,
    BlockRemoval,
    BlockPlacement,
    GetResRequirements,
    SpawnEntity,
}

/// `AbstractBlueprintIterator.Result`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IterResult {
    NewBlock,
    AtEnd,
    ConfigLimit,
}

/// What an iterator offers to a skip condition (`BlueprintPositionInfo`).
pub struct PositionInfo<'s> {
    pub local: Pos,
    pub state: &'s BlockState,
    pub tile_entity: Option<&'s Compound>,
    pub entities: &'s [Compound],
}

/// Skip predicate: `(info, world position, world, structure, builder) -> skip?`.
pub type SkipFn<'f> = dyn Fn(&PositionInfo, Pos, &dyn World, &Structure, &dyn Builder) -> bool + 'f;

/// Visiting order over the blueprint.
#[derive(Debug, Clone)]
pub enum Order {
    /// `BlueprintIteratorDefault`: layer by layer, snaking along x.
    Default,
    /// MineColonies `BlueprintFrameIterator`: an explicit list of positions (sorted by y).
    Frame { positions: Vec<Pos>, index: isize },
}

/// `AbstractBlueprintIterator` and its subclasses.
#[derive(Debug, Clone)]
pub struct BlueprintIterator {
    pub progress: Pos,
    pub prev_progress: Pos,
    size: Pos,
    include_entities: bool,
    removing: bool,
    order: Order,
}

impl BlueprintIterator {
    pub fn new(size: Pos) -> Self {
        Self::with_order(size, Order::Default)
    }

    pub fn with_order(size: Pos, order: Order) -> Self {
        Self {
            progress: NULL_POS,
            prev_progress: NULL_POS,
            size,
            include_entities: false,
            removing: false,
            order,
        }
    }

    /// `BlueprintFrameIterator`: vertical frames go down to y 0, horizontal frames on the same
    /// layer are connected along x or z.
    pub fn frame(size: Pos, hframes: &[Pos], vframes: &[Pos]) -> Self {
        let mut list: Vec<Pos> = Vec::new();
        for p in vframes {
            for y in 0..=p.y {
                list.push(Pos::new(p.x, y, p.z));
            }
        }
        for a in hframes {
            for b in hframes {
                if a.y != b.y {
                    continue;
                }
                if a.x == b.x {
                    for z in a.z.min(b.z)..=a.z.max(b.z) {
                        let p = Pos::new(a.x, a.y, z);
                        if !list.contains(&p) {
                            list.push(p);
                        }
                    }
                }
                if a.z == b.z {
                    for x in a.x.min(b.x)..=a.x.max(b.x) {
                        let p = Pos::new(x, a.y, a.z);
                        if !list.contains(&p) {
                            list.push(p);
                        }
                    }
                }
            }
        }
        list.sort_by_key(|p| p.y);
        Self::with_order(
            size,
            Order::Frame {
                positions: list,
                index: 0,
            },
        )
    }

    pub fn include_entities(&mut self) {
        self.include_entities = true;
    }

    pub fn set_removing(&mut self) {
        self.removing = true;
    }

    pub fn reset(&mut self) {
        self.prev_progress = NULL_POS;
        self.progress = NULL_POS;
        self.include_entities = false;
        self.removing = false;
        if let Order::Frame { index, .. } = &mut self.order {
            *index = 0;
        }
    }

    /// `setProgressPos`: positions wrap around the blueprint size.
    pub fn set_progress(&mut self, local: Pos) {
        self.prev_progress = self.progress;
        if local == NULL_POS {
            self.progress = local;
        } else {
            self.progress = Pos::new(
                local.x % self.size.x,
                local.y % self.size.y,
                local.z % self.size.z,
            );
        }
        if let Order::Frame { positions, index } = &mut self.order {
            *index = positions
                .iter()
                .position(|p| *p == local)
                .map_or(-1, |i| i as isize);
        }
    }

    pub fn progress(&self) -> Pos {
        match &self.order {
            Order::Frame { positions, index } => usize::try_from(*index)
                .ok()
                .and_then(|i| positions.get(i).copied())
                .unwrap_or(NULL_POS),
            Order::Default => self.progress,
        }
    }

    pub fn prev_progress(&self) -> Pos {
        match &self.order {
            Order::Frame { positions, index } => {
                if *index <= 0 {
                    NULL_POS
                } else {
                    positions[*index as usize - 1]
                }
            }
            Order::Default => self.prev_progress,
        }
    }

    fn step(&mut self, up: bool) -> IterResult {
        if let Order::Frame { positions, index } = &mut self.order {
            if *index + 1 >= positions.len() as isize {
                return IterResult::AtEnd;
            }
            *index += 1;
            return IterResult::NewBlock;
        }
        let s = self.size;
        self.prev_progress = self.progress;
        if self.progress == NULL_POS {
            self.progress = Pos::new(-1, if up { 0 } else { s.y - 1 }, 0);
        }
        let p = &mut self.progress;
        let next_layer = |p: &mut Pos| {
            *p = Pos::new(0, if up { p.y + 1 } else { p.y - 1 }, 0);
            (up && p.y >= s.y) || (!up && p.y <= -1)
        };
        if p.z % 2 == 0 {
            p.x += 1;
            if p.x >= s.x {
                *p = Pos::new(s.x - 1, p.y, p.z + 1);
                if p.z >= s.z && next_layer(p) {
                    self.reset();
                    return IterResult::AtEnd;
                }
            }
        } else {
            p.x -= 1;
            if p.x <= -1 {
                *p = Pos::new(0, p.y, p.z + 1);
                if p.z >= s.z && next_layer(p) {
                    self.reset();
                    return IterResult::AtEnd;
                }
            }
        }
        IterResult::NewBlock
    }

    pub fn info<'s>(&self, st: &'s Structure, local: Pos) -> Option<PositionInfo<'s>> {
        Some(PositionInfo {
            local,
            state: st.state_at(local)?,
            tile_entity: st.tile_entity_at(local),
            entities: if self.include_entities {
                st.entities_at(local)
            } else {
                &[]
            },
        })
    }

    /// `increment`/`decrement` with a skip condition: also skips positions that already match.
    pub fn advance(
        &mut self,
        up: bool,
        skip: &SkipFn,
        world: &dyn World,
        st: &Structure,
        b: &mut dyn Builder,
    ) -> IterResult {
        let mut count = 0usize;
        loop {
            if self.step(up) == IterResult::AtEnd {
                return IterResult::AtEnd;
            }
            let local = self.progress();
            let world_pos = st.world_pos(local);
            let Some(info) = self.info(st, local) else {
                return IterResult::NewBlock;
            };
            if skip(&info, world_pos, world, st, &*b) {
            } else if !self.removing
                && world_matches_blueprint(world, st, &*b, world_pos, info.state, info.tile_entity)
                && info.entities.is_empty()
            {
                b.on_success(local, &[], false);
            } else {
                return IterResult::NewBlock;
            }
            // Java checks the limit after the do-while body with a post-increment.
            if count >= b.max_blocks_checked_per_call() {
                return IterResult::ConfigLimit;
            }
            count += 1;
        }
    }
}

/// `StructurePlacer`.
pub struct StructurePlacer {
    pub iterator: BlueprintIterator,
}

/// One iteration direction plus skip condition (the Java `Supplier<Result>`).
pub struct Iteration<'f> {
    pub up: bool,
    pub skip: Box<SkipFn<'f>>,
}

impl StructurePlacer {
    pub fn new(st: &Structure) -> Self {
        Self {
            iterator: BlueprintIterator::new(st.size()),
        }
    }

    /// `executeStructureStep`, on the placer's own iterator.
    #[allow(clippy::too_many_arguments)] // mirrors StructurePlacer.executeStructureStep
    pub fn execute_step(
        &mut self,
        world: &mut dyn World,
        st: &Structure,
        b: &mut dyn Builder,
        input_pos: Pos,
        operation: Operation,
        iteration: &Iteration,
        include_entities: bool,
    ) -> PhaseResult {
        let mut it = std::mem::replace(&mut self.iterator, BlueprintIterator::new(st.size()));
        let r = Self::execute_step_with(
            &mut it,
            world,
            st,
            b,
            input_pos,
            operation,
            iteration,
            include_entities,
        );
        self.iterator = it;
        r
    }

    /// `executeStructureStep` with a given iterator (e.g. the frame iterator).
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    pub fn execute_step_with(
        it: &mut BlueprintIterator,
        world: &mut dyn World,
        st: &Structure,
        b: &mut dyn Builder,
        input_pos: Pos,
        operation: Operation,
        iteration: &Iteration,
        include_entities: bool,
    ) -> PhaseResult {
        let mut required = Vec::new();
        if include_entities {
            it.include_entities();
        }
        it.set_progress(input_pos);

        let mut result = it.advance(iteration.up, &*iteration.skip, &*world, st, b);
        let mut last;
        let mut count = 0usize;

        while result == IterResult::NewBlock {
            let local = it.progress();
            let world_pos = st.world_pos(local);
            last = it.prev_progress();

            if count >= b.steps_per_call() {
                return PhaseResult {
                    iterator_pos: last,
                    block: BlockPlacementResult {
                        world_pos,
                        kind: ResultKind::LimitReached,
                        required_items: required,
                    },
                };
            }

            let Some(local_state) = st.state_at(local).cloned() else {
                result = it.advance(iteration.up, &*iteration.skip, &*world, st, b);
                continue;
            };
            if world.is_outside_build_height(world_pos) {
                result = it.advance(iteration.up, &*iteration.skip, &*world, st, b);
                continue;
            }
            let te = st.tile_entity_at(local).cloned();

            let block = match operation {
                Operation::BlockRemoval => {
                    if !b.creative() && !world.block(world_pos).is_air() {
                        BlockPlacementResult::new(world_pos, ResultKind::BreakBlock)
                    } else {
                        world.remove_block(world_pos);
                        BlockPlacementResult::new(world_pos, ResultKind::Success)
                    }
                }
                Operation::WaterRemoval => {
                    let ws = world.block(world_pos);
                    if st.rules.has_fluid(&ws) {
                        remove_fluid(world, world_pos, &ws, st.rules);
                    }
                    BlockPlacementResult::new(world_pos, ResultKind::Success)
                }
                Operation::GetResRequirements => {
                    let r = resource_requirements(
                        it,
                        world,
                        st,
                        b,
                        world_pos,
                        local,
                        &local_state,
                        te.as_ref(),
                    );
                    required.extend(r.required_items.iter().cloned());
                    r
                }
                Operation::SpawnEntity => spawn_entities(it, world, st, b, world_pos, local),
                Operation::BlockPlacement => place(
                    it,
                    world,
                    st,
                    b,
                    world_pos,
                    local,
                    &local_state,
                    te.as_ref(),
                ),
            };
            count += 1;

            if block.kind == ResultKind::Fail
                || (operation != Operation::GetResRequirements
                    && matches!(
                        block.kind,
                        ResultKind::MissingItems | ResultKind::BreakBlock
                    ))
            {
                return PhaseResult {
                    iterator_pos: last,
                    block,
                };
            }

            last = local;
            result = it.advance(iteration.up, &*iteration.skip, &*world, st, b);

            if operation != Operation::GetResRequirements && count >= b.steps_per_call() {
                return PhaseResult {
                    iterator_pos: last,
                    block,
                };
            }
        }

        if result == IterResult::AtEnd {
            it.reset();
            let p = it.progress();
            return PhaseResult {
                iterator_pos: p,
                block: BlockPlacementResult {
                    world_pos: p,
                    kind: ResultKind::Finished,
                    required_items: required,
                },
            };
        }
        let p = it.progress();
        PhaseResult {
            iterator_pos: p,
            block: BlockPlacementResult {
                world_pos: st.world_pos(p),
                kind: ResultKind::LimitReached,
                required_items: required,
            },
        }
    }

    /// `clearWaterStep`: clears fluids from one layer (top down) where the blueprint has none.
    pub fn clear_water_step(
        &self,
        world: &mut dyn World,
        st: &Structure,
        input_pos: Pos,
    ) -> PhaseResult {
        let size = st.size();
        let y = if input_pos.y == -1 {
            size.y - 1
        } else {
            input_pos.y
        };
        for x in 0..size.x {
            for z in 0..size.z {
                let local = Pos::new(x, y, z);
                let Some(state) = st.state_at(local) else {
                    continue;
                };
                if st.rules.has_fluid(state)
                    || state.name == crate::rules::SUBSTITUTION
                    || state.name == crate::rules::FLUID_SUBSTITUTION
                {
                    continue;
                }
                let wp = st.world_pos(local);
                let ws = world.block(wp);
                if !st.rules.has_fluid(&ws) {
                    continue;
                }
                if ws
                    .properties
                    .get("waterlogged")
                    .is_some_and(|v| v == "true")
                {
                    world.set_block(wp, ws.with("waterlogged", "false")); // BucketPickup
                } else if st.rules.is_liquid_only(&ws)
                    || matches!(
                        ws.name.as_str(),
                        "minecraft:kelp"
                            | "minecraft:kelp_plant"
                            | "minecraft:seagrass"
                            | "minecraft:tall_seagrass"
                    )
                {
                    world.set_block(wp, BlockState::air());
                }
            }
        }
        let progress = Pos::new(0, y, 0);
        let next = Pos::new(0, y - 1, 0);
        let kind = if y <= 0 {
            ResultKind::Finished
        } else {
            ResultKind::Success
        };
        let shown = if y <= 0 { progress } else { next };
        PhaseResult {
            iterator_pos: next,
            block: BlockPlacementResult::new(st.world_pos(shown), kind),
        }
    }
}

fn remove_fluid(world: &mut dyn World, pos: Pos, ws: &BlockState, rules: &dyn BlockRules) {
    if ws
        .properties
        .get("waterlogged")
        .is_some_and(|v| v == "true")
    {
        world.set_block(pos, ws.clone().with("waterlogged", "false"));
    } else if rules.is_liquid_only(ws) || rules.has_fluid(ws) {
        world.set_block(pos, BlockState::air());
    }
}

fn entity_world_pos(st: &Structure, e: &Compound) -> Option<[f64; 3]> {
    let Some(Value::List(p)) = e.get("Pos") else {
        return None;
    };
    let v: Vec<f64> = p
        .iter()
        .filter_map(|v| {
            if let Value::Double(d) = v {
                Some(*d)
            } else {
                None
            }
        })
        .collect();
    let o = st.world_pos(Pos::default());
    (v.len() == 3).then(|| {
        [
            v[0] + f64::from(o.x),
            v[1] + f64::from(o.y),
            v[2] + f64::from(o.z),
        ]
    })
}

/// Spawns the blueprint entities at `local`. Returns `MissingItems` if the builder lacks them.
fn spawn_entities(
    it: &BlueprintIterator,
    world: &mut dyn World,
    st: &Structure,
    b: &mut dyn Builder,
    world_pos: Pos,
    local: Pos,
) -> BlockPlacementResult {
    let entities: Vec<Compound> = if it.include_entities {
        st.entities_at(local).to_vec()
    } else {
        Vec::new()
    };
    for e in entities {
        if let Some(r) = spawn_entity(world, st, b, world_pos, local, e, true) {
            return r;
        }
    }
    BlockPlacementResult::new(world_pos, ResultKind::Success)
}

fn spawn_entity(
    world: &mut dyn World,
    st: &Structure,
    b: &mut dyn Builder,
    world_pos: Pos,
    local: Pos,
    mut e: Compound,
    skip_text_display: bool,
) -> Option<BlockPlacementResult> {
    let Some(Value::String(id)) = e.get("id").cloned() else {
        return None;
    };
    let pos = entity_world_pos(st, &e)?;
    if world.has_entity_at(&id, pos) || (st.rules.is_mob(&e) && !b.creative()) {
        return None;
    }
    if skip_text_display && id == "minecraft:text_display" && (!b.creative() || b.fancy()) {
        return None;
    }
    let required = match st.rules.entity_items(&e) {
        Some(items) => items,
        None if b.creative() => Vec::new(),
        None => return None, // only entities we know how to pay for
    };
    if !b.creative() && !b.has_items(&required) {
        return Some(BlockPlacementResult {
            world_pos,
            kind: ResultKind::MissingItems,
            required_items: required,
        });
    }
    e.insert(
        "Pos".into(),
        Value::List(pos.iter().map(|d| Value::Double(*d)).collect()),
    );
    let o = st.world_pos(Pos::default());
    for (k, off) in [("TileX", o.x), ("TileY", o.y), ("TileZ", o.z)] {
        if let Some(Value::Int(v)) = e.get(k).cloned() {
            e.insert(k.into(), Value::Int(v + off));
        }
    }
    e.remove("UUID"); // Java assigns a fresh UUID
    world.add_entity(e);
    b.consume(&required);
    b.on_entity_success(local, &required);
    None
}

/// `StructurePlacer.handleBlockPlacement`.
#[allow(clippy::too_many_arguments)]
fn place(
    it: &BlueprintIterator,
    world: &mut dyn World,
    st: &Structure,
    b: &mut dyn Builder,
    world_pos: Pos,
    local: Pos,
    local_state: &BlockState,
    te: Option<&Compound>,
) -> BlockPlacementResult {
    let world_state = world.block(world_pos);
    let same_block = world_state.name == local_state.name && te.is_none();

    if !world_state.is_air() && !b.allow_replace() {
        return BlockPlacementResult::new(world_pos, ResultKind::BreakBlock);
    }

    // Entities are also placed here (marked "todo remove" in Structurize).
    let entities: Vec<Compound> = if it.include_entities {
        st.entities_at(local).to_vec()
    } else {
        Vec::new()
    };
    for e in entities {
        if let Some(r) = spawn_entity(world, st, b, world_pos, local, e, false) {
            return r;
        }
    }

    if world_matches_blueprint(&*world, st, &*b, world_pos, local_state, te) {
        return BlockPlacementResult::new(world_pos, ResultKind::Success);
    }

    let removal = Handler::for_state(st, &world_state);
    let placement = Handler::for_state(st, local_state);

    let mut required = Vec::new();
    if !same_block && !b.creative() {
        required = placement
            .required_items(&*world, st, &*b, world_pos, local_state, te)
            .into_iter()
            .filter(|s| !b.is_stack_free(s))
            .collect();
        if !b.has_items(&required) {
            return BlockPlacementResult {
                world_pos,
                kind: ResultKind::MissingItems,
                required_items: required,
            };
        }
    }

    if !world_state.is_air()
        && !same_block
        && local_state
            .properties
            .get("half")
            .is_none_or(|h| h != "upper")
    {
        removal.handle_removal(world, st, b, world_pos);
    }

    b.pre_placement(world_pos, local_state, &required);

    let action = placement.handle(world, st, b, world_pos, local_state, te);
    if action == crate::handlers::Action::Deny {
        placement.handle_removal(world, st, b, world_pos);
        return BlockPlacementResult::new(world_pos, ResultKind::Fail);
    }
    b.on_success(local, &required, true);
    if action == crate::handlers::Action::Pass {
        return BlockPlacementResult::new(world_pos, ResultKind::Success);
    }
    if !b.creative() && !same_block {
        b.consume(&required);
    }
    BlockPlacementResult::new(world_pos, ResultKind::Success)
}

/// `StructurePlacer.getResourceRequirements`.
#[allow(clippy::too_many_arguments)]
fn resource_requirements(
    it: &BlueprintIterator,
    world: &dyn World,
    st: &Structure,
    b: &dyn Builder,
    world_pos: Pos,
    local: Pos,
    local_state: &BlockState,
    te: Option<&Compound>,
) -> BlockPlacementResult {
    let world_state = world.block(world_pos);
    let same_block = world_state.name == local_state.name && te.is_none();
    let mut required = Vec::new();
    if it.include_entities {
        for e in st.entities_at(local) {
            let (Some(Value::String(id)), Some(pos)) = (e.get("id"), entity_world_pos(st, e))
            else {
                continue;
            };
            if world.has_entity_at(id, pos) {
                continue;
            }
            let Some(items) = st.rules.entity_items(e) else {
                return BlockPlacementResult::new(world_pos, ResultKind::Fail);
            };
            required.extend(items);
        }
    }
    if world_matches_blueprint(world, st, b, world_pos, local_state, te) {
        if required.is_empty() {
            return BlockPlacementResult::new(world_pos, ResultKind::Success);
        }
        return BlockPlacementResult {
            world_pos,
            kind: ResultKind::MissingItems,
            required_items: required,
        };
    }
    if !same_block {
        let h = Handler::for_state(st, local_state);
        required.extend(
            h.required_items(world, st, b, world_pos, local_state, te)
                .into_iter()
                .filter(|s| !b.is_stack_free(s)),
        );
    }
    BlockPlacementResult {
        world_pos,
        kind: ResultKind::MissingItems,
        required_items: required,
    }
}

#[cfg(test)]
mod resource_tests {
    use super::*;
    use crate::{HeuristicRules, MemoryWorld, WorkerBuilder};

    #[test]
    fn unknown_entity_fails_resource_scan_instead_of_returning_an_empty_list() {
        let mut blueprint = Blueprint::new(1, 1, 1);
        blueprint.stored_primary_offset = Some(Pos::new(0, 0, 0));
        blueprint.entities.push(
            [
                ("id".into(), Value::String("example:unknown".into())),
                (
                    "Pos".into(),
                    Value::List(vec![
                        Value::Double(0.0),
                        Value::Double(0.0),
                        Value::Double(0.0),
                    ]),
                ),
            ]
            .into(),
        );
        let rules = HeuristicRules;
        let structure = Structure::new(&blueprint, Pos::new(0, 0, 0), &rules);
        let mut placer = StructurePlacer::new(&structure);
        let mut world = MemoryWorld::default();
        let mut builder = WorkerBuilder::default();
        let iteration = Iteration {
            up: true,
            skip: Box::new(|_, _, _, _, _| false),
        };
        let result = placer.execute_step(
            &mut world,
            &structure,
            &mut builder,
            NULL_POS,
            Operation::GetResRequirements,
            &iteration,
            true,
        );
        assert_eq!(result.block.kind, ResultKind::Fail);
    }
}
