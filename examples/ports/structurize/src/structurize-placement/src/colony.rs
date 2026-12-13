//! How a MineColonies builder walks through a blueprint: build stages and their skip rules.
//! Port of `AbstractEntityAIStructure.structureStep`, `BuildingProgressStage`,
//! `BuildingStructureHandler` and `BlueprintFrameIterator` setup.

use std::collections::HashMap;

use fastnbt::Value;
use structurize_blueprint::{BlockState, Pos, TAG_BLUEPRINT_DATA};

use crate::placer::{
    BlueprintIterator, Builder, Iteration, NULL_POS, Operation, PhaseResult, PositionInfo,
    ResultKind, Structure, StructurePlacer,
};
use crate::rules::ItemStack;
use crate::world::World;

/// `BuildingProgressStage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    Clear,
    BuildFrame,
    BuildSolid,
    WeakSolid,
    ClearWater,
    ClearNonSolids,
    Decorate,
    Spawn,
    Remove,
    RemoveWater,
}

/// Stages for a new building (level 0, no parent).
pub const NEW_BUILDING: &[Stage] = &[
    Stage::Clear,
    Stage::BuildFrame,
    Stage::BuildSolid,
    Stage::WeakSolid,
    Stage::ClearWater,
    Stage::ClearNonSolids,
    Stage::Decorate,
    Stage::Spawn,
];
/// Stages for an upgrade or repair: no clearing and no frame.
pub const UPGRADE: &[Stage] = &[
    Stage::BuildSolid,
    Stage::WeakSolid,
    Stage::ClearWater,
    Stage::ClearNonSolids,
    Stage::Decorate,
    Stage::Spawn,
];
/// Stages for removing a building.
pub const REMOVAL: &[Stage] = &[Stage::RemoveWater, Stage::Remove];

/// Blueprint tags MineColonies uses for frames (`SchematicTagConstants`).
pub const TAG_H_FRAME: &str = "hframe";
pub const TAG_V_FRAME: &str = "vframe";

/// A builder that knows which stage it is in (`BuildingStructureHandler.allowReplace` depends on it).
pub trait StageBuilder: Builder {
    fn set_stage(&mut self, stage: Stage);
}

/// `BuildingStructureHandler`: a colony builder with an inventory.
#[derive(Debug, Clone)]
pub struct WorkerBuilder {
    pub stage: Stage,
    pub inventory: HashMap<String, u64>,
    /// Never runs out of items (but still records what was consumed).
    pub unlimited: bool,
    /// The block used for solid placeholders (`getSolidSubstitution`).
    pub solid: BlockState,
    pub consumed: HashMap<String, u64>,
    pub received: HashMap<String, u64>,
}

impl Default for WorkerBuilder {
    fn default() -> Self {
        Self {
            stage: Stage::Clear,
            inventory: HashMap::new(),
            unlimited: false,
            solid: BlockState::new("minecraft:dirt"),
            consumed: HashMap::new(),
            received: HashMap::new(),
        }
    }
}

impl Builder for WorkerBuilder {
    fn creative(&self) -> bool {
        false // Constants.BUILDER_INF_RESOURECES
    }
    fn fancy(&self) -> bool {
        true
    }
    fn allow_replace(&self) -> bool {
        self.stage != Stage::Clear
    }
    fn steps_per_call(&self) -> usize {
        1
    }
    fn max_blocks_checked_per_call(&self) -> usize {
        10_000
    }
    fn is_stack_free(&self, s: &ItemStack) -> bool {
        s.is_empty() || s.id.ends_with("_leaves") || s.id == "minecolonies:decorationcontroller"
    }
    fn has_items(&self, items: &[ItemStack]) -> bool {
        if self.unlimited {
            return true;
        }
        let mut need: HashMap<&str, u64> = HashMap::new();
        for i in items {
            *need.entry(&i.id).or_default() += u64::from(i.count);
        }
        need.iter()
            .all(|(id, n)| self.inventory.get(*id).copied().unwrap_or(0) >= *n)
    }
    fn consume(&mut self, items: &[ItemStack]) {
        for i in items {
            *self.consumed.entry(i.id.clone()).or_default() += u64::from(i.count);
            if let Some(n) = self.inventory.get_mut(&i.id) {
                *n = n.saturating_sub(u64::from(i.count));
            }
        }
    }
    fn receive(&mut self, items: Vec<ItemStack>) {
        for i in items {
            *self.received.entry(i.id.clone()).or_default() += u64::from(i.count);
            *self.inventory.entry(i.id).or_default() += u64::from(i.count);
        }
    }
    fn solid_block_for(&self, _world_pos: Pos) -> BlockState {
        self.solid.clone()
    }
}

impl StageBuilder for WorkerBuilder {
    fn set_stage(&mut self, stage: Stage) {
        self.stage = stage;
    }
}

/// What one builder step ended with.
#[derive(Debug, Clone, PartialEq)]
pub enum StepOutcome {
    /// Placed (or skipped) something; call again.
    Continue,
    /// The builder must fetch these items first.
    NeedsItems(Vec<ItemStack>),
    /// The builder must mine this world block first (`MINE_BLOCK`).
    MineBlock(Pos),
    /// All stages are done (`COMPLETE_BUILD`).
    Complete,
}

fn is_hut(s: &BlockState) -> bool {
    s.namespace() == "minecolonies"
        && (s.name.starts_with("minecolonies:blockhut")
            || matches!(
                s.name.as_str(),
                "minecolonies:simplequarry" | "minecolonies:mediumquarry"
            ))
}

/// `DONT_TOUCH_PREDICATE`.
fn dont_touch(info: &PositionInfo, world_pos: Pos, world: &dyn World, st: &Structure) -> bool {
    let ws = world.block(world_pos);
    st.rules.is_builder_undestroyable(&ws)
        || ws.name == "minecraft:bedrock"
        || is_hut(info.state) && st.center == world_pos
}

/// `AbstractEntityAIStructure.isDecoItem`.
fn is_deco(st: &Structure, s: &BlockState) -> bool {
    st.rules.is_deco(s)
}

/// Reads `hframe`/`vframe` tags from the anchor's blueprint data (positions relative to the anchor).
fn frame_tags(st: &Structure) -> (Vec<Pos>, Vec<Pos>) {
    let anchor = st.blueprint.primary_offset();
    let (mut h, mut v) = (Vec::new(), Vec::new());
    let Some(te) = st.tile_entity_at(anchor) else {
        return (h, v);
    };
    let Some(Value::Compound(data)) = te.get(TAG_BLUEPRINT_DATA) else {
        return (h, v);
    };
    let Some(Value::List(entries)) = data.get("posTagMap") else {
        return (h, v);
    };
    for e in entries {
        let Value::Compound(e) = e else { continue };
        let Some(Value::Compound(p)) = e.get("tagPos") else {
            continue;
        };
        let int = |k: &str| {
            if let Some(Value::Int(i)) = p.get(k) {
                *i
            } else {
                0
            }
        };
        let pos = Pos::new(
            int("x") + anchor.x,
            int("y") + anchor.y,
            int("z") + anchor.z,
        );
        let Some(Value::List(tags)) = e.get("tagNameList") else {
            continue;
        };
        let names: Vec<&str> = tags
            .iter()
            .filter_map(|t| match t {
                Value::Compound(c) => match c.get("tagName") {
                    Some(Value::String(s)) => Some(s.as_str()),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        if names.contains(&TAG_H_FRAME) {
            h.push(pos);
        }
        if names.contains(&TAG_V_FRAME) {
            v.push(pos);
        }
    }
    (h, v)
}

/// A building job: the stage list plus saved progress (`structurePlacer` + `building.getProgress()`).
pub struct BuildJob {
    pub stages: Vec<Stage>,
    pub stage_index: usize,
    pub progress: Pos,
    pub placer: StructurePlacer,
    frame: Option<BlueprintIterator>,
}

impl BuildJob {
    pub fn new(st: &Structure, stages: &[Stage]) -> Self {
        Self {
            stages: stages.to_vec(),
            stage_index: 0,
            progress: NULL_POS,
            placer: StructurePlacer::new(st),
            frame: None,
        }
    }

    pub fn stage(&self) -> Option<Stage> {
        self.stages.get(self.stage_index).copied()
    }

    /// One call of `structureStep`.
    pub fn step(
        &mut self,
        world: &mut dyn World,
        st: &Structure,
        b: &mut dyn StageBuilder,
    ) -> StepOutcome {
        let Some(stage) = self.stage() else {
            return StepOutcome::Complete;
        };
        b.set_stage(stage);
        let progress = self.progress;

        let skip_building =
            |info: &PositionInfo, p: Pos, w: &dyn World, st: &Structure, _b: &dyn Builder| {
                !st.rules.can_float_in_air(info.state)
                    || is_deco(st, info.state)
                    || dont_touch(info, p, w, st)
            };

        let result: PhaseResult = match stage {
            Stage::BuildFrame => {
                if self.frame.is_none() {
                    let (h, v) = frame_tags(st);
                    if h.len() >= 2 || !v.is_empty() {
                        self.frame = Some(BlueprintIterator::frame(st.size(), &h, &v));
                    }
                }
                match self.frame.as_mut() {
                    None => PhaseResult {
                        iterator_pos: Pos::default(),
                        block: crate::placer::BlockPlacementResult {
                            world_pos: Pos::default(),
                            kind: ResultKind::Finished,
                            required_items: Vec::new(),
                        },
                    },
                    Some(it) => {
                        let iteration = Iteration {
                            up: true,
                            skip: Box::new(skip_building),
                        };
                        StructurePlacer::execute_step_with(
                            it,
                            world,
                            st,
                            b,
                            progress,
                            Operation::BlockPlacement,
                            &iteration,
                            false,
                        )
                    }
                }
            }
            Stage::BuildSolid => {
                let iteration = Iteration {
                    up: true,
                    skip: Box::new(skip_building),
                };
                self.placer.execute_step(
                    world,
                    st,
                    b,
                    progress,
                    Operation::BlockPlacement,
                    &iteration,
                    false,
                )
            }
            Stage::WeakSolid => {
                let iteration = Iteration {
                    up: true,
                    skip: Box::new(
                        |info: &PositionInfo,
                         p: Pos,
                         w: &dyn World,
                         st: &Structure,
                         _b: &dyn Builder| {
                            !st.rules.is_weak_solid(info.state) || dont_touch(info, p, w, st)
                        },
                    ),
                };
                self.placer.execute_step(
                    world,
                    st,
                    b,
                    progress,
                    Operation::BlockPlacement,
                    &iteration,
                    false,
                )
            }
            Stage::ClearWater => self.placer.clear_water_step(world, st, progress),
            Stage::ClearNonSolids => {
                let iteration = Iteration {
                    up: false,
                    skip: Box::new(
                        |info: &PositionInfo,
                         p: Pos,
                         w: &dyn World,
                         st: &Structure,
                         _b: &dyn Builder| {
                            !info.state.is_air()
                                || w.block(p).is_air()
                                || dont_touch(info, p, w, st)
                        },
                    ),
                };
                self.placer.execute_step(
                    world,
                    st,
                    b,
                    progress,
                    Operation::BlockPlacement,
                    &iteration,
                    false,
                )
            }
            Stage::Decorate => {
                let iteration = Iteration {
                    up: true,
                    skip: Box::new(
                        |info: &PositionInfo,
                         p: Pos,
                         w: &dyn World,
                         st: &Structure,
                         _b: &dyn Builder| {
                            (!is_deco(st, info.state) && st.rules.is_any_solid(info.state))
                                || dont_touch(info, p, w, st)
                        },
                    ),
                };
                self.placer.execute_step(
                    world,
                    st,
                    b,
                    progress,
                    Operation::BlockPlacement,
                    &iteration,
                    false,
                )
            }
            Stage::Spawn => {
                if !st.has_entities() {
                    PhaseResult {
                        iterator_pos: Pos::default(),
                        block: crate::placer::BlockPlacementResult {
                            world_pos: Pos::default(),
                            kind: ResultKind::Finished,
                            required_items: Vec::new(),
                        },
                    }
                } else {
                    let iteration = Iteration {
                        up: true,
                        skip: Box::new(
                            |info: &PositionInfo,
                             p: Pos,
                             w: &dyn World,
                             st: &Structure,
                             _b: &dyn Builder| {
                                info.entities.is_empty() || dont_touch(info, p, w, st)
                            },
                        ),
                    };
                    self.placer.execute_step(
                        world,
                        st,
                        b,
                        progress,
                        Operation::SpawnEntity,
                        &iteration,
                        true,
                    )
                }
            }
            Stage::RemoveWater => {
                self.placer.iterator.set_removing();
                let iteration = Iteration {
                    up: false,
                    skip: Box::new(
                        |info: &PositionInfo,
                         _p: Pos,
                         _w: &dyn World,
                         st: &Structure,
                         _b: &dyn Builder| {
                            !st.rules.has_fluid(info.state)
                        },
                    ),
                };
                self.placer.execute_step(
                    world,
                    st,
                    b,
                    progress,
                    Operation::WaterRemoval,
                    &iteration,
                    false,
                )
            }
            Stage::Remove => {
                self.placer.iterator.set_removing();
                let iteration = Iteration {
                    up: false,
                    skip: Box::new(
                        |info: &PositionInfo,
                         p: Pos,
                         w: &dyn World,
                         st: &Structure,
                         _b: &dyn Builder| {
                            let s = info.state;
                            if s.is_air()
                                || matches!(
                                    s.name.as_str(),
                                    crate::rules::SOLID_SUBSTITUTION
                                        | crate::rules::SUBSTITUTION
                                        | crate::rules::FLUID_SUBSTITUTION
                                )
                            {
                                return true;
                            }
                            let ws = w.block(p);
                            ws.is_air()
                                || st.rules.is_builder_undestroyable(&ws)
                                || ws.name == "minecraft:water"
                        },
                    ),
                };
                self.placer.execute_step(
                    world,
                    st,
                    b,
                    progress,
                    Operation::BlockRemoval,
                    &iteration,
                    true,
                )
            }
            Stage::Clear => {
                let iteration = Iteration {
                    up: false,
                    skip: Box::new(
                        |info: &PositionInfo,
                         p: Pos,
                         w: &dyn World,
                         st: &Structure,
                         _b: &dyn Builder| {
                            if info.state.name == crate::rules::FLUID_SUBSTITUTION {
                                return true;
                            }
                            let ws = w.block(p);
                            st.rules.is_builder_undestroyable(&ws)
                                || ws.name == "minecraft:bedrock"
                                || ws.is_air()
                                || st.rules.has_fluid(&ws)
                        },
                    ),
                };
                self.placer.execute_step(
                    world,
                    st,
                    b,
                    progress,
                    Operation::BlockRemoval,
                    &iteration,
                    false,
                )
            }
        };

        match result.block.kind {
            ResultKind::Finished => {
                self.frame = None;
                self.stage_index += 1;
                self.progress = NULL_POS;
                if self.stage().is_none() {
                    return StepOutcome::Complete;
                }
            }
            _ => self.progress = result.iterator_pos,
        }
        match result.block.kind {
            ResultKind::MissingItems => StepOutcome::NeedsItems(result.block.required_items),
            ResultKind::BreakBlock => StepOutcome::MineBlock(result.block.world_pos),
            _ => StepOutcome::Continue,
        }
    }
}

/// The worker mines a block (`MINE_BLOCK`): drops go into the inventory.
pub fn mine_block(world: &mut dyn World, st: &Structure, b: &mut dyn Builder, pos: Pos) {
    let state = world.block(pos);
    b.receive(st.rules.drops(&state));
    world.remove_block(pos);
}

/// Runs a job until it completes, mining blocks as asked. Returns the number of steps, or the
/// missing items if the builder cannot get them (with `unlimited` builders this never happens).
pub fn run_to_completion(
    job: &mut BuildJob,
    world: &mut dyn World,
    st: &Structure,
    b: &mut dyn StageBuilder,
    max_steps: usize,
) -> Result<usize, StepOutcome> {
    for step in 0..max_steps {
        match job.step(world, st, b) {
            StepOutcome::Complete => return Ok(step + 1),
            StepOutcome::Continue => {}
            StepOutcome::MineBlock(p) => mine_block(world, st, b, p),
            needs @ StepOutcome::NeedsItems(_) => return Err(needs),
        }
    }
    Err(StepOutcome::Continue)
}

/// `AbstractEntityAIStructureWithWorkOrder.RequestStage`: the passes over the blueprint that
/// count what the builder will need.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestStage {
    SolidFrame,
    Solid,
    WeakSolid,
    Deco,
    Entities,
}

/// `requestMaterials`: walks the blueprint in the builder's order and lists the items it needs.
/// Each [`step`](Self::step) is one call of the Java method; the frame pass is skipped for
/// buildings above level 1, as in Java.
pub struct MaterialRequest {
    pub stage: Option<RequestStage>,
    pub progress: Pos,
    placer: StructurePlacer,
    frame: Option<BlueprintIterator>,
    /// The target building's current level (`colonyBuilding.getBuildingLevel()`), 0 for none.
    building_level: i32,
}

impl MaterialRequest {
    pub fn new(st: &Structure, building_level: i32) -> Self {
        Self {
            stage: Some(RequestStage::SolidFrame),
            progress: NULL_POS,
            placer: StructurePlacer::new(st),
            frame: None,
            building_level,
        }
    }

    fn next_stage(&mut self) {
        use RequestStage::*;
        self.stage = match self.stage {
            Some(SolidFrame) => Some(Solid),
            Some(Solid) => Some(WeakSolid),
            Some(WeakSolid) => Some(Deco),
            Some(Deco) => Some(Entities),
            _ => None,
        };
        self.progress = NULL_POS;
    }

    /// One call: the items found in this call, and whether the count is complete.
    pub fn step(
        &mut self,
        world: &mut dyn World,
        st: &Structure,
        b: &mut dyn Builder,
    ) -> (Vec<ItemStack>, bool) {
        let Some(stage) = self.stage else {
            return (Vec::new(), true);
        };
        let skip_building =
            |info: &PositionInfo, p: Pos, w: &dyn World, st: &Structure, _b: &dyn Builder| {
                !st.rules.can_float_in_air(info.state)
                    || is_deco(st, info.state)
                    || dont_touch(info, p, w, st)
            };
        let op = Operation::GetResRequirements;
        let progress = self.progress;
        let result = match stage {
            RequestStage::SolidFrame => {
                if self.building_level > 1 {
                    self.next_stage();
                    return (Vec::new(), false);
                }
                if self.frame.is_none() {
                    let (h, v) = frame_tags(st);
                    if h.len() >= 2 || !v.is_empty() {
                        self.frame = Some(BlueprintIterator::frame(st.size(), &h, &v));
                    } else {
                        self.next_stage();
                        return (Vec::new(), false);
                    }
                }
                let it = self.frame.as_mut().expect("frame iterator");
                let iteration = Iteration {
                    up: true,
                    skip: Box::new(skip_building),
                };
                StructurePlacer::execute_step_with(
                    it, world, st, b, progress, op, &iteration, false,
                )
            }
            RequestStage::Solid => {
                let iteration = Iteration {
                    up: true,
                    skip: Box::new(skip_building),
                };
                self.placer
                    .execute_step(world, st, b, progress, op, &iteration, false)
            }
            RequestStage::WeakSolid => {
                let iteration = Iteration {
                    up: true,
                    skip: Box::new(
                        |info: &PositionInfo,
                         p: Pos,
                         w: &dyn World,
                         st: &Structure,
                         _b: &dyn Builder| {
                            dont_touch(info, p, w, st) || !st.rules.is_weak_solid(info.state)
                        },
                    ),
                };
                self.placer
                    .execute_step(world, st, b, progress, op, &iteration, false)
            }
            RequestStage::Deco => {
                let iteration = Iteration {
                    up: true,
                    skip: Box::new(
                        |info: &PositionInfo,
                         p: Pos,
                         w: &dyn World,
                         st: &Structure,
                         _b: &dyn Builder| {
                            dont_touch(info, p, w, st)
                                || (st.rules.is_any_solid(info.state) && !is_deco(st, info.state))
                        },
                    ),
                };
                self.placer
                    .execute_step(world, st, b, progress, op, &iteration, false)
            }
            RequestStage::Entities => {
                let iteration = Iteration {
                    up: true,
                    skip: Box::new(
                        |info: &PositionInfo,
                         p: Pos,
                         w: &dyn World,
                         st: &Structure,
                         _b: &dyn Builder| {
                            dont_touch(info, p, w, st) || info.entities.is_empty()
                        },
                    ),
                };
                self.placer
                    .execute_step(world, st, b, progress, op, &iteration, true)
            }
        };
        self.progress = result.iterator_pos;
        let items = result.block.required_items;
        if result.block.kind == ResultKind::Finished {
            if stage == RequestStage::Entities {
                self.stage = None;
                self.frame = None;
                return (items, true);
            }
            self.next_stage();
        }
        (items, false)
    }

    /// Runs the count to the end and returns everything, merged by item (in first-seen order).
    pub fn run(
        &mut self,
        world: &mut dyn World,
        st: &Structure,
        b: &mut dyn Builder,
        max_steps: usize,
    ) -> Vec<ItemStack> {
        let mut all: Vec<ItemStack> = Vec::new();
        for _ in 0..max_steps {
            let (items, done) = self.step(world, st, b);
            for i in items.into_iter().filter(|i| !i.is_empty()) {
                match all.iter_mut().find(|x| x.id == i.id && x.nbt == i.nbt) {
                    Some(x) => x.count += i.count,
                    None => all.push(i),
                }
            }
            if done {
                break;
            }
        }
        all
    }
}
