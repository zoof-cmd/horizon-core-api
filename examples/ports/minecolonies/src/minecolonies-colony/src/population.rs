//! The colony's population (`CitizenManager`, `ReproductionManager`, `LivingBuildingModule`):
//! citizen ids, the citizen cap from housing and research, moving into houses, the first
//! settlers, children (parents, partner, siblings, name, skills, look, height), growing up, and
//! death with mourning.
//!
//! Java keeps citizens and buildings in hash maps; here they are visited in id and position
//! order. Random choices use one `Rand` passed in.

use minecolonies_data::colony::Diseases;
use minecolonies_data::names::NameStyle;
use minecolonies_data::rand::Rand;
use serde_json::{Value, json};

use crate::buildings::{BlockPos, Building, BuildingManager, BuildingRegistry, HiringMode};
use crate::citizen::data::SUFFIXES;
use crate::citizen::{CitizenData, NewCitizen, Skills};
use crate::jobs::{Citizens, Hiring};

/// `CitizenConstants.CITIZEN_LIMIT_DEFAULT`.
pub const CITIZEN_LIMIT_DEFAULT: i32 = 25;
/// Server config defaults: `maxcitizenpercolony`, `initialcitizenamount`.
pub const MAX_CITIZENS_CONFIG: i32 = 250;
pub const INITIAL_CITIZENS_CONFIG: i32 = 4;
/// `TickRateConstants.MAX_TICKRATE`: ticks between colony ticks.
pub const COLONY_TICK: i32 = 500;
const TICKS_SECOND: i32 = 20;
/// `ReproductionManager`.
const MIN_TIME_BEFORE_SPAWNTRY: i32 = 20 * 60 * 5;
const CHILD_SPAWN_INTERVAL: i32 = 20 * 60 * 10;
const MIN_SIZE_FOR_REPRO: i32 = 2;
/// Two houses this close (`getDistance2D`, |dx| + |dz|) can provide the second parent.
const PARTNER_DISTANCE: i64 = 50;
/// `EntityAICitizenChild`.
const MIN_ACTIVE_TIME: i32 = 4000;
const BONUS_TIME_COLONY: i32 = 2000;
/// `Colony.maxAdditionalChildTime`.
const MAX_ADDITIONAL_CHILD_TIME: i32 = 70000;
/// Guard jobs (`AbstractJobGuard` subclasses) and the undertaker do not mourn.
const NO_MOURNING_JOBS: [&str; 7] = [
    "minecolonies:knight",
    "minecolonies:ranger",
    "minecolonies:marksman",
    "minecolonies:huscarl",
    "minecolonies:druid",
    "minecolonies:cavalry",
    "minecolonies:undertaker",
];
const GUARD_JOBS: [&str; 6] = [
    "minecolonies:knight",
    "minecolonies:ranger",
    "minecolonies:marksman",
    "minecolonies:huscarl",
    "minecolonies:druid",
    "minecolonies:cavalry",
];

/// The living module of a building type, if any.
pub fn living_module<'a>(reg: &'a BuildingRegistry, b: &Building) -> Option<&'a str> {
    reg.get(&b.type_id)?
        .modules
        .iter()
        .map(String::as_str)
        .find(|k| matches!(*k, "living" | "tavern_living"))
}

/// `getModuleMax` of a living module: a bed per level, four in a built tavern.
pub fn living_max(b: &Building, key: &str) -> usize {
    match key {
        "tavern_living" if b.level > 0 => 4,
        "tavern_living" => 0,
        _ => b.level.max(0) as usize,
    }
}

fn assigned(b: &Building, key: &str) -> usize {
    b.assigned.get(key).map_or(0, Vec::len)
}

/// What the population needs to know about the rest of the colony.
pub struct PopulationContext<'c> {
    pub names: &'c NameStyle,
    /// Town hall `movein` setting: new citizens may arrive.
    pub move_in: bool,
    /// Town hall `autohousing` setting.
    pub auto_housing: bool,
    pub overall_happiness: f64,
    /// `initialcitizenamount`.
    pub initial_citizens: i32,
    pub rand: &'c mut dyn Rand,
}

/// The citizen manager's own state.
#[derive(Debug, Clone, PartialEq)]
pub struct Population {
    pub citizens: Citizens,
    /// Beds in houses (`maxCitizens`, before the research and config caps).
    pub max_citizens: i32,
    /// Beds if every barracks were full (`potentialMaxCitizens`).
    pub potential_max: i32,
    /// Ticks until the next settler while the colony is below its starting size.
    pub respawn_interval: i32,
    /// Ticks until the next try for a child.
    pub child_timer: i32,
    /// Stored growing time for children (`additionalChildTime`, saved as `childTime`).
    pub child_time: i32,
    pub all_asleep: bool,
}

impl Population {
    pub fn new(rand: &mut dyn Rand) -> Self {
        Self {
            citizens: Citizens::new(),
            max_citizens: 0,
            potential_max: 0,
            respawn_interval: 30 * TICKS_SECOND,
            child_timer: rand.next_int(CHILD_SPAWN_INTERVAL as u32) as i32
                + MIN_TIME_BEFORE_SPAWNTRY,
            child_time: 0,
            all_asleep: false,
        }
    }

    /// `CitizenManager.write` (`citizens`) and the colony's `childTime`.
    pub fn to_json(&self) -> Value {
        json!({
            "citizens": self.citizens.values().map(CitizenData::to_json).collect::<Vec<_>>(),
            "childTime": self.child_time,
        })
    }

    /// `CitizenManager.read`. Housing caps are recomputed with `calculate_max` once buildings load.
    pub fn read_json(
        &mut self,
        v: &Value,
        diseases: &Diseases,
        rand: &mut dyn Rand,
        make_name: &mut dyn FnMut(&mut dyn Rand, bool) -> String,
    ) {
        self.citizens = v
            .get("citizens")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|c| CitizenData::from_json(c, diseases, rand, make_name))
            .map(|c| (c.id, c))
            .collect();
        self.child_time = v.get("childTime").and_then(Value::as_i64).unwrap_or(0) as i32;
    }

    /// `createAndRegisterCivilianData`'s id: the lowest free id from 1.
    pub fn next_id(&self) -> i32 {
        (1..=self.citizens.len() as i32 + 1)
            .find(|i| !self.citizens.contains_key(i))
            .unwrap_or(1)
    }

    /// Creates and registers a new citizen (`createAndRegisterCivilianData` + `initForNewCivilian`).
    pub fn create(&mut self, ctx: &mut PopulationContext) -> i32 {
        let id = self.next_id();
        let names: Vec<String> = self.citizens.values().map(|c| c.name.clone()).collect();
        let n = NewCitizen {
            id,
            names: ctx.names,
            name_taken: &|s| names.iter().any(|x| x == s),
            overall_happiness: ctx.overall_happiness,
            citizen_count: self.citizens.len(),
            initial_citizens: ctx.initial_citizens.max(0) as usize,
        };
        let c = CitizenData::new_civilian(&n, ctx.rand);
        self.citizens.insert(id, c);
        id
    }

    /// `calculateMaxCitizens`: beds of built houses (a locked house counts its residents only),
    /// plus guards housed at their barracks; `potential_max` adds the barracks' free places.
    pub fn calculate_max(&mut self, reg: &BuildingRegistry, bm: &BuildingManager) {
        let hiring = Hiring::new(reg);
        let mut max = 0;
        let mut potential = 0;
        for b in bm.buildings.values().filter(|b| b.level > 0) {
            let t = reg.get(&b.type_id);
            let has_bed = t.is_some_and(|t| t.modules.iter().any(|m| m == "bed"));
            let home_work = reg.workers(&b.type_id).find(|(m, _)| {
                m.kind == "WorkAtHomeBuildingModule"
                    || m.kind == "GuardBuildingModule"
                    || m.kind == "StableCavalryBuildingModule"
            });
            if let (true, Some((m, _))) = (has_bed, home_work) {
                let mut all: Vec<i32> = b.assigned.values().flatten().copied().collect();
                all.sort_unstable();
                all.dedup();
                max += all.len() as i32;
                potential += hiring.module_max(b, &m.key) as i32 - all.len() as i32;
            } else if let Some(key) = living_module(reg, b) {
                max += if b.hiring_mode(key) == HiringMode::Locked {
                    assigned(b, key)
                } else {
                    living_max(b, key)
                } as i32;
            }
        }
        self.max_citizens = max;
        self.potential_max = potential + max;
    }

    /// `maxCitizensFromResearch`. `citizen_cap` is the `CITIZEN_CAP` effect strength, `None` when
    /// the research tree has no such effect.
    pub fn research_cap(citizen_cap: Option<f64>) -> i32 {
        match citizen_cap {
            Some(e) => CITIZEN_LIMIT_DEFAULT.max(e as i32).min(MAX_CITIZENS_CONFIG),
            None => MAX_CITIZENS_CONFIG,
        }
    }

    /// `getMaxCitizens`: housing, capped by research and config, at least 1.
    pub fn max(&self, citizen_cap: Option<f64>) -> i32 {
        self.max_citizens
            .min(Self::research_cap(citizen_cap))
            .max(1)
    }

    pub fn potential(&self, citizen_cap: Option<f64>) -> i32 {
        self.potential_max
            .min(Self::research_cap(citizen_cap))
            .max(1)
    }

    /// `getHouseWithSpareBed`: the first unlocked house with a free bed.
    pub fn house_with_spare_bed(reg: &BuildingRegistry, bm: &BuildingManager) -> Option<BlockPos> {
        bm.buildings.values().find_map(|b| {
            let key = living_module(reg, b)?;
            (b.hiring_mode(key) != HiringMode::Locked && assigned(b, key) < living_max(b, key))
                .then_some(b.pos)
        })
    }

    /// `LivingBuildingModule.onColonyTick` for all houses: homeless citizens move into houses
    /// with free beds. Returns (citizen, house) pairs.
    pub fn house_homeless(
        &mut self,
        reg: &BuildingRegistry,
        bm: &mut BuildingManager,
        auto_housing: bool,
    ) -> Vec<(i32, BlockPos)> {
        let hiring = Hiring::new(reg);
        let mut moved = Vec::new();
        let positions: Vec<BlockPos> = bm.buildings.keys().copied().collect();
        for pos in positions {
            let b = &bm.buildings[&pos];
            let Some(key) = living_module(reg, b) else {
                continue;
            };
            let mode = b.hiring_mode(key);
            if !(mode == HiringMode::Default && auto_housing || mode == HiringMode::Auto) {
                continue;
            }
            for id in self.citizens.keys().copied().collect::<Vec<_>>() {
                let b = &bm.buildings[&pos];
                if assigned(b, key) >= living_max(b, key) {
                    break;
                }
                if hiring.home(bm, id).is_none() {
                    self.move_in(reg, bm, pos, id);
                    moved.push((id, pos));
                }
            }
        }
        if !moved.is_empty() {
            self.calculate_max(reg, bm);
        }
        moved
    }

    /// Assigns a citizen to a house (`LivingBuildingModule.assignCitizen` + `setHomeBuilding`):
    /// they leave their old house and bed. False when the house is full or has no living module.
    pub fn move_in(
        &mut self,
        reg: &BuildingRegistry,
        bm: &mut BuildingManager,
        pos: BlockPos,
        id: i32,
    ) -> bool {
        let Some(b) = bm.get(pos) else { return false };
        let Some(key) = living_module(reg, b) else {
            return false;
        };
        if assigned(b, key) >= living_max(b, key)
            || b.assigned.get(key).is_some_and(|v| v.contains(&id))
        {
            return false;
        }
        if let Some(old) = Hiring::new(reg).home(bm, id)
            && let Some(ob) = bm.get_mut(old)
        {
            for k in ["living", "tavern_living"] {
                if let Some(v) = ob.assigned.get_mut(k) {
                    v.retain(|x| *x != id);
                }
            }
        }
        if let Some(c) = self.citizens.get_mut(&id) {
            c.bed_pos = [0, 0, 0];
        }
        bm.get_mut(pos)
            .expect("checked above")
            .assigned
            .entry(key.to_owned())
            .or_default()
            .push(id);
        true
    }

    /// `isRelatedTo`.
    pub fn related(a: &CitizenData, b: &CitizenData) -> bool {
        a.siblings.contains(&b.id)
            || a.children.contains(&b.id)
            || a.partner == b.id
            || a.parents.0 == b.name
            || a.parents.1 == b.name
    }

    /// A citizen died (`removeCivilian` + `updateCitizenMourn`): they leave every building and
    /// job; relatives and housemates (except guards and the undertaker) start grieving, and
    /// everyone forgets them as partner, child or sibling.
    pub fn remove(
        &mut self,
        reg: &BuildingRegistry,
        bm: &mut BuildingManager,
        id: i32,
        mourn: bool,
    ) -> Option<CitizenData> {
        let hiring = Hiring::new(reg);
        let home = hiring.home(bm, id);
        let dead = self.citizens.remove(&id)?;
        for b in bm.buildings.values_mut() {
            for v in b.assigned.values_mut() {
                v.retain(|x| *x != id);
            }
        }
        let homes: Vec<(i32, Option<BlockPos>)> = self
            .citizens
            .keys()
            .map(|&c| (c, hiring.home(bm, c)))
            .collect();
        for (cid, chome) in homes {
            let c = self.citizens.get_mut(&cid).expect("listed above");
            if mourn {
                let excluded = c
                    .job
                    .as_ref()
                    .is_some_and(|j| NO_MOURNING_JOBS.contains(&j.kind.as_str()));
                let lives_with = home.is_some() && chome == home;
                if !excluded && (Self::related(c, &dead) || lives_with) {
                    c.mourning.deceased.insert(dead.name.clone());
                }
            } else {
                c.mourning.deceased.remove(&dead.name);
            }
            c.children.retain(|x| *x != id);
            c.siblings.retain(|x| *x != id);
            if c.partner == id {
                c.partner = 0;
            }
        }
        self.calculate_max(reg, bm);
        Some(dead)
    }

    /// `onWakeUp`: a night's sleep ends mourning, or starts it for those who just lost someone.
    pub fn on_wake_up(&mut self) {
        for c in self.citizens.values_mut() {
            if c.mourning.mourning {
                c.mourning.deceased.clear();
                c.mourning.mourning = false;
            } else if c.mourning.should_mourn() {
                c.mourning.mourning = true;
            }
        }
    }

    /// `onCitizenSleep`: true when this is the moment everyone (guards excepted) fell asleep.
    pub fn on_citizen_sleep(&mut self) -> bool {
        let all = self.citizens.values().all(|c| {
            c.asleep
                || c.job
                    .as_ref()
                    .is_some_and(|j| GUARD_JOBS.contains(&j.kind.as_str()))
        });
        if !all {
            return false;
        }
        let newly = !self.all_asleep;
        self.all_asleep = true;
        newly
    }

    /// The settler part of `onColonyTick`: while the colony has a town hall and fewer citizens
    /// than its starting size, a new one arrives every so often, keeping the sexes balanced.
    /// Returns the new citizen's id.
    pub fn tick_settlers(
        &mut self,
        ctx: &mut PopulationContext,
        town_hall_level: Option<i32>,
    ) -> Option<i32> {
        let th = town_hall_level?;
        if !ctx.move_in || self.citizens.len() as i32 >= ctx.initial_citizens {
            return None;
        }
        self.respawn_interval -= COLONY_TICK + 60 * th;
        if self.respawn_interval > 0 {
            return None;
        }
        self.respawn_interval = 60 * TICKS_SECOND;
        let females = self.citizens.values().filter(|c| c.female).count();
        let id = self.create(ctx);
        let count = self.citizens.len();
        let female = if count == 1 {
            ctx.rand.next_bool()
        } else {
            (females as f64) < (count - 1) as f64 / 2.0
        };
        let others: Vec<String> = self
            .citizens
            .values()
            .filter(|c| c.id != id)
            .map(|c| c.name.clone())
            .collect();
        let name = ctx
            .names
            .generate(ctx.rand, female, &|s| others.iter().any(|x| x == s));
        let c = self.citizens.get_mut(&id).expect("just created");
        c.female = female;
        c.name = name;
        Some(id)
    }

    /// `Colony.updateChildTime`, once per colony tick.
    pub fn update_child_time(&mut self) {
        let has_children = self.citizens.values().any(|c| c.child);
        if has_children && self.child_time < MAX_ADDITIONAL_CHILD_TIME {
            self.child_time += COLONY_TICK;
        } else {
            self.child_time = 0;
        }
    }

    /// `ReproductionManager.onColonyTick`. As in Java, the next delay is multiplied by
    /// `citizens / max(4, cap)` in integer arithmetic, so below the cap it is zero and the colony
    /// tries for a child on every colony tick.
    pub fn tick_children(
        &mut self,
        reg: &BuildingRegistry,
        bm: &mut BuildingManager,
        ctx: &mut PopulationContext,
        citizen_cap: Option<f64>,
    ) -> Option<i32> {
        self.child_timer -= COLONY_TICK;
        if self.child_timer > 0 {
            return None;
        }
        let factor = self.citizens.len() as i32 / self.max(citizen_cap).max(4);
        self.child_timer = (MIN_TIME_BEFORE_SPAWNTRY
            + ctx.rand.next_int(CHILD_SPAWN_INTERVAL as u32) as i32)
            * factor;
        self.try_spawn_child(reg, bm, ctx, citizen_cap)
    }

    /// `trySpawnChild`: with room in the colony, a man and a woman among the citizens, and a
    /// free bed, a child is born into that house. A parent is picked among the adults living
    /// there; the second is their partner, or a single unrelated housemate, or a single unrelated
    /// adult from a house nearby — and the two become partners.
    pub fn try_spawn_child(
        &mut self,
        reg: &BuildingRegistry,
        bm: &mut BuildingManager,
        ctx: &mut PopulationContext,
        citizen_cap: Option<f64>,
    ) -> Option<i32> {
        self.try_spawn_child_with_visitors(reg, bm, ctx, citizen_cap, &[])
    }

    /// Visitors also participate in `checkForBioParents`, though they are
    /// never selected as the child's house parents.
    pub fn try_spawn_child_with_visitors(
        &mut self,
        reg: &BuildingRegistry,
        bm: &mut BuildingManager,
        ctx: &mut PopulationContext,
        citizen_cap: Option<f64>,
        visitor_female: &[bool],
    ) -> Option<i32> {
        let count = self.citizens.len() as i32;
        if !ctx.move_in
            || count >= self.max(citizen_cap)
            || count < MIN_SIZE_FOR_REPRO.min(ctx.initial_citizens)
        {
            return None;
        }
        let (f, m) = self
            .citizens
            .values()
            .fold((false, false), |(f, m), c| (f || c.female, m || !c.female));
        if !(f || visitor_female.iter().any(|female| *female))
            || !(m || visitor_female.iter().any(|female| !*female)) {
            return None;
        }
        let home = Self::house_with_spare_bed(reg, bm)?;
        let key = living_module(reg, &bm.buildings[&home])?.to_owned();
        let mut housemates: Vec<i32> = bm.buildings[&home]
            .assigned
            .get(&key)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|i| self.citizens.get(i).is_some_and(|c| !c.child))
            .collect();

        let id = self.create(ctx);
        let (mut first, mut second) = (None, None);
        if !housemates.is_empty() {
            let a = housemates[ctx.rand.next_int(housemates.len() as u32) as usize];
            first = Some(a);
            let pa = &self.citizens[&a];
            second = Some(pa.partner).filter(|p| *p != 0 && self.citizens.contains_key(p));
            if second.is_none() {
                housemates.retain(|i| {
                    let c = &self.citizens[i];
                    c.partner == 0 && c.name != pa.name && !Self::related(c, pa) && !c.child
                });
                if !housemates.is_empty() && ctx.rand.next_bool() {
                    second = Some(housemates[ctx.rand.next_int(housemates.len() as u32) as usize]);
                } else {
                    let near: Vec<BlockPos> = bm
                        .buildings
                        .values()
                        .filter(|b| {
                            b.pos != home
                                && !matches!(
                                    b.type_id.as_str(),
                                    "minecolonies:stash" | "minecolonies:postbox"
                                )
                                && living_module(reg, b).is_some()
                                && (i64::from(b.pos[0] - home[0]).abs()
                                    + i64::from(b.pos[2] - home[2]).abs())
                                    < PARTNER_DISTANCE
                        })
                        .map(|b| b.pos)
                        .collect();
                    if !near.is_empty() {
                        let alt =
                            &bm.buildings[&near[ctx.rand.next_int(near.len() as u32) as usize]];
                        let alt_key = living_module(reg, alt).expect("filtered");
                        let cands: Vec<i32> = alt
                            .assigned
                            .get(alt_key)
                            .into_iter()
                            .flatten()
                            .copied()
                            .filter(|i| {
                                self.citizens.get(i).is_some_and(|c| {
                                    !c.child && c.partner == 0 && !Self::related(c, pa)
                                })
                            })
                            .collect();
                        if !cands.is_empty() {
                            second = Some(cands[ctx.rand.next_int(cands.len() as u32) as usize]);
                        }
                    }
                }
            }
        }
        if let (Some(a), Some(b)) = (first, second) {
            self.citizens.get_mut(&a).expect("parent").partner = b;
            self.citizens.get_mut(&b).expect("parent").partner = a;
        }

        // Skills from the parents, or random citizens (the newborn included, as in Java).
        let role_model = |p: Option<i32>, this: &Self, rand: &mut dyn Rand| -> Skills {
            let pick = p.unwrap_or_else(|| {
                let ids: Vec<i32> = this.citizens.keys().copied().collect();
                ids[rand.next_int(ids.len() as u32) as usize]
            });
            this.citizens[&pick].skills.clone()
        };
        let ra = role_model(first, self, ctx.rand);
        let rb = role_model(second, self, ctx.rand);
        let skills = Skills::init_child(ctx.overall_happiness as i32, &ra, &rb, ctx.rand);

        let mut siblings = Vec::new();
        let mut suffixes = Vec::new();
        for p in [first, second].into_iter().flatten() {
            let pc = self.citizens.get_mut(&p).expect("parent");
            siblings.extend(pc.children.iter().copied());
            pc.children.push(id);
            suffixes.push(pc.texture_suffix.clone());
        }
        let name_of = |p: Option<i32>| p.map_or(String::new(), |p| self.citizens[&p].name.clone());
        let (na, nb) = (name_of(first), name_of(second));
        let heights = (
            first.map_or(1.0, |p| self.citizens[&p].height),
            second.map_or(1.0, |p| self.citizens[&p].height),
        );
        let others: Vec<String> = self
            .citizens
            .values()
            .filter(|c| c.id != id)
            .map(|c| c.name.clone())
            .collect();
        let female = self.citizens[&id].female;
        let name = ctx.names.generate_child(ctx.rand, female, &na, &nb, &|s| {
            others.iter().any(|x| x == s)
        });

        let c = self.citizens.get_mut(&id).expect("just created");
        c.skills = skills;
        c.child = true;
        c.siblings = siblings.clone();
        c.parents = (na, nb);
        c.name = name;
        for s in &siblings {
            if let Some(sc) = self.citizens.get_mut(s)
                && !sc.siblings.contains(&id)
            {
                sc.siblings.push(id);
            }
        }
        self.move_in(reg, bm, home, id);
        if suffixes.iter().any(|s| s == "_w") && suffixes.iter().any(|s| s == "_d") {
            suffixes.push("_b".into());
        }
        if suffixes.is_empty() {
            suffixes = SUFFIXES.iter().map(|s| (*s).to_owned()).collect();
        }
        let suffix = suffixes[ctx.rand.next_int(suffixes.len() as u32) as usize].clone();
        let mean = ((heights.0 + heights.1) / 2.0 + 1.0) / 2.0;
        let height = mean + 0.047 * ctx.rand.next_gaussian();
        let c = self.citizens.get_mut(&id).expect("just created");
        c.texture_suffix = suffix;
        c.height = height;
        self.calculate_max(reg, bm);
        Some(id)
    }

    /// `EntityAICitizenChild.tryGrowUp`, called by the child's AI with its active time; stored
    /// colony child time speeds it up. True when the child became an adult.
    pub fn try_grow_up(
        &mut self,
        id: i32,
        active_time: &mut i32,
        growth_effect: f64,
        rand: &mut dyn Rand,
    ) -> bool {
        if !self.citizens.get(&id).is_some_and(|c| c.child) {
            return false;
        }
        if self.child_time >= BONUS_TIME_COLONY {
            self.child_time -= BONUS_TIME_COLONY;
            *active_time += BONUS_TIME_COLONY;
        }
        if *active_time < MIN_ACTIVE_TIME {
            return false;
        }
        let g = 1.0 + growth_effect;
        if rand.next_int((70.0 / g) as u32 + 1) == 0 || f64::from(*active_time) > 70000.0 / g {
            self.citizens.get_mut(&id).expect("checked").child = false;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Job;
    use minecolonies_data::rand::JavaRandom;

    fn names() -> NameStyle {
        NameStyle::parse(&json!({"parts": 2, "order": "WESTERN",
            "male_firstname": ["Adam", "Bob", "Carl", "Dirk", "Emil", "Fred"],
            "female_firstname": ["Cleo", "Dana", "Eve", "Fay", "Gina", "Hope"],
            "surnames": ["Smith", "Stone", "Wood", "Hill", "Brook", "Field"]}))
        .unwrap()
    }

    fn house(bm: &mut BuildingManager, reg: &BuildingRegistry, t: &str, pos: BlockPos, level: i32) {
        let b = bm.add(reg, t, pos, "Medieval Oak", "x1.blueprint").unwrap();
        b.level = level;
        b.built = true;
    }

    #[test]
    fn ids_and_caps() {
        let reg = BuildingRegistry::minecolonies();
        let mut bm = BuildingManager::default();
        let mut r = JavaRandom::new(1);
        let n = names();
        let mut p = Population::new(&mut r);
        let mut ctx = PopulationContext {
            names: &n,
            move_in: true,
            auto_housing: true,
            overall_happiness: 5.0,
            initial_citizens: 4,
            rand: &mut r,
        };
        for _ in 0..3 {
            p.create(&mut ctx);
        }
        assert_eq!(
            p.citizens.keys().copied().collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        p.citizens.remove(&2);
        assert_eq!(p.next_id(), 2);

        house(&mut bm, reg, "minecolonies:residence", [0, 64, 0], 3);
        house(&mut bm, reg, "minecolonies:tavern", [40, 64, 0], 1);
        house(&mut bm, reg, "minecolonies:guardtower", [80, 64, 0], 1);
        house(&mut bm, reg, "minecolonies:residence", [120, 64, 0], 0);
        p.calculate_max(reg, &bm);
        assert_eq!((p.max_citizens, p.potential_max), (7, 8));
        assert_eq!(p.max(None), 7);
        assert_eq!(p.max(Some(0.0)).min(Population::research_cap(Some(0.0))), 7);
        assert_eq!(Population::research_cap(Some(0.0)), 25);
        assert_eq!(Population::research_cap(Some(400.0)), 250);
        bm.get_mut([0, 64, 0])
            .unwrap()
            .hiring_modes
            .insert("living".into(), HiringMode::Locked);
        p.calculate_max(reg, &bm);
        assert_eq!(p.max_citizens, 4);
        assert_eq!(
            Population::house_with_spare_bed(reg, &bm),
            Some([40, 64, 0])
        );
    }

    #[test]
    fn settlers_housing_and_children() {
        let reg = BuildingRegistry::minecolonies();
        let mut bm = BuildingManager::default();
        let mut r = JavaRandom::new(42);
        let n = names();
        let mut p = Population::new(&mut r);
        let mut ctx = PopulationContext {
            names: &n,
            move_in: true,
            auto_housing: true,
            overall_happiness: 5.0,
            initial_citizens: 4,
            rand: &mut r,
        };
        house(&mut bm, reg, "minecolonies:townhall", [0, 64, 0], 1);
        let mut arrived = Vec::new();
        for _ in 0..200 {
            arrived.extend(p.tick_settlers(&mut ctx, Some(1)));
        }
        assert_eq!(arrived, vec![1, 2, 3, 4]);
        let females = p.citizens.values().filter(|c| c.female).count();
        assert_eq!(females, 2);

        house(&mut bm, reg, "minecolonies:residence", [10, 64, 0], 3);
        house(&mut bm, reg, "minecolonies:residence", [20, 64, 0], 3);
        let moved = p.house_homeless(reg, &mut bm, true);
        assert_eq!(moved.len(), 4);
        assert_eq!(bm.get([10, 64, 0]).unwrap().residents(), &[1, 2, 3]);
        assert_eq!(p.max(None), 6);

        let mut born = Vec::new();
        for _ in 0..60 {
            born.extend(p.tick_children(reg, &mut bm, &mut ctx, None));
        }
        assert_eq!(born.len(), 2, "two free beds");
        for id in &born {
            let c = &p.citizens[id];
            assert!(c.child);
            assert!(!c.parents.0.is_empty());
            let first = p.citizens.values().find(|x| x.name == c.parents.0).unwrap();
            assert!(first.children.contains(id));
            if !c.parents.1.is_empty() {
                let second = p.citizens.values().find(|x| x.name == c.parents.1).unwrap();
                assert_eq!(first.partner, second.id);
                assert_eq!(second.partner, first.id);
                // The surname comes from a parent.
                let last = c.name.split(' ').nth(1).unwrap();
                assert!(first.name.ends_with(last) || second.name.ends_with(last));
            }
        }
        // Siblings know each other when they share a parent.
        let (a, b) = (&p.citizens[&born[0]], &p.citizens[&born[1]]);
        if a.parents.0 == b.parents.0 || a.parents.0 == b.parents.1 {
            assert!(b.siblings.contains(&a.id) && a.siblings.contains(&b.id));
        }
        // The colony is full now.
        assert_eq!(p.try_spawn_child(reg, &mut bm, &mut ctx, None), None);

        // Growing up.
        let kid = born[0];
        let mut active = 0;
        p.child_time = 0;
        assert!(!p.try_grow_up(kid, &mut active, 0.0, ctx.rand));
        active = 70001;
        assert!(p.try_grow_up(kid, &mut active, 0.0, ctx.rand));
        assert!(!p.citizens[&kid].child);

        // Save and load.
        let saved = p.to_json();
        let mut q = Population::new(ctx.rand);
        q.read_json(&saved, &Diseases::default(), ctx.rand, &mut |_, _| {
            "X Y".into()
        });
        assert_eq!(q.citizens.len(), p.citizens.len());
        assert_eq!(q.citizens[&kid].name, p.citizens[&kid].name);
        assert_eq!(q.citizens[&born[1]].parents, p.citizens[&born[1]].parents);
    }

    #[test]
    fn death_and_mourning() {
        let reg = BuildingRegistry::minecolonies();
        let mut bm = BuildingManager::default();
        let mut r = JavaRandom::new(7);
        let n = names();
        let mut p = Population::new(&mut r);
        let mut ctx = PopulationContext {
            names: &n,
            move_in: true,
            auto_housing: true,
            overall_happiness: 5.0,
            initial_citizens: 4,
            rand: &mut r,
        };
        for _ in 0..5 {
            p.create(&mut ctx);
        }
        house(&mut bm, reg, "minecolonies:residence", [0, 64, 0], 3);
        for id in [1, 2, 3] {
            p.move_in(reg, &mut bm, [0, 64, 0], id);
        }
        p.citizens.get_mut(&4).unwrap().partner = 1;
        p.citizens.get_mut(&1).unwrap().partner = 4;
        p.citizens.get_mut(&3).unwrap().job = Some(Job::new("minecolonies:knight"));
        let dead = p.remove(reg, &mut bm, 1, true).unwrap();
        assert_eq!(bm.get([0, 64, 0]).unwrap().residents(), &[2, 3]);
        let grieving = |p: &Population, id| p.citizens[&id].mourning.deceased.contains(&dead.name);
        assert!(grieving(&p, 2), "housemate");
        assert!(!grieving(&p, 3), "guards do not mourn");
        assert!(grieving(&p, 4), "partner");
        assert!(!grieving(&p, 5));
        assert_eq!(p.citizens[&4].partner, 0);
        p.on_wake_up();
        assert!(p.citizens[&2].mourning.mourning);
        p.on_wake_up();
        assert!(!p.citizens[&2].mourning.mourning && p.citizens[&2].mourning.deceased.is_empty());
    }
}
