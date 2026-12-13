//! The colony as a whole (`Colony`): its state machine (inactive, unloaded, active), the tick
//! schedule that drives the managers, day and night, and saving and loading.
//!
//! The schedule is a port of `TickRateStateMachine` with `TickingTransition`s: every world tick
//! the transitions of the current state count down by one; the first one that reaches zero is
//! reset to its rate and runs. A transition that changes (or re-enters) the state ends the tick,
//! so the transitions after it do not count down that tick — as in Java.

use std::collections::BTreeMap;

use minecolonies_data::colony::Diseases;
use minecolonies_data::names::NameStyle;
use minecolonies_data::rand::Rand;
use minecolonies_quests::{CitizenId, QuestColony, QuestEvent, QuestManager, QuestRegistry};
use minecolonies_research::{ColonyResearch, GlobalResearchTree, ResearchEvent};
use serde_json::{Map, Value, json};

use crate::buildings::{BlockPos, BuildingManager, BuildingRegistry};
use crate::chronicle::{Chronicle, EventDescription, News, Statistics};
use crate::permissions::{PermissionEvent, Permissions};
use crate::population::{COLONY_TICK, Population, PopulationContext};
use crate::raids::{RaidColony, RaidConfig, RaidManager, RaidOutcome, RaidWorld};
use crate::requests::{RequestManager, RequestWorld};
use crate::workorders::{WorkManager, WorkWorld};

/// `ColonyConstants.UPDATE_STATE_INTERVAL`.
pub const UPDATE_STATE_INTERVAL: i32 = 100;
pub const UPDATE_SUBSCRIBERS_INTERVAL: i32 = 20;
pub const UPDATE_RS_INTERVAL: i32 = 11;
pub const UPDATE_TRAVELING_INTERVAL: i32 = 20;
pub const UPDATE_DAYTIME_INTERVAL: i32 = 20;
pub const CHECK_WAYPOINT_EVERY: i32 = 100;
/// `TickRateConstants.MAX_TICKRATE`: the slow colony tick.
pub const MAX_TICKRATE: i32 = COLONY_TICK;
/// Citizen and animal data tick every three seconds.
pub const CITIZEN_DATA_INTERVAL: i32 = 60;
pub const WORK_MANAGER_INTERVAL: i32 = 20;
/// `TickRateConstants.MAX_AI_TICKRATE` and `MAX_TICKRATE_VARIANT`.
pub const MAX_AI_TICKRATE: i32 = 20 * 60 * 10;
pub const MAX_TICKRATE_VARIANT: i32 = 50;
/// `CitizenConstants.NIGHT`: from this time of day on it is night.
pub const NIGHT: i64 = 12600;
pub const ONE_HOUR_IN_MILLIS: i64 = 3_600_000;
/// `ColonyConstants.DATA_VERSION`.
pub const DATA_VERSION: i32 = 1;
pub const DEFAULT_STYLE: &str = "Medieval Oak";

/// `ResearchConstants.CITIZEN_CAP`.
pub const CITIZEN_CAP_EFFECT: &str = "minecolonies:effects/citizencapaddition";
/// The university's researcher module.
const UNIVERSITY: &str = "minecolonies:university";
const RESEARCHER_MODULE: &str = "university_work";

/// The game content a colony works with (registries loaded from MineColonies' data).
#[derive(Clone, Copy)]
pub struct Content<'a> {
    pub buildings: &'a BuildingRegistry,
    pub research: &'a GlobalResearchTree,
    pub quests: &'a QuestRegistry,
    pub names: &'a NameStyle,
}

/// `WorldUtil.isDayTime`.
pub fn is_day_time(day_time: i64) -> bool {
    // Java `%`: a negative time (possible with `/time set`) counts as day.
    day_time % 24000 <= NIGHT
}

/// `ColonyState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColonyState {
    /// No world, or nobody around: nothing ticks.
    Inactive,
    /// Owners are online but not near: only the slow unloaded tick runs.
    Unloaded,
    /// Someone is near: everything ticks.
    Active,
}

/// What a scheduled transition does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    UpdateState,
    CitizenData,
    AnimalData,
    Subscribers,
    Requests,
    Travellers,
    DayTime,
    WayPoints,
    Slow,
    WorkManager,
    UnloadedTick,
}

/// One `TickingTransition`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    pub state: ColonyState,
    pub job: Job,
    pub rate: i32,
    pub ticks_to_update: i32,
}

/// The colony's `TickRateStateMachine`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub state: ColonyState,
    pub transitions: Vec<Transition>,
}

impl Schedule {
    /// The transitions of `Colony`'s constructor, in order. `offset` is the global
    /// `tickOffsetVariant` when the colony is created (it spreads colonies over ticks).
    pub fn new(offset: i32) -> Self {
        use ColonyState::*;
        use Job::*;
        let list = [
            (Inactive, UpdateState, UPDATE_STATE_INTERVAL),
            (Unloaded, UpdateState, UPDATE_STATE_INTERVAL),
            (Active, UpdateState, UPDATE_STATE_INTERVAL),
            (Active, CitizenData, CITIZEN_DATA_INTERVAL),
            (Active, AnimalData, CITIZEN_DATA_INTERVAL),
            (Active, Subscribers, UPDATE_SUBSCRIBERS_INTERVAL),
            (Active, Requests, UPDATE_RS_INTERVAL),
            (Active, Travellers, UPDATE_TRAVELING_INTERVAL),
            (Active, DayTime, UPDATE_DAYTIME_INTERVAL),
            (Active, WayPoints, CHECK_WAYPOINT_EVERY),
            (Active, Slow, MAX_TICKRATE),
            (Active, WorkManager, WORK_MANAGER_INTERVAL),
            (Unloaded, UnloadedTick, MAX_TICKRATE),
        ];
        let mut variant = offset.rem_euclid(MAX_TICKRATE_VARIANT);
        let transitions = list
            .into_iter()
            .map(|(state, job, rate)| {
                let rate = rate.clamp(1, MAX_AI_TICKRATE);
                let t = Transition {
                    state,
                    job,
                    rate,
                    ticks_to_update: variant % rate,
                };
                variant += 1;
                if variant >= MAX_TICKRATE_VARIANT {
                    variant = 0;
                }
                t
            })
            .collect();
        Self {
            state: Inactive,
            transitions,
        }
    }

    /// One tick: runs the job that is due, if any. `run` returns the new state when the
    /// transition's condition held (the state may stay the same), `None` otherwise.
    pub fn tick(&mut self, run: &mut dyn FnMut(Job) -> Option<ColonyState>) {
        let state = self.state;
        for i in 0..self.transitions.len() {
            let t = &mut self.transitions[i];
            if t.state != state {
                continue;
            }
            t.ticks_to_update -= 1;
            if t.ticks_to_update > 0 {
                continue;
            }
            t.ticks_to_update = t.rate;
            if let Some(next) = run(t.job) {
                self.state = next;
                return;
            }
        }
    }
}

/// What the colony needs from the world and the server around it.
pub trait ColonyWorld {
    /// The colony's world is loaded.
    fn world_loaded(&self) -> bool {
        true
    }
    /// `getDayTime` of the colony's world.
    fn day_time(&self) -> i64;
    /// Players near the colony (`getCloseSubscribers`).
    fn close_subscribers(&self) -> usize;
    /// Owners and officers online (`getImportantColonyPlayers`).
    fn important_players(&self) -> usize;
    fn loaded_chunks(&self) -> usize;
    /// Wall clock in milliseconds (`System.currentTimeMillis`).
    fn now_millis(&self) -> i64;
    /// Average happiness of the citizens (`getOverallHappiness`).
    fn overall_happiness(&self) -> f64 {
        5.5
    }
    /// `TravellingManager.onTick`; `false` means the manager wants the tick to end.
    fn tick_travellers(&mut self) -> bool {
        true
    }
    fn requests(&self) -> &dyn RequestWorld;
    fn work(&self) -> &dyn WorkWorld;
}

/// Things the platform has to do in reply to a colony tick.
#[derive(Debug, Clone, PartialEq)]
pub enum ColonyEvent {
    StateChanged(ColonyState),
    /// Night fell: events and raids may start, happiness is checked if players are near, the news
    /// are computed (`eventManager.onNightFall`, `raidManager.onNightFall`, `computeNews`).
    NightFall {
        players_near: bool,
    },
    /// Tonight's news for the important players (`computeNews`).
    News(News),
    /// A player's rank changed.
    Permission(PermissionEvent),
    /// A new day began.
    Dawn {
        day: i32,
    },
    /// The colony was offline for more than an hour (`processOfflineTime`, seconds).
    OfflineTime {
        seconds: i64,
    },
    /// A settler arrived.
    Settler {
        citizen: i32,
    },
    /// A child was born.
    Child {
        citizen: i32,
    },
    /// A research started, finished or became available.
    Research(ResearchEvent),
    /// Something from the quest manager (offers, rewards, …).
    Quest(QuestEvent),
    /// Citizen data (`tickCitizenData`), animals, subscribers, waypoints and the slow manager
    /// ticks (visitors, graves, events, other buildings) the platform runs.
    Run(Job),
}

/// The town hall settings the colony itself reads.
#[derive(Debug, Clone, PartialEq)]
pub struct ColonySettings {
    pub move_in: bool,
    pub auto_housing: bool,
    pub initial_citizens: i32,
}

impl Default for ColonySettings {
    fn default() -> Self {
        Self {
            move_in: true,
            auto_housing: false,
            initial_citizens: crate::population::INITIAL_CITIZENS_CONFIG,
        }
    }
}

/// One colony.
#[derive(Debug, Clone, PartialEq)]
pub struct Colony {
    pub id: i32,
    pub name: String,
    pub dimension: String,
    pub center: BlockPos,
    pub pack: String,
    pub day: i32,
    pub is_day: bool,
    pub schedule: Schedule,
    pub mercenary_last_use: i64,
    pub last_online_time: i64,
    pub can_be_auto_deleted: bool,
    /// `ChatFormatting` ordinal.
    pub team_color: i32,
    pub texture_style: String,
    pub name_style: String,
    pub free_blocks: Vec<String>,
    pub free_positions: Vec<BlockPos>,
    /// Waypoint positions and their block state (NBT as JSON).
    pub waypoints: BTreeMap<BlockPos, Value>,
    /// Hours since an officer was last near (`abandoned`).
    pub last_contact_hours: i32,
    pub settings: ColonySettings,
    pub buildings: BuildingManager,
    pub population: Population,
    pub requests: RequestManager,
    pub work: WorkManager,
    pub research: ColonyResearch,
    pub quests: QuestManager,
    pub stats: Statistics,
    pub chronicle: Chronicle,
    pub permissions: Permissions,
    pub raids: RaidManager,
    /// Saved parts this crate does not interpret yet (visitors, graves, …),
    /// written back unchanged.
    pub extra: Map<String, Value>,
    pub dirty: bool,
    pub events: Vec<ColonyEvent>,
}

impl Colony {
    pub fn new(
        id: i32,
        name: &str,
        dimension: &str,
        center: BlockPos,
        content: &Content,
        rand: &mut dyn Rand,
    ) -> Self {
        Self {
            id,
            name: name.to_owned(),
            dimension: dimension.to_owned(),
            center,
            pack: DEFAULT_STYLE.to_owned(),
            day: 0,
            is_day: true,
            schedule: Schedule::new(0),
            mercenary_last_use: 0,
            last_online_time: 0,
            can_be_auto_deleted: true,
            team_color: 15, // WHITE
            texture_style: "default".into(),
            name_style: "default".into(),
            free_blocks: Vec::new(),
            free_positions: Vec::new(),
            waypoints: BTreeMap::new(),
            last_contact_hours: 0,
            settings: ColonySettings::default(),
            buildings: BuildingManager::default(),
            population: Population::new(rand),
            requests: RequestManager::new(center),
            work: WorkManager::default(),
            research: ColonyResearch::new(content.research),
            quests: QuestManager::default(),
            stats: Statistics::default(),
            chronicle: Chronicle::default(),
            permissions: Permissions::new(),
            raids: RaidManager::default(),
            extra: Map::new(),
            dirty: true,
            events: Vec::new(),
        }
    }

    pub fn state(&self) -> ColonyState {
        self.schedule.state
    }

    /// `onWorldTick`: one world tick.
    pub fn tick(&mut self, w: &mut dyn ColonyWorld, content: &Content, rand: &mut dyn Rand) {
        let mut schedule = std::mem::replace(&mut self.schedule, Schedule::new(0));
        let before = schedule.state;
        schedule.tick(&mut |job| self.run(job, before, w, content, rand));
        if schedule.state != before {
            self.events.push(ColonyEvent::StateChanged(schedule.state));
        }
        self.schedule = schedule;
        self.flush_permissions();
    }

    fn run(
        &mut self,
        job: Job,
        state: ColonyState,
        w: &mut dyn ColonyWorld,
        content: &Content,
        rand: &mut dyn Rand,
    ) -> Option<ColonyState> {
        match job {
            Job::UpdateState => Some(self.update_state(&*w)),
            Job::Requests => {
                self.requests.tick(w.requests());
                None
            }
            Job::Travellers => (!w.tick_travellers()).then_some(state),
            Job::DayTime => {
                self.check_day_time(&*w);
                None
            }
            Job::WorkManager => {
                self.work
                    .tick(&mut self.buildings, content.buildings, w.work());
                None
            }
            Job::Slow => {
                self.slow_tick(&*w, content, rand);
                None
            }
            Job::UnloadedTick => {
                self.population.update_child_time();
                self.events.push(ColonyEvent::Run(Job::UnloadedTick));
                None
            }
            other => {
                self.events.push(ColonyEvent::Run(other));
                None
            }
        }
    }

    /// `updateState`.
    fn update_state(&mut self, w: &dyn ColonyWorld) -> ColonyState {
        if !w.world_loaded() {
            return ColonyState::Inactive;
        }
        if w.close_subscribers() > 0 || (w.loaded_chunks() > 40 && w.important_players() > 0) {
            self.dirty = true;
            return ColonyState::Active;
        }
        if w.important_players() > 0 {
            self.dirty = true;
            return ColonyState::Unloaded;
        }
        ColonyState::Inactive
    }

    /// `checkDayTime`.
    fn check_day_time(&mut self, w: &dyn ColonyWorld) {
        let day = is_day_time(w.day_time());
        if self.is_day && !day {
            self.is_day = false;
            self.population.all_asleep = false;
            self.events.push(ColonyEvent::NightFall {
                players_near: w.close_subscribers() > 0,
            });
            if let Some(news) = self.chronicle.compute_news(self.day) {
                self.events.push(ColonyEvent::News(news));
            }
        } else if !self.is_day && day {
            self.is_day = true;
            self.day += 1;
            self.population.on_wake_up();
            self.events.push(ColonyEvent::Dawn { day: self.day });
        }
    }

    /// `maxCitizensFromResearch`'s input: the citizen cap effect, `None` when no research gives it.
    pub fn citizen_cap(&self, content: &Content) -> Option<f64> {
        content
            .research
            .has_effect(CITIZEN_CAP_EFFECT)
            .then(|| self.research.effects.strength(CITIZEN_CAP_EFFECT))
    }

    /// Every building as `(type, level)`, for research and quest requirements.
    pub fn building_levels(&self) -> Vec<(String, u32)> {
        self.buildings
            .buildings
            .values()
            .map(|b| (b.type_id.clone(), b.level.max(0) as u32))
            .collect()
    }

    /// `checkAutoStartResearch`, after a building was built or upgraded (and after loading).
    pub fn check_autostart_research(&mut self, content: &Content) {
        let levels = self.building_levels();
        for e in self.research.check_autostart(content.research, &levels) {
            self.events.push(ColonyEvent::Research(e));
        }
    }

    /// `BuildingUniversity.onColonyTick` for every university: each researcher advances one
    /// research in progress.
    fn tick_universities(&mut self, content: &Content) {
        let researchers: Vec<usize> = self
            .buildings
            .of_type(UNIVERSITY)
            .map(|b| b.assigned.get(RESEARCHER_MODULE).map_or(0, Vec::len))
            .collect();
        for n in researchers {
            for id in self.research.university_tick(content.research, n) {
                self.events
                    .push(ColonyEvent::Research(ResearchEvent::Finished(id)));
            }
        }
    }

    /// `QuestManager.onColonyTick`, with the citizens' quest lists kept in their data.
    fn tick_quests(&mut self, content: &Content, rand: &mut dyn Rand) {
        let mut quests = std::mem::take(&mut self.quests);
        quests.citizens = self
            .population
            .citizens
            .values()
            .map(|c| {
                (
                    c.id,
                    minecolonies_quests::manager::CitizenQuests {
                        available: c.available_quests.iter().cloned().collect(),
                        participating: c.participating_quests.iter().cloned().collect(),
                        finished: c.finished_quests.iter().cloned().collect(),
                        finished_participation: c.finished_participation.iter().cloned().collect(),
                    },
                )
            })
            .collect();
        quests.tick(content.quests, &mut QuestView { c: self, rand });
        for (id, q) in &quests.citizens {
            if let Some(c) = self.population.citizens.get_mut(id) {
                c.available_quests = q.available.iter().cloned().collect();
                c.participating_quests = q.participating.iter().cloned().collect();
                c.finished_quests = q.finished.iter().cloned().collect();
                c.finished_participation = q.finished_participation.iter().cloned().collect();
            }
        }
        for e in quests.take_events() {
            self.events.push(ColonyEvent::Quest(e));
        }
        self.quests = quests;
    }

    /// `worldTickSlow`: settlers, universities, children, quests, offline time, child growing
    /// time (in Java's order).
    fn slow_tick(&mut self, w: &dyn ColonyWorld, content: &Content, rand: &mut dyn Rand) {
        let (reg, names) = (content.buildings, content.names);
        let cap = self.citizen_cap(content);
        let town_hall = self.buildings.town_hall().map(|b| b.level);
        let mut ctx = PopulationContext {
            names,
            move_in: self.settings.move_in,
            auto_housing: self.settings.auto_housing,
            overall_happiness: w.overall_happiness(),
            initial_citizens: self.settings.initial_citizens,
            rand,
        };
        if let Some(c) = self.population.tick_settlers(&mut ctx, town_hall) {
            self.events.push(ColonyEvent::Settler { citizen: c });
        }
        self.tick_universities(content);
        if let Some(c) = self
            .population
            .tick_children(reg, &mut self.buildings, &mut ctx, cap)
        {
            self.events.push(ColonyEvent::Child { citizen: c });
        }
        self.tick_quests(content, rand);
        self.events.push(ColonyEvent::Run(Job::Slow));
        let now = w.now_millis();
        if self.last_online_time != 0 {
            let past = now - self.last_online_time;
            if past > ONE_HOUR_IN_MILLIS {
                self.events.push(ColonyEvent::OfflineTime {
                    seconds: past / 1000,
                });
            }
        }
        self.last_online_time = now;
        self.population.update_child_time();
    }

    /// `usedMercenaries`.
    pub fn used_mercenaries(&mut self, game_time: i64) {
        self.mercenary_last_use = game_time;
        self.dirty = true;
    }

    /// `useAdditionalChildTime`.
    pub fn use_child_time(&mut self, amount: i32) -> bool {
        if self.population.child_time < amount {
            return false;
        }
        self.population.child_time -= amount;
        true
    }

    pub fn add_waypoint(&mut self, pos: BlockPos, block: Value) {
        self.waypoints.insert(pos, block);
        self.dirty = true;
    }

    pub fn add_free_position(&mut self, pos: BlockPos) {
        if !self.free_positions.contains(&pos) {
            self.free_positions.push(pos);
        }
        self.dirty = true;
    }

    pub fn remove_free_position(&mut self, pos: BlockPos) {
        self.free_positions.retain(|p| *p != pos);
        self.dirty = true;
    }

    pub fn add_free_block(&mut self, block: &str) {
        if !self.free_blocks.iter().any(|b| b == block) {
            self.free_blocks.push(block.to_owned());
        }
        self.dirty = true;
    }

    /// `getColonyRaidLevel`.
    pub fn raid_level(&self, content: &Content) -> i32 {
        crate::raids::colony_raid_level(
            self.population.citizens.values().map(|c| {
                let skills: i32 = c.skills.skills.iter().map(|s| s.level).sum();
                (c.child, skills)
            }),
            self.buildings.buildings.values().map(|b| b.level),
            self.research.completed().count(),
            self.population.citizens.len(),
            self.population.max(self.citizen_cap(content)),
        )
    }

    /// `raidManager.onNightFall`, which the platform runs on [`ColonyEvent::NightFall`] with the
    /// world's raid view.
    pub fn raid_night_fall(
        &mut self,
        w: &mut dyn RaidWorld,
        config: &RaidConfig,
        content: &Content,
        rand: &mut dyn Rand,
    ) -> Option<RaidOutcome> {
        let colony = RaidColony {
            center: self.center,
            raid_level: self.raid_level(content),
            max_citizens: self.population.max(self.citizen_cap(content)),
            config,
        };
        let out = self.raids.on_night_fall(w, colony, rand);
        if out.is_some() || self.raids.dirty {
            self.dirty = true;
        }
        out
    }

    /// `addEventDescription`: a chronicle entry for today.
    pub fn add_event_description(&mut self, e: EventDescription) {
        self.chronicle.add(e, self.day);
        self.dirty = true;
    }

    /// Hands permission changes to the platform and marks the colony dirty if they changed.
    pub fn flush_permissions(&mut self) {
        if self.permissions.dirty {
            self.dirty = true;
        }
        for e in self.permissions.events.drain(..) {
            self.events.push(ColonyEvent::Permission(e));
        }
    }

    pub fn remove_free_block(&mut self, block: &str) {
        self.free_blocks.retain(|b| b != block);
        self.dirty = true;
    }

    /// `write`, with Java's keys.
    pub fn to_json(&mut self) -> Value {
        let pos = |p: &BlockPos| json!({"x": p[0], "y": p[1], "z": p[2]});
        let mut o = self.extra.clone();
        let mut put = |k: &str, v: Value| {
            o.insert(k.to_owned(), v);
        };
        put("data_version", json!(DATA_VERSION));
        put("id", json!(self.id));
        put("dimension", json!(self.dimension));
        put("name", json!(self.name));
        put("center", pos(&self.center));
        put("mercenaryUseTime", json!(self.mercenary_last_use));
        put("childTime", json!(self.population.child_time));
        put(
            "buildingManager",
            json!({"buildings": self.buildings.to_json()}),
        );
        let citizens = self.population.to_json();
        put("citizenManager", json!({"citizens": citizens["citizens"]}));
        put("work", self.work.to_json());
        put(
            "waypoints",
            Value::Array(
                self.waypoints
                    .iter()
                    .map(|(p, b)| json!({"waypoints": pos(p), "block": b}))
                    .collect(),
            ),
        );
        put("freeBlocks", json!(self.free_blocks));
        put(
            "freePositions",
            Value::Array(
                self.free_positions
                    .iter()
                    .map(|p| json!({"freePositions": pos(p)}))
                    .collect(),
            ),
        );
        put("abandoned", json!(self.last_contact_hours));
        put("requestManager", self.requests.to_json());
        put("pack", json!(self.pack));
        put("autoDelete", json!(self.can_be_auto_deleted));
        put("teamcolor", json!(self.team_color));
        put("lastOnlineTime", json!(self.last_online_time));
        put("textstyle", json!(self.texture_style));
        put("namestyle", json!(self.name_style));
        put("colonyday", json!(self.day));
        put("research", self.research.to_json());
        put("quest_manager", self.quests.to_json());
        put("stat_manager", self.stats.to_json());
        put("event_desc_manager", self.chronicle.to_json());
        self.permissions.write_json(&mut o);
        self.raids.write_json(&mut o);
        self.raids.dirty = false;
        self.permissions.dirty = false;
        self.dirty = false;
        Value::Object(o)
    }

    /// `loadColony` + `read`. Housing caps are recomputed; unknown parts are kept in `extra`.
    pub fn from_json(
        v: &Value,
        content: &Content,
        diseases: &Diseases,
        rand: &mut dyn Rand,
        make_name: &mut dyn FnMut(&mut dyn Rand, bool) -> String,
        profile_name: &dyn Fn(&str) -> Option<String>,
    ) -> Option<Self> {
        let o = v.as_object()?;
        let i = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0);
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        let pos_of = |p: &Value| -> BlockPos {
            let c = |a: &str| p.get(a).and_then(Value::as_i64).unwrap_or(0) as i32;
            [c("x"), c("y"), c("z")]
        };
        let center = pos_of(v.get("center")?);
        let reg = content.buildings;
        let mut c = Colony::new(
            i("id") as i32,
            &s("name"),
            &s("dimension"),
            center,
            content,
            rand,
        );
        c.mercenary_last_use = i("mercenaryUseTime");
        c.population.read_json(
            &json!({
                "citizens": v.pointer("/citizenManager/citizens").cloned().unwrap_or(json!([])),
                "childTime": i("childTime"),
            }),
            diseases,
            rand,
            make_name,
        );
        c.buildings = BuildingManager::from_json(
            v.pointer("/buildingManager/buildings")
                .unwrap_or(&Value::Null),
        );
        c.population.calculate_max(reg, &c.buildings);
        if let Some(wv) = v.get("work") {
            c.work.read_json(wv, &mut c.buildings, &|_| None);
        }
        for w in v
            .get("waypoints")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(p) = w.get("waypoints") {
                c.waypoints
                    .insert(pos_of(p), w.get("block").cloned().unwrap_or(Value::Null));
            }
        }
        c.free_blocks = v
            .get("freeBlocks")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        c.free_positions = v
            .get("freePositions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|p| p.get("freePositions").map(pos_of))
            .collect();
        c.last_contact_hours = i("abandoned") as i32;
        // Old saves name a style, newer ones a pack.
        c.pack = if v.get("style").is_some() {
            s("style")
        } else {
            s("pack")
        };
        c.can_be_auto_deleted = v.get("autoDelete").and_then(Value::as_bool).unwrap_or(true);
        if v.get("teamcolor").is_some() {
            c.team_color = i("teamcolor") as i32;
        }
        if let Some(rm) = v.get("requestManager").and_then(RequestManager::from_json) {
            c.requests = rm;
        }
        c.last_online_time = i("lastOnlineTime");
        if v.get("textstyle").is_some() {
            c.texture_style = s("textstyle");
        }
        if v.get("namestyle").is_some() {
            c.name_style = s("namestyle");
        }
        c.day = i("colonyday") as i32;
        c.permissions = Permissions::read_json(v, profile_name, rand);
        c.permissions.dirty = false;
        c.raids = RaidManager::read_json(v);
        if let Some(st) = v.get("stat_manager") {
            c.stats = Statistics::from_json(st);
        }
        if let Some(ev) = v.get("event_desc_manager") {
            c.chronicle = Chronicle::from_json(ev);
        }
        if let Some(q) = v.get("quest_manager") {
            c.quests.read_json(content.quests, q);
        }
        if let Some(r) = v.get("research") {
            c.research = ColonyResearch::from_json(content.research, r);
            c.check_autostart_research(content);
        }
        const KNOWN: &[&str] = &[
            "data_version",
            "id",
            "dimension",
            "name",
            "center",
            "mercenaryUseTime",
            "childTime",
            "buildingManager",
            "citizenManager",
            "work",
            "waypoints",
            "freeBlocks",
            "freePositions",
            "abandoned",
            "requestManager",
            "pack",
            "style",
            "autoDelete",
            "teamcolor",
            "lastOnlineTime",
            "textstyle",
            "namestyle",
            "colonyday",
            "research",
            "quest_manager",
            "stat_manager",
            "event_desc_manager",
        ];
        c.extra = o
            .iter()
            .filter(|(k, _)| {
                !KNOWN.contains(&k.as_str())
                    && !Permissions::KEYS.contains(&k.as_str())
                    && !RaidManager::KEYS.contains(&k.as_str())
            })
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        c.dirty = false;
        Some(c)
    }
}

/// The colony as the quest manager sees it.
struct QuestView<'a> {
    c: &'a Colony,
    rand: &'a mut dyn Rand,
}

impl QuestColony for QuestView<'_> {
    fn day(&self) -> i32 {
        self.c.day
    }
    fn citizens(&self) -> Vec<CitizenId> {
        self.c.population.citizens.keys().copied().collect()
    }
    fn citizen_data(&self, id: CitizenId) -> Option<Value> {
        self.c.population.citizens.get(&id).map(|d| d.to_json())
    }
    fn colony_data(&self) -> Value {
        json!({
            "name": self.c.name,
            "colonyday": self.c.day,
            "buildingManager": {"buildings": self.c.buildings.to_json()},
        })
    }
    fn buildings(&self) -> Vec<(String, u32)> {
        self.c.building_levels()
    }
    fn research_complete(&self, research: &str) -> bool {
        self.c.research.is_complete(research)
    }
    fn random(&mut self, bound: u32) -> u32 {
        self.rand.next_int(bound.max(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::requests::{CraftRecipe, ItemInfo};
    use crate::storage::ItemKey;
    use crate::workorders::OpenWorld;
    use minecolonies_data::rand::JavaRandom;

    struct W {
        time: i64,
        near: usize,
        important: usize,
        now: i64,
    }
    impl ItemInfo for W {
        fn in_tag(&self, _: &ItemKey, _: &str) -> bool {
            false
        }
        fn is_fuel(&self, _: &ItemKey) -> bool {
            false
        }
        fn nutrition(&self, _: &ItemKey) -> Option<i32> {
            None
        }
        fn is_cookable(&self, _: &ItemKey) -> bool {
            false
        }
        fn tool_level(&self, _: &ItemKey, _: &str) -> Option<i32> {
            None
        }
    }
    impl RequestWorld for W {
        fn items(&self) -> &dyn ItemInfo {
            self
        }
        fn building_stacks(&self, _: BlockPos) -> Vec<(ItemKey, u32)> {
            Vec::new()
        }
        fn warehouse_stacks(&self, _: BlockPos) -> Vec<(ItemKey, u32, BlockPos)> {
            Vec::new()
        }
        fn is_warehouse(&self, _: BlockPos) -> bool {
            false
        }
        fn has_couriers(&self, _: BlockPos) -> bool {
            false
        }
        fn recipes(&self, _: BlockPos) -> Vec<CraftRecipe> {
            Vec::new()
        }
    }
    impl ColonyWorld for W {
        fn day_time(&self) -> i64 {
            self.time
        }
        fn close_subscribers(&self) -> usize {
            self.near
        }
        fn important_players(&self) -> usize {
            self.important
        }
        fn loaded_chunks(&self) -> usize {
            0
        }
        fn now_millis(&self) -> i64 {
            self.now
        }
        fn requests(&self) -> &dyn RequestWorld {
            self
        }
        fn work(&self) -> &dyn WorkWorld {
            &OpenWorld
        }
    }

    /// A small research tree: an autostart, instant research that raises the citizen cap, and
    /// a slow one for the university.
    fn research_tree() -> &'static GlobalResearchTree {
        static T: std::sync::OnceLock<GlobalResearchTree> = std::sync::OnceLock::new();
        T.get_or_init(|| {
            let mut m = minecolonies_research::global::ResearchJson::new();
            m.insert(
                CITIZEN_CAP_EFFECT.into(),
                json!({"effect": true, "levels": [50]}),
            );
            m.insert(
                "minecolonies:civil".into(),
                json!({"branch-name": "civ", "base-time": 0.01}),
            );
            m.insert(
                "minecolonies:civil/cap".into(),
                json!({"branch": "minecolonies:civil", "researchLevel": 1, "autostart": true,
                       "instant": true, "effects": [{"id": CITIZEN_CAP_EFFECT, "level": 1}]}),
            );
            m.insert(
                "minecolonies:civil/slow".into(),
                json!({"branch": "minecolonies:civil", "researchLevel": 1}),
            );
            GlobalResearchTree::from_json(&m)
        })
    }

    fn content(names: &NameStyle) -> Content<'_> {
        static Q: std::sync::OnceLock<QuestRegistry> = std::sync::OnceLock::new();
        Content {
            buildings: BuildingRegistry::minecolonies(),
            research: research_tree(),
            quests: Q.get_or_init(QuestRegistry::default),
            names,
        }
    }

    fn setup() -> (Colony, W, NameStyle, JavaRandom) {
        let mut rand = JavaRandom::new(7);
        let names = NameStyle::parse(&json!({"parts": 2, "order": "WESTERN",
            "male_firstname": ["Adam", "Bob"], "female_firstname": ["Eve", "Ann"],
            "surnames": ["Smith", "Stone"]}))
        .expect("names");
        let c = Colony::new(
            1,
            "Test",
            "minecraft:overworld",
            [0, 64, 0],
            &content(&names),
            &mut rand,
        );
        let w = W {
            time: 1000,
            near: 1,
            important: 1,
            now: 1_000_000,
        };
        (c, w, names, rand)
    }

    #[test]
    fn schedule_offsets_and_order() {
        let s = Schedule::new(0);
        let t: Vec<i32> = s.transitions.iter().map(|t| t.ticks_to_update).collect();
        // `tickOffsetVariant % rate`, the variant counting up per transition.
        assert_eq!(t, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        let mut s = Schedule::new(0);
        let mut ran = Vec::new();
        // Inactive: its update-state transition is due at once and keeps the state.
        s.tick(&mut |j| {
            ran.push(j);
            Some(ColonyState::Inactive)
        });
        assert_eq!(ran, vec![Job::UpdateState]);
        // Next due 100 ticks later.
        ran.clear();
        for _ in 0..99 {
            s.tick(&mut |j| {
                ran.push(j);
                Some(ColonyState::Inactive)
            });
        }
        assert!(ran.is_empty());
        s.tick(&mut |j| {
            ran.push(j);
            Some(ColonyState::Active)
        });
        assert_eq!((ran.len(), s.state), (1, ColonyState::Active));
    }

    #[test]
    fn active_colony_runs_its_managers() {
        let (mut c, mut w, names, mut rand) = setup();
        let reg = BuildingRegistry::minecolonies();
        // A town hall: settlers come.
        c.buildings
            .add(
                reg,
                "minecolonies:townhall",
                [0, 64, 0],
                "P",
                "x/townhall1.blueprint",
            )
            .unwrap()
            .level = 1;
        for _ in 0..1 {
            c.tick(&mut w, &content(&names), &mut rand);
        }
        assert_eq!(c.state(), ColonyState::Active);
        assert_eq!(
            c.events,
            vec![ColonyEvent::StateChanged(ColonyState::Active)]
        );
        let mut jobs: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..1000 {
            c.tick(&mut w, &content(&names), &mut rand);
        }
        for e in &c.events {
            if let ColonyEvent::Run(j) = e {
                *jobs.entry(format!("{j:?}")).or_default() += 1;
            }
        }
        // Slow tick about every 500 ticks, citizen data every 60 (some ticks are taken by others).
        assert_eq!(jobs["Slow"], 2);
        assert!((14..=17).contains(&jobs["CitizenData"]), "{jobs:?}");
        assert!(
            c.events
                .iter()
                .any(|e| matches!(e, ColonyEvent::Settler { .. }))
        );
        assert!(!c.population.citizens.is_empty());
    }

    #[test]
    fn day_and_night() {
        let (mut c, mut w, names, mut rand) = setup();
        let _reg = BuildingRegistry::minecolonies();
        for _ in 0..50 {
            c.tick(&mut w, &content(&names), &mut rand);
        }
        c.add_event_description(EventDescription::citizen(
            crate::chronicle::EventKind::CitizenBorn,
            [0; 3],
            "Baby",
        ));
        w.time = 13000;
        for _ in 0..50 {
            c.tick(&mut w, &content(&names), &mut rand);
        }
        assert!(!c.is_day);
        assert!(
            c.events
                .contains(&ColonyEvent::NightFall { players_near: true })
        );
        assert!(c.events.contains(&ColonyEvent::News(News {
            entries: vec![("com.minecolonies.core.event.summary.citizen.born".into(), 1)]
        })));
        w.time = 24100;
        for _ in 0..50 {
            c.tick(&mut w, &content(&names), &mut rand);
        }
        assert!(c.is_day);
        assert_eq!(c.day, 1);
        assert!(c.events.contains(&ColonyEvent::Dawn { day: 1 }));
        assert!(is_day_time(12600) && !is_day_time(12601) && is_day_time(-1000));
    }

    #[test]
    fn players_decide_the_state() {
        let (mut c, mut w, names, mut rand) = setup();
        let _reg = BuildingRegistry::minecolonies();
        w.near = 0;
        c.tick(&mut w, &content(&names), &mut rand);
        assert_eq!(c.state(), ColonyState::Unloaded);
        w.important = 0;
        for _ in 0..UPDATE_STATE_INTERVAL {
            c.tick(&mut w, &content(&names), &mut rand);
        }
        assert_eq!(c.state(), ColonyState::Inactive);
    }

    #[test]
    fn offline_time_and_child_time() {
        let (mut c, w, names, mut rand) = setup();
        let _reg = BuildingRegistry::minecolonies();
        c.last_online_time = w.now - 2 * ONE_HOUR_IN_MILLIS;
        c.slow_tick(&w, &content(&names), &mut rand);
        assert!(
            c.events
                .contains(&ColonyEvent::OfflineTime { seconds: 7200 })
        );
        assert_eq!(c.last_online_time, w.now);
        c.population.child_time = 100;
        assert!(!c.use_child_time(200));
        assert!(c.use_child_time(60));
        assert_eq!(c.population.child_time, 40);
    }

    #[test]
    fn research_in_the_colony() {
        let (mut c, w, names, mut rand) = setup();
        let ct = content(&names);
        assert_eq!(c.citizen_cap(&ct), Some(0.0));
        // Without a university nothing autostarts.
        c.check_autostart_research(&ct);
        assert!(!c.research.is_complete("minecolonies:civil/cap"));
        let reg = ct.buildings;
        let uni = [40, 64, 0];
        let b = c
            .buildings
            .add(reg, UNIVERSITY, uni, "P", "x/university1.blueprint")
            .unwrap();
        b.level = 1;
        b.assigned.insert(RESEARCHER_MODULE.into(), vec![1]);
        // The autostart research is costless and instant: it finishes at once.
        c.check_autostart_research(&ct);
        assert!(c.research.is_complete("minecolonies:civil/cap"));
        assert_eq!(c.citizen_cap(&ct), Some(50.0));
        // A researcher in the university advances the slow one on every colony tick.
        c.research
            .start_free(ct.research, "minecolonies:civil/slow");
        let mut done = false;
        for _ in 0..200 {
            c.slow_tick(&w, &ct, &mut rand);
            if c.research.is_complete("minecolonies:civil/slow") {
                done = true;
                break;
            }
        }
        assert!(done);
        assert!(
            c.events
                .contains(&ColonyEvent::Research(ResearchEvent::Finished(
                    "minecolonies:civil/slow".into()
                )))
        );
        // Saved and loaded with the colony; the effect comes back.
        c.quests.reputation = 2.5;
        c.quests.finished.insert("minecolonies:tutorial".into(), 1);
        c.population.citizens.clear();
        let saved = c.to_json();
        assert_eq!(
            saved["research"]["researchTree"].as_array().unwrap().len(),
            2
        );
        let l = Colony::from_json(
            &saved,
            &ct,
            &Diseases::default(),
            &mut rand,
            &mut |_, _| String::new(),
            &|_| None,
        )
        .unwrap();
        assert!(l.research.is_complete("minecolonies:civil/slow"));
        assert_eq!(l.citizen_cap(&ct), Some(50.0));
        assert_eq!(l.quests.reputation, 2.5);
        assert_eq!(l.quests.finished.get("minecolonies:tutorial"), Some(&1));
    }

    #[test]
    fn save_and_load() {
        let (mut c, mut w, names, mut rand) = setup();
        let reg = BuildingRegistry::minecolonies();
        c.buildings
            .add(
                reg,
                "minecolonies:townhall",
                [0, 64, 0],
                "P",
                "x/townhall1.blueprint",
            )
            .unwrap()
            .level = 1;
        for _ in 0..2000 {
            c.tick(&mut w, &content(&names), &mut rand);
        }
        c.add_waypoint([3, 64, 3], json!({"Name": "minecolonies:blockwaypoint"}));
        c.add_free_block("minecraft:dirt");
        c.add_free_position([9, 9, 9]);
        c.day = 12;
        c.extra
            .insert("raidManager".into(), json!({"raidHistory": []}));
        c.permissions
            .set_owner("11111111-1111-4111-8111-111111111111", "Alice");
        c.stats.increment("trees_cut", 12);
        c.raids.nights_since_last_raid = 5;
        c.add_event_description(EventDescription::building(
            crate::chronicle::EventKind::BuildingUpgraded,
            [1, 2, 3],
            "Bakery",
            2,
        ));
        let saved = c.to_json();
        assert_eq!(saved["owner"], "Alice");
        assert_eq!(
            saved["event_desc_manager"]["event_descs_list"][0]["day"],
            12
        );
        assert_eq!(saved["colonyday"], 12);
        let diseases = Diseases::default();
        let mut loaded = Colony::from_json(
            &saved,
            &content(&names),
            &diseases,
            &mut rand,
            &mut |r, f| names.generate(r, f, &|_| false),
            &|_| None,
        )
        .unwrap();
        assert_eq!(
            loaded.population.citizens.len(),
            c.population.citizens.len()
        );
        assert_eq!(loaded.buildings, c.buildings);
        assert_eq!(loaded.waypoints, c.waypoints);
        assert_eq!(loaded.free_positions, c.free_positions);
        assert_eq!(loaded.extra["raidManager"], json!({"raidHistory": []}));
        assert_eq!(loaded.permissions.owner_name, "Alice");
        assert_eq!(loaded.stats.stats, c.stats.stats);
        assert_eq!(loaded.chronicle, c.chronicle);
        assert_eq!(loaded.raids.nights_since_last_raid, 5);
        assert_eq!(saved["nightsRaid"], 5);
        assert!(!loaded.extra.contains_key("owners"));
        assert_eq!(loaded.to_json(), saved);
        // Old saves name a style.
        let mut old = saved.clone();
        old["style"] = json!("Shire");
        let l = Colony::from_json(
            &old,
            &content(&names),
            &diseases,
            &mut rand,
            &mut |_, _| String::new(),
            &|_| None,
        )
        .unwrap();
        assert_eq!(l.pack, "Shire");
    }
}
