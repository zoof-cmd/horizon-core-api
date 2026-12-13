//! A colony's research: what is started and finished, and the effects that apply.
//! Port of `LocalResearch`, `LocalResearchTree`, `ResearchManager`, `ResearchEffectManager`
//! and `GlobalResearch.canResearch`/`startResearch`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::global::{
    BranchType, Cost, GlobalResearchTree, MAX_DEPTH, Requirement, Research, ResearchEffect,
};

/// `ResearchState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResearchState {
    #[default]
    NotStarted,
    InProgress,
    Finished,
}

/// `LocalResearch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalResearch {
    pub id: String,
    pub branch: String,
    pub depth: u32,
    pub state: ResearchState,
    pub progress: u32,
}

/// What the research code needs to know about the colony.
pub trait Colony {
    /// Every building of the colony as `(type id, level)`, e.g. `("minecolonies:university", 3)`.
    fn buildings(&self) -> Vec<(String, u32)>;
}

/// A plain list of buildings.
impl Colony for Vec<(String, u32)> {
    fn buildings(&self) -> Vec<(String, u32)> {
        self.clone()
    }
}

/// `ICommonRegisteredStructureManager.hasBuilding`: one building of `level`, or the levels of all
/// buildings of that type summed.
pub fn has_building(colony: &dyn Colony, id: &str, level: u32, single: bool) -> bool {
    let mut sum = 0;
    for (b, l) in colony.buildings() {
        if b == id {
            if single {
                if l >= level {
                    return true;
                }
            } else {
                sum += l;
                if sum >= level {
                    return true;
                }
            }
        }
    }
    false
}

/// `ResearchEffectManager`: the strongest effect of each id.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EffectManager {
    effects: HashMap<String, ResearchEffect>,
}

impl EffectManager {
    /// `getEffectStrength`: 0 when the colony lacks the effect.
    pub fn strength(&self, id: &str) -> f64 {
        self.effects.get(id).map_or(0.0, |e| e.strength)
    }

    pub fn has(&self, id: &str) -> bool {
        self.effects.contains_key(id)
    }

    pub fn apply(&mut self, effect: &ResearchEffect) {
        match self.effects.get(&effect.id) {
            Some(cur) if !effect.overrides(cur) => {}
            _ => {
                self.effects.insert(effect.id.clone(), effect.clone());
            }
        }
    }

    pub fn clear(&mut self) {
        self.effects.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &ResearchEffect> {
        self.effects.values()
    }
}

/// Why a research cannot start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartError {
    UnknownResearch,
    AlreadyStarted,
    /// `canResearch` is false: university level, parent not finished, exclusive sibling taken, or
    /// the branch's top level already researched.
    NotAvailable,
    RequirementNotMet(Requirement),
    MissingCosts,
}

/// Why a research cannot be reset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResetError {
    NotStarted,
    Immutable,
    HasStartedChildren,
}

/// Something that happened in a colony tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResearchEvent {
    /// An autostart research with costs is now available (`RESEARCH_AVAILABLE` message).
    Available(String),
    Started(String),
    Finished(String),
}

impl LocalResearch {
    /// `LocalResearchFactory.serialize`.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "state": self.state as u32,
            "id": self.id,
            "branch": self.branch,
            "progress": self.progress,
            "depth": self.depth,
        })
    }

    /// `LocalResearchFactory.deserialize`.
    pub fn from_json(v: &serde_json::Value) -> Option<Self> {
        let i = |k: &str| v.get(k).and_then(serde_json::Value::as_u64).unwrap_or(0);
        let s = |k: &str| {
            v.get(k)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        let state = match i("state") {
            0 => ResearchState::NotStarted,
            1 => ResearchState::InProgress,
            2 => ResearchState::Finished,
            _ => return None,
        };
        Some(Self {
            id: s("id")?,
            branch: s("branch")?,
            depth: i("depth") as u32,
            state,
            progress: i("progress") as u32,
        })
    }
}

/// `ResearchManager` + `LocalResearchTree` of one colony.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ColonyResearch {
    /// branch → id → research.
    tree: BTreeMap<String, BTreeMap<String, LocalResearch>>,
    /// In-progress research ids in start order (Java uses a `HashMap`; insertion order keeps it reproducible).
    in_progress: Vec<String>,
    complete: BTreeSet<String>,
    max_level_done: BTreeSet<String>,
    pub effects: EffectManager,
    /// Autostart researches not yet handled (`autoStartResearch`).
    autostart_pending: Vec<String>,
}

impl ColonyResearch {
    /// `new ResearchManager(colony)`.
    pub fn new(global: &GlobalResearchTree) -> Self {
        Self {
            autostart_pending: global.autostart.clone(),
            ..Self::default()
        }
    }

    pub fn get(&self, branch: &str, id: &str) -> Option<&LocalResearch> {
        self.tree.get(branch)?.get(id)
    }

    /// `hasCompletedResearch`: unknown researches count as done.
    pub fn has_completed(&self, global: &GlobalResearchTree, id: &str) -> bool {
        !global.has_research(id) || self.complete.contains(id)
    }

    pub fn is_complete(&self, id: &str) -> bool {
        self.complete.contains(id)
    }

    pub fn in_progress(&self) -> impl Iterator<Item = &LocalResearch> {
        self.in_progress
            .iter()
            .filter_map(|id| self.tree.values().find_map(|b| b.get(id)))
    }

    pub fn completed(&self) -> impl Iterator<Item = &String> {
        self.complete.iter()
    }

    pub fn branch_finished_highest_level(&self, branch: &str) -> bool {
        self.max_level_done.contains(branch)
    }

    /// `LocalResearchTree.addResearch`.
    pub fn add(&mut self, r: LocalResearch) {
        let branch = r.branch.clone();
        let map = self.tree.entry(branch.clone()).or_default();
        if map.contains_key(&r.id) {
            return;
        }
        match r.state {
            ResearchState::InProgress => self.in_progress.push(r.id.clone()),
            ResearchState::Finished => {
                self.in_progress.retain(|i| i != &r.id);
                self.complete.insert(r.id.clone());
            }
            ResearchState::NotStarted => {}
        }
        if r.depth == MAX_DEPTH {
            self.max_level_done.insert(branch);
        }
        map.insert(r.id.clone(), r);
    }

    fn finish(&mut self, id: &str) {
        self.in_progress.retain(|i| i != id);
        self.complete.insert(id.to_owned());
    }

    /// `GlobalResearch.hasResearchedChild`: any child started or finished.
    pub fn has_researched_child(&self, r: &Research) -> bool {
        r.children.iter().any(|c| self.get(&r.branch, c).is_some())
    }

    /// `GlobalResearch.canResearch`, for a university at `uni_level` out of `uni_max`.
    pub fn can_research(
        &self,
        global: &GlobalResearchTree,
        r: &Research,
        uni_level: u32,
        uni_max: u32,
    ) -> bool {
        let uni = if uni_level == uni_max {
            u32::MAX
        } else {
            uni_level
        };
        let parent = r
            .parent
            .as_ref()
            .and_then(|p| global.research(&r.branch, p));
        let parent_ok = match parent {
            None => true,
            Some(p) => {
                self.get(&r.branch, &p.id)
                    .is_some_and(|l| l.state == ResearchState::Finished)
                    && (!self.has_researched_child(p) || !p.only_child)
            }
        };
        self.get(&r.branch, &r.id).is_none()
            && uni >= r.depth
            && parent_ok
            && (r.depth < MAX_DEPTH || !self.branch_finished_highest_level(&r.branch))
    }

    /// `IResearchRequirement.isFulfilled` for this colony.
    pub fn requirement_met(
        &self,
        global: &GlobalResearchTree,
        colony: &dyn Colony,
        req: &Requirement,
    ) -> bool {
        match req {
            Requirement::Building {
                building,
                level,
                single,
            } => has_building(colony, building, *level, *single),
            Requirement::AlternateBuildings { buildings, level } => buildings
                .iter()
                .any(|b| has_building(colony, b, *level, false)),
            Requirement::Research { research } => self.has_completed(global, research),
        }
    }

    /// The level of the colony's best university (0 without one).
    pub fn university_level(colony: &dyn Colony) -> u32 {
        colony
            .buildings()
            .into_iter()
            .filter(|(b, _)| b == UNIVERSITY)
            .map(|(_, l)| l)
            .max()
            .unwrap_or(0)
    }

    /// `LocalResearchTree.attemptBeginResearch` for a survival player. `take_costs` is called once
    /// the research may start; it must take the items (`reduceBuildingThenPlayerInventory`) and return
    /// false if they are not there (`hasEnoughResources`). For creative players use [`Self::start_free`].
    pub fn try_start(
        &mut self,
        global: &GlobalResearchTree,
        colony: &dyn Colony,
        id: &str,
        uni_level: u32,
        uni_max: u32,
        take_costs: &mut dyn FnMut(&[Cost]) -> bool,
    ) -> Result<(), StartError> {
        let r = global.find(id).ok_or(StartError::UnknownResearch)?;
        if self.get(&r.branch, id).is_some() {
            return Err(StartError::AlreadyStarted);
        }
        if !self.can_research(global, r, uni_level, uni_max) {
            return Err(StartError::NotAvailable);
        }
        if let Some(req) = r
            .requirements
            .iter()
            .find(|q| !self.requirement_met(global, colony, q))
        {
            return Err(StartError::RequirementNotMet(req.clone()));
        }
        if !take_costs(&r.costs) {
            return Err(StartError::MissingCosts);
        }
        self.start_free(global, id);
        Ok(())
    }

    /// `GlobalResearch.startResearch`: no checks, no costs. Instant researches get full progress and
    /// finish on their next [`Self::research`] call.
    pub fn start_free(&mut self, global: &GlobalResearchTree, id: &str) {
        let Some(r) = global.find(id) else { return };
        if self.get(&r.branch, id).is_some() {
            return;
        }
        let progress = if r.instant { global.base_time(r) } else { 0 };
        self.add(LocalResearch {
            id: r.id.clone(),
            branch: r.branch.clone(),
            depth: r.depth,
            state: ResearchState::InProgress,
            progress,
        });
    }

    /// `LocalResearch.research`: one progress point. Returns true when the research finishes.
    pub fn research(&mut self, global: &GlobalResearchTree, id: &str) -> bool {
        let Some(r) = global.find(id) else {
            return false;
        };
        let need = global.base_time(r);
        let Some(local) = self.tree.get_mut(&r.branch).and_then(|b| b.get_mut(id)) else {
            return false;
        };
        if local.state != ResearchState::InProgress {
            return false;
        }
        local.progress += 1;
        if local.progress < need {
            return false;
        }
        local.state = ResearchState::Finished;
        for e in &r.effects {
            self.effects.apply(e);
        }
        self.finish(id);
        true
    }

    /// `BuildingUniversity.onColonyTick`: each assigned researcher advances one in-progress research.
    pub fn university_tick(
        &mut self,
        global: &GlobalResearchTree,
        researchers: usize,
    ) -> Vec<String> {
        let ids: Vec<String> = self.in_progress.iter().take(researchers).cloned().collect();
        ids.into_iter()
            .filter(|id| self.research(global, id))
            .collect()
    }

    /// `ResearchManager.checkAutoStartResearch`. Costless autostart researches start (and instant ones
    /// finish at once); ones with costs are only announced.
    ///
    /// Java leaves the state of a costless, non-instant autostart research unset, so it never
    /// progresses; here it starts `InProgress`, which is what the start message promises.
    pub fn check_autostart(
        &mut self,
        global: &GlobalResearchTree,
        colony: &dyn Colony,
    ) -> Vec<ResearchEvent> {
        let mut events = Vec::new();
        let mut done = Vec::new();
        let uni = Self::university_level(colony);
        for id in self.autostart_pending.clone() {
            let Some(r) = global.find(&id) else {
                done.push(id);
                continue;
            };
            if !r
                .requirements
                .iter()
                .all(|q| self.requirement_met(global, colony, q))
            {
                continue;
            }
            let unlockables = global
                .branch(&r.branch)
                .is_some_and(|b| b.kind == BranchType::Unlockables);
            if !unlockables && uni < r.depth {
                continue;
            }
            if self.in_progress.contains(&id) || self.has_completed(global, &id) {
                done.push(id);
                continue;
            }
            if !r.costs.is_empty() {
                events.push(ResearchEvent::Available(id.clone()));
            } else if r.instant {
                self.add(LocalResearch {
                    id: id.clone(),
                    branch: r.branch.clone(),
                    depth: r.depth,
                    state: ResearchState::Finished,
                    progress: global.base_time(r),
                });
                for e in &r.effects {
                    self.effects.apply(e);
                }
                events.push(ResearchEvent::Finished(id.clone()));
            } else {
                self.start_free(global, &id);
                events.push(ResearchEvent::Started(id.clone()));
            }
            done.push(id);
        }
        self.autostart_pending.retain(|i| !done.contains(i));
        events
    }

    /// `LocalResearchTree.attemptResetResearch`: stops a running research, or undoes a finished one
    /// whose children were not started (then recomputes the effects). The caller takes the reset cost
    /// (`researchResetCost` config) for finished researches.
    pub fn reset(&mut self, global: &GlobalResearchTree, id: &str) -> Result<(), ResetError> {
        let r = global.find(id).ok_or(ResetError::NotStarted)?;
        let state = self.get(&r.branch, id).ok_or(ResetError::NotStarted)?.state;
        match state {
            ResearchState::InProgress => self.remove(r),
            ResearchState::Finished => {
                if r.immutable {
                    // The UI hides the undo button for `no-reset` researches.
                    return Err(ResetError::Immutable);
                }
                if self.has_researched_child(r) {
                    return Err(ResetError::HasStartedChildren);
                }
                self.remove(r);
                self.recompute_effects(global);
            }
            ResearchState::NotStarted => return Err(ResetError::NotStarted),
        }
        Ok(())
    }

    fn remove(&mut self, r: &Research) {
        if let Some(b) = self.tree.get_mut(&r.branch) {
            b.remove(&r.id);
        }
        self.in_progress.retain(|i| i != &r.id);
        self.complete.remove(&r.id);
        if r.depth == MAX_DEPTH {
            self.max_level_done.remove(&r.branch);
        }
    }

    /// `resetEffects`: reapplies the effects of every finished research.
    pub fn recompute_effects(&mut self, global: &GlobalResearchTree) {
        self.effects.clear();
        for (branch, map) in &self.tree {
            for l in map.values().filter(|l| l.state == ResearchState::Finished) {
                if let Some(r) = global.research(branch, &l.id) {
                    for e in &r.effects {
                        self.effects.apply(e);
                    }
                }
            }
        }
    }

    /// All researches, for saving.
    pub fn all(&self) -> impl Iterator<Item = &LocalResearch> {
        self.tree.values().flat_map(|b| b.values())
    }

    /// `readFromNBT`: rebuilds the colony state from saved researches. Researches the global tree
    /// no longer has are kept but give no effects; ids in the `minecraft` namespace are moved to
    /// `minecolonies` (old saves).
    /// `LocalResearchTree.writeToNBT`.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "researchTree": self.all().map(LocalResearch::to_json).collect::<Vec<_>>(),
        })
    }

    /// `ResearchManager.readFromNBT` (see [`load`](Self::load)).
    pub fn from_json(global: &GlobalResearchTree, v: &serde_json::Value) -> Self {
        let saved = v
            .get("researchTree")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(LocalResearch::from_json);
        Self::load(global, saved)
    }

    pub fn load(
        global: &GlobalResearchTree,
        saved: impl IntoIterator<Item = LocalResearch>,
    ) -> Self {
        let mut s = Self::new(global);
        for mut r in saved {
            if global.research(&r.branch, &r.id).is_none() && r.branch.starts_with("minecraft:") {
                r.id = format!(
                    "minecolonies:{}",
                    r.id.split_once(':').map_or(r.id.as_str(), |x| x.1)
                );
                r.branch = format!(
                    "minecolonies:{}",
                    r.branch.split_once(':').map_or(r.branch.as_str(), |x| x.1)
                );
            }
            if r.state == ResearchState::Finished
                && let Some(g) = global.research(&r.branch, &r.id)
            {
                for e in &g.effects {
                    s.effects.apply(e);
                }
            }
            s.add(r);
        }
        s
    }
}

/// `ModBuildings.university`.
pub const UNIVERSITY: &str = "minecolonies:university";
