//! Jobs and hiring: a citizen's job record (`AbstractJob`), assigning citizens to worker
//! modules (`WorkerBuildingModule.assignCitizen`), firing (`AbstractJob.onRemoval`), homes at
//! the workplace for guards (`WorkAtHomeBuildingModule`) and auto-hiring on the colony tick
//! (`WorkerBuildingModule.onColonyTick`, `ChildrenBuildingModule`, `BuildingUtils.canAutoHire`).

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::buildings::{
    BlockPos, Building, BuildingManager, BuildingRegistry, HiringMode, ModuleDef, WorkerModule,
};
use crate::citizen::{CitizenData, Skill};
use minecolonies_data::rand::Rand;

/// The living modules a citizen can call home.
const LIVING_MODULES: [&str; 2] = ["living", "tavern_living"];
const CHILDREN: &str = "ChildrenBuildingModule";
const GUARD_KINDS: [&str; 2] = ["GuardBuildingModule", "StableCavalryBuildingModule"];
/// Guard job ← the training job that feeds it (`GuardBuildingModule.onColonyTick`).
const TRAINEES: [(&str, &str); 2] = [
    ("minecolonies:ranger", "minecolonies:archertraining"),
    ("minecolonies:knight", "minecolonies:combattraining"),
];

/// `WorkAtHomeBuildingModule` and its guard subclasses: the workplace is also the home.
fn works_at_home(kind: &str) -> bool {
    kind == "WorkAtHomeBuildingModule" || GUARD_KINDS.contains(&kind)
}

/// What auto-hiring asks of the colony.
pub struct HireContext<'c> {
    /// The town hall's `autohiring` setting.
    pub colony_auto_hiring: bool,
    /// Strength of a research effect.
    pub research_effect: &'c dyn Fn(&str) -> f64,
    /// The hut's `job=` tags check (`getAllowedJobs`), true when the hut has none.
    pub allowed_job: &'c dyn Fn(BlockPos, &str) -> bool,
    /// The guard building's `hiretrainee` setting.
    pub hire_trainees: &'c dyn Fn(BlockPos) -> bool,
    pub rand: &'c mut dyn Rand,
}

/// A citizen's job (`AbstractJob` save data). Job-specific fields (a builder's work order, a
/// miner's level, ...) stay in `extra` until the job's AI is ported.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    /// Job id, e.g. `minecolonies:builder`.
    pub kind: String,
    /// The work building (`workPos`).
    pub work_pos: Option<BlockPos>,
    /// `actionsDone`: work actions since the last dump of the inventory.
    pub actions_done: i32,
    /// Open request tokens (`asyncRequests`), kept as saved.
    pub async_requests: Vec<Value>,
    pub extra: Map<String, Value>,
}

impl Job {
    pub fn new(kind: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            work_pos: None,
            actions_done: 0,
            async_requests: Vec::new(),
            extra: Map::new(),
        }
    }

    pub fn to_json(&self) -> Value {
        let mut m = self.extra.clone();
        m.insert("type".into(), json!(self.kind));
        m.insert(
            "asyncRequests".into(),
            Value::Array(self.async_requests.clone()),
        );
        m.insert("actionsDone".into(), json!(self.actions_done));
        if let Some(p) = self.work_pos {
            m.insert("workPos".into(), json!({"x": p[0], "y": p[1], "z": p[2]}));
        }
        Value::Object(m)
    }

    pub fn from_json(v: &Value) -> Option<Self> {
        let mut m = v.as_object()?.clone();
        let kind = m.remove("type")?.as_str()?.to_owned();
        let work_pos = m.remove("workPos").and_then(|p| {
            let c = |a: &str| p.get(a).and_then(Value::as_i64).map(|x| x as i32);
            Some([c("x")?, c("y")?, c("z")?])
        });
        let actions_done = m
            .remove("actionsDone")
            .and_then(|x| x.as_i64())
            .unwrap_or(0) as i32;
        let async_requests = match m.remove("asyncRequests") {
            Some(Value::Array(a)) => a,
            _ => Vec::new(),
        };
        Some(Self {
            kind,
            work_pos,
            actions_done,
            async_requests,
            extra: m,
        })
    }
}

/// Why a citizen could not be hired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HireError {
    NoBuilding(BlockPos),
    /// The building type has no worker module with this key.
    NoWorkerModule(String),
    NoCitizen(i32),
    AlreadyAssigned,
    Full,
    /// Children go to school, adults to work.
    WrongAge,
}

/// The colony's citizens by id, iterated in id order.
pub type Citizens = BTreeMap<i32, CitizenData>;

/// Hiring rules over a colony's buildings and citizens.
pub struct Hiring<'a> {
    pub reg: &'a BuildingRegistry,
}

impl<'a> Hiring<'a> {
    pub fn new(reg: &'a BuildingRegistry) -> Self {
        Self { reg }
    }

    fn worker_module(&self, b: &Building, key: &str) -> Option<(&'a ModuleDef, &'a WorkerModule)> {
        self.reg.workers(&b.type_id).find(|(m, _)| m.key == key)
    }

    /// `getModuleMax`: the hiring limit at the building's level.
    pub fn module_max(&self, b: &Building, key: &str) -> u32 {
        self.worker_module(b, key)
            .map_or(0, |(_, w)| w.limit.max(b.level))
    }

    /// `isFull`. Guard modules share one limit: everyone assigned to the building counts. The
    /// stable's cavalry module counts only its own riders.
    pub fn is_full(&self, b: &Building, key: &str) -> bool {
        let guard = self
            .worker_module(b, key)
            .is_some_and(|(m, _)| m.kind == "GuardBuildingModule");
        let count = if guard {
            let mut all: Vec<i32> = b.assigned.values().flatten().copied().collect();
            all.sort_unstable();
            all.dedup();
            all.len()
        } else {
            b.assigned.get(key).map_or(0, Vec::len)
        };
        count as u32 >= self.module_max(b, key)
    }

    /// The building and worker module the citizen works in (`getWorkBuilding`).
    pub fn work_place(&self, bm: &BuildingManager, id: i32) -> Option<(BlockPos, String)> {
        bm.buildings.values().find_map(|b| {
            self.reg
                .workers(&b.type_id)
                .find(|(m, _)| b.assigned.get(&m.key).is_some_and(|v| v.contains(&id)))
                .map(|(m, _)| (b.pos, m.key.clone()))
        })
    }

    /// The building the citizen lives in (`getHomeBuilding`): a living module, or a
    /// work-at-home module (guards sleep at their tower).
    pub fn home(&self, bm: &BuildingManager, id: i32) -> Option<BlockPos> {
        bm.buildings.values().find_map(|b| {
            let lives = LIVING_MODULES
                .iter()
                .any(|k| b.assigned.get(*k).is_some_and(|v| v.contains(&id)));
            let works_at_home = self.reg.workers(&b.type_id).any(|(m, _)| {
                works_at_home(&m.kind) && b.assigned.get(&m.key).is_some_and(|v| v.contains(&id))
            });
            (lives || works_at_home).then_some(b.pos)
        })
    }

    /// `assignCitizen`: hires the citizen into the module, giving them the module's job. A
    /// previous job elsewhere ends first; a work-at-home module also becomes their home.
    pub fn assign(
        &self,
        bm: &mut BuildingManager,
        citizens: &mut Citizens,
        pos: BlockPos,
        key: &str,
        id: i32,
    ) -> Result<(), HireError> {
        let b = bm.get(pos).ok_or(HireError::NoBuilding(pos))?;
        let (def, worker) = self
            .worker_module(b, key)
            .ok_or_else(|| HireError::NoWorkerModule(key.to_owned()))?;
        let c = citizens.get(&id).ok_or(HireError::NoCitizen(id))?;
        if b.assigned.get(key).is_some_and(|v| v.contains(&id)) {
            return Err(HireError::AlreadyAssigned);
        }
        if self.is_full(b, key) {
            return Err(HireError::Full);
        }
        if c.child != (def.kind == CHILDREN) {
            return Err(HireError::WrongAge);
        }
        // `AbstractJob.assignTo` / `CitizenData.setJob`: leave the old workplace.
        self.fire(bm, citizens, id);
        if works_at_home(&def.kind) {
            // The old home's living module lets the citizen go.
            if let Some(home) = self.home(bm, id).filter(|h| *h != pos) {
                if let Some(hb) = bm.get_mut(home) {
                    for k in LIVING_MODULES {
                        if let Some(v) = hb.assigned.get_mut(k) {
                            v.retain(|x| *x != id);
                        }
                    }
                }
                if let Some(c) = citizens.get_mut(&id) {
                    c.bed_pos = [0, 0, 0];
                }
            }
        }
        let b = bm.get_mut(pos).expect("checked above");
        b.assigned.entry(key.to_owned()).or_default().push(id);
        let c = citizens.get_mut(&id).expect("checked above");
        let mut job = Job::new(&worker.job);
        job.work_pos = Some(pos);
        c.job = Some(job);
        Ok(())
    }

    /// `AbstractJob.onRemoval`: the citizen loses their job and leaves the work module (and the
    /// home that came with it). Returns where they worked.
    pub fn fire(
        &self,
        bm: &mut BuildingManager,
        citizens: &mut Citizens,
        id: i32,
    ) -> Option<(BlockPos, String)> {
        let place = self.work_place(bm, id);
        if let Some((pos, key)) = &place
            && let Some(b) = bm.get_mut(*pos)
        {
            if let Some(v) = b.assigned.get_mut(key) {
                v.retain(|x| *x != id);
            }
            let at_home = self
                .worker_module(b, key)
                .is_some_and(|(m, _)| works_at_home(&m.kind));
            if at_home && let Some(c) = citizens.get_mut(&id) {
                c.bed_pos = [0, 0, 0];
            }
        }
        if let Some(c) = citizens.get_mut(&id) {
            c.job = None;
        }
        place
    }

    /// A building was destroyed (`onDestroyed`): everyone assigned to it leaves.
    pub fn release_building(
        &self,
        bm: &mut BuildingManager,
        citizens: &mut Citizens,
        pos: BlockPos,
    ) {
        let Some(b) = bm.get_mut(pos) else { return };
        let ids: Vec<i32> = std::mem::take(&mut b.assigned)
            .into_values()
            .flatten()
            .collect();
        for id in ids {
            let homeless = self.home(bm, id).is_none();
            if let Some(c) = citizens.get_mut(&id) {
                if c.job.as_ref().is_some_and(|j| j.work_pos == Some(pos)) {
                    c.job = None;
                }
                if homeless {
                    c.bed_pos = [0, 0, 0];
                }
            }
        }
    }

    /// `getJoblessCitizen`: the first adult (by id) without a workplace.
    pub fn jobless(&self, bm: &BuildingManager, citizens: &Citizens) -> Option<i32> {
        citizens
            .values()
            .find(|c| !c.child && self.work_place(bm, c.id).is_none())
            .map(|c| c.id)
    }

    /// `BuildingUtils.canAutoHire`. `allowed_job` is the hut's `job=` tags check
    /// (`getAllowedJobs`), true when the hut has none.
    pub fn can_auto_hire(
        b: &Building,
        key: &str,
        colony_auto_hiring: bool,
        job: Option<&str>,
        allowed_job: &dyn Fn(BlockPos, &str) -> bool,
    ) -> bool {
        let mode = b.hiring_mode(key);
        b.can_assign_citizens()
            && (mode == HiringMode::Default && colony_auto_hiring || mode == HiringMode::Auto)
            && job.is_none_or(|j| allowed_job(b.pos, j))
    }

    /// One colony tick of auto-hiring over all worker modules. Returns the hires made, as
    /// (citizen, building, module).
    pub fn auto_hire(
        &self,
        bm: &mut BuildingManager,
        citizens: &mut Citizens,
        ctx: &mut HireContext,
    ) -> Vec<(i32, BlockPos, String)> {
        let mut hired = Vec::new();
        let positions: Vec<BlockPos> = bm.buildings.keys().copied().collect();
        for pos in positions {
            let type_id = bm.buildings[&pos].type_id.clone();
            let guard_modules = self
                .reg
                .workers(&type_id)
                .filter(|(m, _)| GUARD_KINDS.contains(&m.kind.as_str()))
                .count() as u32;
            for (def, worker) in self.reg.workers(&type_id) {
                let guard = GUARD_KINDS.contains(&def.kind.as_str());
                // "Give the other assignment module also a chance." As in Java, a building with a
                // single guard module (the stable) never hires guards automatically.
                if guard && ctx.rand.next_int(guard_modules) == 0 {
                    continue;
                }
                let b = &bm.buildings[&pos];
                if self.is_full(b, &def.key) {
                    continue;
                }
                if def.kind == CHILDREN {
                    if !Self::can_auto_hire(
                        b,
                        &def.key,
                        ctx.colony_auto_hiring,
                        None,
                        ctx.allowed_job,
                    ) {
                        continue;
                    }
                    let kids: Vec<i32> = citizens
                        .values()
                        .filter(|c| c.child && self.work_place(bm, c.id).is_none())
                        .map(|c| c.id)
                        .collect();
                    for id in kids {
                        if self.assign(bm, citizens, pos, &def.key, id).is_ok() {
                            hired.push((id, pos, def.key.clone()));
                        }
                    }
                    continue;
                }
                let can_hire = Self::can_auto_hire(
                    b,
                    &def.key,
                    ctx.colony_auto_hiring,
                    Some(&worker.job),
                    ctx.allowed_job,
                );
                if guard
                    && can_hire
                    && (ctx.hire_trainees)(pos)
                    && let Some(id) = self.best_trainee(citizens, &worker.job, worker.primary)
                {
                    if self.assign(bm, citizens, pos, &def.key, id).is_ok() {
                        hired.push((id, pos, def.key.clone()));
                    }
                    continue;
                }
                let research_ok = worker
                    .research
                    .as_deref()
                    .is_none_or(|r| (ctx.research_effect)(r) > 0.0);
                if research_ok
                    && can_hire
                    && let Some(id) = self.jobless(bm, citizens)
                    && self.assign(bm, citizens, pos, &def.key, id).is_ok()
                {
                    hired.push((id, pos, def.key.clone()));
                }
            }
        }
        hired
    }

    /// The trainee with the highest primary skill for a guard job (first one wins ties).
    fn best_trainee(&self, citizens: &Citizens, guard_job: &str, primary: Skill) -> Option<i32> {
        let training = TRAINEES.iter().find(|(g, _)| *g == guard_job)?.1;
        let mut best = None;
        let mut max = 0;
        for c in citizens.values() {
            if c.job.as_ref().is_some_and(|j| j.kind == training) && c.skills.level(primary) > max {
                max = c.skills.level(primary);
                best = Some(c.id);
            }
        }
        best
    }

    /// Resolves saved jobs against the buildings after loading (`WorkerBuildingModule.deserializeNBT`):
    /// a citizen listed in a module whose job does not match that module is dropped from it.
    pub fn reconcile(&self, bm: &mut BuildingManager, citizens: &Citizens) {
        for b in bm.buildings.values_mut() {
            for (def, worker) in self.reg.workers(&b.type_id) {
                if let Some(v) = b.assigned.get_mut(&def.key) {
                    v.retain(|id| {
                        citizens
                            .get(id)
                            .and_then(|c| c.job.as_ref())
                            .is_some_and(|j| j.kind == worker.job)
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;

    fn colony(adults: i32, children: i32) -> Citizens {
        let mut c = Citizens::new();
        for id in 1..=adults + children {
            let mut d = CitizenData::blank(id);
            d.child = id > adults;
            c.insert(id, d);
        }
        c
    }

    fn built(bm: &mut BuildingManager, reg: &BuildingRegistry, t: &str, pos: BlockPos, level: i32) {
        let b = bm.add(reg, t, pos, "Medieval Oak", "x1.blueprint").unwrap();
        b.level = level;
        b.built = true;
    }

    #[test]
    fn every_job_has_a_workplace() {
        // ModJobs registers 51 jobs; `placeholder` and the legacy `cookassistant` have no module.
        let reg = BuildingRegistry::minecolonies();
        let mut jobs: Vec<&str> = reg
            .types
            .values()
            .flat_map(|b| reg.workers(&b.id).map(|(_, w)| w.job.as_str()))
            .collect();
        jobs.sort_unstable();
        jobs.dedup();
        assert_eq!(jobs.len(), 49);
    }

    #[test]
    fn assign_and_fire() {
        let reg = BuildingRegistry::minecolonies();
        let h = Hiring::new(reg);
        let mut bm = BuildingManager::default();
        let mut cs = colony(3, 1);
        let (lj, bk) = ([0, 64, 0], [10, 64, 0]);
        built(&mut bm, reg, "minecolonies:lumberjack", lj, 1);
        built(&mut bm, reg, "minecolonies:baker", bk, 1);
        h.assign(&mut bm, &mut cs, lj, "forester_work", 1).unwrap();
        assert_eq!(cs[&1].job.as_ref().unwrap().kind, "minecolonies:lumberjack");
        assert_eq!(
            h.assign(&mut bm, &mut cs, lj, "forester_work", 2),
            Err(HireError::Full)
        );
        assert_eq!(
            h.assign(&mut bm, &mut cs, lj, "forester_work", 1),
            Err(HireError::AlreadyAssigned)
        );
        assert_eq!(
            h.assign(&mut bm, &mut cs, bk, "baker_work", 4),
            Err(HireError::WrongAge)
        );
        // Changing jobs leaves the old workplace.
        h.assign(&mut bm, &mut cs, bk, "baker_work", 1).unwrap();
        assert_eq!(h.work_place(&bm, 1), Some((bk, "baker_work".into())));
        assert!(bm.get(lj).unwrap().assigned["forester_work"].is_empty());
        assert_eq!(cs[&1].job.as_ref().unwrap().work_pos, Some(bk));
        assert_eq!(h.jobless(&bm, &cs), Some(2));
        assert_eq!(h.fire(&mut bm, &mut cs, 1), Some((bk, "baker_work".into())));
        assert!(cs[&1].job.is_none());
        assert_eq!(h.jobless(&bm, &cs), Some(1));
        // Saved and loaded with the citizen.
        h.assign(&mut bm, &mut cs, lj, "forester_work", 3).unwrap();
        let j = cs[&3].job.clone().unwrap();
        assert_eq!(Job::from_json(&j.to_json()), Some(j));
    }

    #[test]
    fn guards_live_at_work() {
        let reg = BuildingRegistry::minecolonies();
        let h = Hiring::new(reg);
        let mut bm = BuildingManager::default();
        let mut cs = colony(3, 0);
        let (home, tower) = ([0, 64, 0], [20, 64, 0]);
        built(&mut bm, reg, "minecolonies:residence", home, 2);
        built(&mut bm, reg, "minecolonies:guardtower", tower, 1);
        bm.get_mut(home)
            .unwrap()
            .assigned
            .insert("living".into(), vec![1, 2]);
        cs.get_mut(&1).unwrap().bed_pos = [1, 65, 1];
        assert_eq!(h.home(&bm, 1), Some(home));
        h.assign(&mut bm, &mut cs, tower, "knight_tower_work", 1)
            .unwrap();
        assert_eq!(h.home(&bm, 1), Some(tower));
        assert_eq!(bm.get(home).unwrap().residents(), &[2]);
        assert_eq!(cs[&1].bed_pos, [0, 0, 0]);
        // One guard per tower across all guard types.
        assert_eq!(
            h.assign(&mut bm, &mut cs, tower, "ranger_tower_work", 2),
            Err(HireError::Full)
        );
        h.release_building(&mut bm, &mut cs, tower);
        assert!(cs[&1].job.is_none());
        assert_eq!(h.home(&bm, 1), None);
    }

    #[test]
    fn auto_hiring() {
        let reg = BuildingRegistry::minecolonies();
        let h = Hiring::new(reg);
        let mut bm = BuildingManager::default();
        let mut cs = colony(4, 3);
        let (school, lj, farm, barracks) = ([0, 64, 0], [10, 64, 0], [20, 64, 0], [30, 64, 0]);
        built(&mut bm, reg, "minecolonies:school", school, 1);
        built(&mut bm, reg, "minecolonies:lumberjack", lj, 1);
        built(&mut bm, reg, "minecolonies:farmer", farm, 0);
        built(&mut bm, reg, "minecolonies:barrackstower", barracks, 1);
        bm.get_mut(lj)
            .unwrap()
            .hiring_modes
            .insert("forester_work".into(), HiringMode::Manual);
        let mut rand = JavaRandom::new(3);
        let mut ctx = HireContext {
            colony_auto_hiring: true,
            research_effect: &|_| 0.0,
            allowed_job: &|_, _| true,
            hire_trainees: &|_| true,
            rand: &mut rand,
        };
        for _ in 0..20 {
            h.auto_hire(&mut bm, &mut cs, &mut ctx);
        }
        // School level 1: one teacher, two pupils.
        assert_eq!(bm.get(school).unwrap().assigned["teacher_work"].len(), 1);
        assert_eq!(bm.get(school).unwrap().assigned["pupil_work"], vec![5, 6]);
        assert!(
            bm.get(lj)
                .unwrap()
                .assigned
                .get("forester_work")
                .is_none_or(Vec::is_empty)
        );
        assert!(bm.get(farm).unwrap().assigned.is_empty());
        // Barracks level 1: one guard, never a marksman or huscarl without their research.
        let guards: Vec<_> = bm
            .get(barracks)
            .unwrap()
            .assigned
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .collect();
        assert_eq!(guards.len(), 1);
        assert!(!guards[0].0.starts_with("marksman") && !guards[0].0.starts_with("huscarl"));
        let workers = cs.values().filter(|c| c.job.is_some()).count();
        assert_eq!(workers, 4);
    }

    #[test]
    fn guards_prefer_trainees() {
        let reg = BuildingRegistry::minecolonies();
        let h = Hiring::new(reg);
        let mut bm = BuildingManager::default();
        let mut cs = colony(3, 0);
        let tower = [0, 64, 0];
        built(&mut bm, reg, "minecolonies:guardtower", tower, 1);
        for (id, lvl) in [(2, 5), (3, 9)] {
            let c = cs.get_mut(&id).unwrap();
            c.job = Some(Job::new("minecolonies:combattraining"));
            c.skills.skills[Skill::Adaptability as usize].level = lvl;
        }
        let mut rand = JavaRandom::new(1);
        let mut ctx = HireContext {
            colony_auto_hiring: true,
            research_effect: &|_| 0.0,
            allowed_job: &|_, j| j == "minecolonies:knight",
            hire_trainees: &|_| true,
            rand: &mut rand,
        };
        for _ in 0..50 {
            h.auto_hire(&mut bm, &mut cs, &mut ctx);
        }
        assert_eq!(
            bm.get(tower).unwrap().assigned["knight_tower_work"],
            vec![3]
        );
        assert_eq!(cs[&3].job.as_ref().unwrap().kind, "minecolonies:knight");
    }
}
