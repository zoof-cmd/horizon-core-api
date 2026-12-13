//! Raids (`RaidManager`, `Horde`, `ShipSize`): how strong the colony is, when the next raid
//! comes, how many raiders it brings and which kind of raid fits the spawn point and the biome.
//!
//! Spawning the raiders, the ships and their paths is the platform's: a raid comes out as
//! [`PlannedRaid`]s. The world is read through [`RaidWorld`].

use minecolonies_data::rand::Rand;
use serde_json::{Map, Value, json};

use crate::buildings::BlockPos;

pub const SPAWN_MODIFIER: f64 = 60.0;
pub const MIN_BUILDING_SPAWN_DIST: i64 = 35;
const LOST_CITIZEN_DIFF_REDUCE_PCT: f64 = 0.15;
const LOST_CITIZEN_DIFF_INCREASE_PCT: f64 = 0.05;
pub const MIN_RAID_DIFFICULTY: i32 = 1;
pub const MAX_RAID_DIFFICULTY: i32 = 14;
const MIN_DIFFICULTY_MODIFIER: f64 = 0.2;
/// Below this colony raid level no raid comes (unless forced with an amount).
pub const MIN_REQUIRED_RAIDLEVEL: i32 = 75;
const INCREASE_PER_PLAYER: f64 = 0.05;
/// Percent chance to pick a raid type regardless of the biome.
const IGNORE_BIOME_CHANCE: u32 = 2;
pub const INITIAL_RAID_DIFFICULTY: i32 = 7;
pub const SMALL_HORDE_SIZE: i32 = 5;
pub const MEDIUM_HORDE_SIZE: i32 = 10;
pub const BIG_HORDE_SIZE: i32 = 20;
pub const DEFAULT_BARBARIAN_DIFFICULTY: i32 = 5;
/// `DrownedPirateRaidEvent.DEPTH_REQ`.
pub const DROWNED_DEPTH_REQ: i32 = 13;
/// `canSpawnShipAt`'s default depth.
pub const SHIP_DEPTH_REQ: i32 = 3;
/// `TICKS_SECOND * 20`: how long a raid that only passes through counts as a raid.
pub const PASS_THROUGH_TICKS: i64 = 20 * 20;
pub const RAID_END: &str = "com.minecolonies.coremod.barbarians.killed";
pub const RAID_END_MERCY: &str = "com.minecolonies.core.barbarians.mercy";
/// The happiness modifier after a raid without losses.
pub const RAID_WITHOUT_DEATH: &str = "raidwithoutdeath";
const ARCHER_BARBARIANS_MULTIPLIER: f64 = 0.30;
const CHIEF_BARBARIANS_MULTIPLIER: f64 = 0.1;

/// The combat part of the server config.
#[derive(Debug, Clone, PartialEq)]
pub struct RaidConfig {
    pub enable_colony_raids: bool,
    /// 0..=10, default 5.
    pub raid_difficulty: i32,
    pub max_raiders: i32,
    pub average_nights_between_raids: i32,
    pub minimum_nights_between_raids: i32,
    pub sky_raiders: bool,
}

impl Default for RaidConfig {
    fn default() -> Self {
        Self {
            enable_colony_raids: true,
            raid_difficulty: DEFAULT_BARBARIAN_DIFFICULTY,
            max_raiders: 80,
            average_nights_between_raids: 14,
            minimum_nights_between_raids: 10,
            sky_raiders: false,
        }
    }
}

/// Raid event type paths (`minecolonies:<path>`).
pub mod raid_type {
    pub const PIRATE: &str = "pirate_raid";
    pub const PIRATE_GROUND: &str = "pirate_ground_raid";
    pub const DROWNED_PIRATE: &str = "drowned_pirate_raid";
    pub const AMAZON: &str = "amazon_raid";
    pub const BARBARIAN: &str = "barbarian_raid";
    pub const EGYPTIAN: &str = "egyptian_raid";
    pub const NORSEMEN: &str = "norsemen_raid";
    pub const NORSEMEN_SHIP: &str = "norsemen_ship_raid";
}

/// Ship blueprint names.
pub mod ship {
    pub const PIRATE: &str = "pirate_ship";
    pub const DROWNED: &str = "sunk_ship";
    pub const NORSEMEN: &str = "norsemen_ship";
}

/// What a raid is told to do (`RaidSettings`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaidSettings {
    /// Raid even when raids are off.
    pub forced: bool,
    /// A raid type path, or any type.
    pub raid_type: Option<String>,
    pub allow_ships: bool,
    /// A fixed number of raiders.
    pub raider_amount: Option<i32>,
    pub location: Option<BlockPos>,
}

impl Default for RaidSettings {
    /// `defaultRaidSettings`.
    fn default() -> Self {
        Self {
            forced: false,
            raid_type: None,
            allow_ships: true,
            raider_amount: None,
            location: None,
        }
    }
}

impl RaidSettings {
    fn is_type(&self, t: &str) -> bool {
        self.raid_type.as_deref() == Some(t)
    }
}

/// `RaidSpawnResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaidSpawnResult {
    Success,
    CannotRaid,
    TooSmall,
    NoSpawnPoint,
}

/// `ShipSize`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShipSize {
    Small,
    Medium,
    Big,
}

impl ShipSize {
    /// `getShipForRaiderAmount`.
    pub fn for_raiders(amount: i32) -> Self {
        if amount <= 5 {
            Self::Small
        } else if amount < 18 {
            Self::Medium
        } else {
            Self::Big
        }
    }
    pub fn raid_level(self) -> i32 {
        match self {
            Self::Small => SMALL_HORDE_SIZE,
            Self::Medium => MEDIUM_HORDE_SIZE,
            Self::Big => BIG_HORDE_SIZE,
        }
    }
    /// Blueprint name prefix (`small_pirate_ship`, …).
    pub fn schematic_prefix(self) -> &'static str {
        match self {
            Self::Small => "small_",
            Self::Medium => "medium_",
            Self::Big => "big_",
        }
    }
    pub fn message_id(self) -> i32 {
        match self {
            Self::Small => 1,
            Self::Medium => 2,
            Self::Big => 3,
        }
    }
    pub fn spawner_count(self) -> i32 {
        match self {
            Self::Small => 1,
            Self::Medium => 4,
            Self::Big => 10,
        }
    }
    /// Raiders per spawner: (normal, archer, boss).
    pub fn per_spawner(self) -> (i32, i32, i32) {
        match self {
            Self::Small => (2, 0, 0),
            Self::Medium => (1, 1, 1),
            Self::Big => (2, 2, 1),
        }
    }
}

/// A land raid's raiders (`Horde`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Horde {
    pub raiders: i32,
    pub archers: i32,
    pub bosses: i32,
    pub size: i32,
    pub initial_size: i32,
}

impl Horde {
    pub fn new(size: i32) -> Self {
        let bosses = 1.max((size as f64 * CHIEF_BARBARIANS_MULTIPLIER) as i32);
        let archers = 1.max((size as f64 * ARCHER_BARBARIANS_MULTIPLIER) as i32);
        let raiders = (size - bosses - archers).max(0);
        Self {
            raiders,
            archers,
            bosses,
            size: archers + raiders + bosses,
            initial_size: size,
        }
    }

    /// `getMessageID`: 1 small … 4 huge.
    pub fn message_id(&self) -> i32 {
        if self.size < SMALL_HORDE_SIZE {
            1
        } else if self.size < MEDIUM_HORDE_SIZE {
            2
        } else if self.size < BIG_HORDE_SIZE {
            3
        } else {
            4
        }
    }

    /// `writeToNbt` (the current size is saved as the initial size, as in Java).
    pub fn to_json(&self) -> Value {
        json!({
            "horde_numberOfRaiders": self.raiders,
            "horde_numberOfArchers": self.archers,
            "horde_numberOfBosses": self.bosses,
            "horde_initSize": self.size,
        })
    }

    /// `loadFromNbt`: a horde of 5 without a saved size.
    pub fn from_json(v: &Value) -> Self {
        let Some(init) = v.get("horde_initSize").and_then(Value::as_i64) else {
            return Self::new(5);
        };
        let i = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0) as i32;
        let mut h = Self::new(init as i32);
        h.raiders = i("horde_numberOfRaiders");
        h.archers = i("horde_numberOfArchers");
        h.bosses = i("horde_numberOfBosses");
        h.size = h.archers + h.raiders + h.bosses;
        h
    }
}

/// The biome tags at the colony center that pick a raid.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RaidBiome {
    pub taiga: bool,
    pub ocean: bool,
    pub jungle: bool,
    pub desert_pyramid: bool,
}

/// One raid event for the platform to start.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedRaid {
    /// The event type path.
    pub raid_type: &'static str,
    pub spawn: BlockPos,
    /// Ship raids: the ship and its rotation (0..3); the event allows twice the raiders.
    pub ship: Option<(ShipSize, i32)>,
    pub max_raider_count: i32,
    /// Land raids.
    pub horde: Option<Horde>,
    /// The spawn path may go under water (drowned pirates).
    pub underwater_path: bool,
}

/// What `raiderEvent` did.
#[derive(Debug, Clone, PartialEq)]
pub struct RaidOutcome {
    pub result: RaidSpawnResult,
    /// Events added before the result was known (Java adds them right away, even when a later
    /// spawn point fails).
    pub raids: Vec<PlannedRaid>,
}

/// One past raid (`RaidHistory`).
#[derive(Debug, Clone, PartialEq)]
pub struct RaidHistory {
    pub lost_citizens: i32,
    pub raider_amount: i32,
    /// Not saved.
    pub dead_raiders: i32,
    pub raid_time: i64,
    pub difficulty: f64,
    /// Raid type ids (`minecolonies:…`) and spawn points.
    pub spawns: Vec<(String, BlockPos)>,
}

impl RaidHistory {
    pub fn new(raider_amount: i32, raid_time: i64) -> Self {
        Self {
            lost_citizens: 0,
            raider_amount,
            dead_raiders: 0,
            raid_time,
            difficulty: 0.0,
            spawns: Vec::new(),
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "lostCitizens": self.lost_citizens,
            "raiderAmount": self.raider_amount,
            "raidTime": self.raid_time,
            "difficulty": self.difficulty,
            "spawnInfo": self.spawns.iter().map(|(t, p)| json!({"raidtype": t, "x": p[0], "y": p[1], "z": p[2]})).collect::<Vec<_>>(),
        })
    }

    pub fn from_json(v: &Value) -> Self {
        let i = |o: &Value, k: &str| o.get(k).and_then(Value::as_i64).unwrap_or(0);
        let mut h = Self::new(i(v, "raiderAmount") as i32, i(v, "raidTime"));
        h.lost_citizens = i(v, "lostCitizens") as i32;
        h.difficulty = v.get("difficulty").and_then(Value::as_f64).unwrap_or(0.0);
        h.spawns = v
            .get("spawnInfo")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|s| {
                let t = s.get("raidtype").and_then(Value::as_str).unwrap_or("");
                // `new ResourceLocation` puts a bare path in `minecraft:`.
                let t = if t.contains(':') {
                    t.to_owned()
                } else {
                    format!("minecraft:{t}")
                };
                (t, [i(s, "x") as i32, i(s, "y") as i32, i(s, "z") as i32])
            })
            .collect();
        h
    }
}

/// What a raid needs from the world.
pub trait RaidWorld {
    fn game_time(&self) -> i64;
    fn peaceful(&self) -> bool;
    /// `Difficulty.getId`: 0 peaceful … 3 hard.
    fn difficulty(&self) -> i32;
    /// Players who get the colony's important messages (owners and officers online).
    fn important_players(&self) -> usize;
    /// Non-spectator players who get the colony's messages.
    fn message_players(&self) -> usize;
    /// Some raid event of the colony is active (`isRaidActive`).
    fn raid_active(&self) -> bool;
    /// `calculateSpawnLocation` (see [`spawn_target`] and [`find_spawn_point_in_directions`]).
    fn spawn_location(&mut self, rand: &mut dyn Rand) -> Option<BlockPos>;
    fn within_border(&self, pos: BlockPos) -> bool;
    fn is_air(&self, pos: BlockPos) -> bool;
    fn is_water(&self, pos: BlockPos) -> bool;
    fn is_liquid(&self, pos: BlockPos) -> bool;
    /// The biome at the colony center.
    fn biome(&self) -> RaidBiome;
    /// `ShipBasedRaiderUtils.canSpawnShipAt`.
    fn can_spawn_ship(
        &self,
        ship: &str,
        pos: BlockPos,
        amount: i32,
        rotation: i32,
        depth: i32,
    ) -> bool;
}

/// The colony as the raid manager sees it.
#[derive(Debug, Clone, Copy)]
pub struct RaidColony<'a> {
    pub center: BlockPos,
    /// [`colony_raid_level`].
    pub raid_level: i32,
    pub max_citizens: i32,
    pub config: &'a RaidConfig,
}

/// What the platform does when the last raid event finished (`onRaidEventFinished`).
#[derive(Debug, Clone, PartialEq)]
pub struct RaidFinished {
    /// Translation key for the managers, with the colony name as argument.
    pub message: String,
    /// The early victory sound (the first raid was small) or the normal one.
    pub victory_early: bool,
    /// Give everyone the `raidwithoutdeath` happiness bonus (2.0 for 3 days).
    pub happiness_bonus: bool,
}

/// `getColonyRaidLevel`. Citizens are (is a child, sum of skill levels); buildings are their
/// levels.
pub fn colony_raid_level(
    citizens: impl IntoIterator<Item = (bool, i32)>,
    building_levels: impl IntoIterator<Item = i32>,
    completed_research: usize,
    current_citizens: usize,
    max_citizens: i32,
) -> i32 {
    let mut levels: i32 = 0;
    for (child, skills) in citizens {
        if !child {
            levels += 5 + skills / 100;
        }
    }
    for l in building_levels {
        if l > 0 {
            levels += 5 + (l * l) / 5;
        }
    }
    levels += completed_research as i32 * 3;
    let factor = (current_citizens as f64 / max_citizens as f64).min(1.0);
    (levels as f64 * factor) as i32
}

/// The kind of building for spawn distances.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnBuildingKind {
    GuardTower,
    Living,
    TownHall,
    Other,
}

/// `isValidSpawnPoint`: far enough (Manhattan distance in x/z) from every built building.
pub fn is_valid_spawn_point(
    buildings: &[(BlockPos, i32, SpawnBuildingKind)],
    spawn: BlockPos,
) -> bool {
    for &(pos, level, kind) in buildings {
        if level == 0 {
            continue;
        }
        let l = level as i64;
        let min = MIN_BUILDING_SPAWN_DIST
            + match kind {
                SpawnBuildingKind::GuardTower => l * 7,
                SpawnBuildingKind::Living => l * 4,
                SpawnBuildingKind::TownHall => l * 8,
                SpawnBuildingKind::Other => l * 2,
            };
        let d = (pos[0] as i64 - spawn[0] as i64).abs() + (pos[2] as i64 - spawn[2] as i64).abs();
        if d < min {
            return false;
        }
    }
    true
}

/// The first part of `calculateSpawnLocation`: the center of the loaded buildings and a point
/// 500 blocks away from it at a random angle (`world.random.nextInt(360)`).
pub fn spawn_target(
    loaded_buildings: &[BlockPos],
    rand: &mut dyn Rand,
) -> Option<(BlockPos, BlockPos)> {
    if loaded_buildings.is_empty() {
        return None;
    }
    let n = loaded_buildings.len() as i32;
    let sum = loaded_buildings.iter().fold([0i32; 3], |s, p| {
        [
            s[0].wrapping_add(p[0]),
            s[1].wrapping_add(p[1]),
            s[2].wrapping_add(p[2]),
        ]
    });
    let center = [sum[0] / n, sum[1] / n, sum[2] / n];
    let degree = (rand.next_int(360) as f64).to_radians();
    let x = (500.0 * degree.cos()).round() as i32;
    let z = (500.0 * degree.sin()).round() as i32;
    Some((center, [center[0] + x, center[1], center[2] + z]))
}

/// `findSpawnPointInDirections`: steps of three chunks from `start` towards `advance` while
/// chunks are loaded, taking valid points outside other colonies.
pub fn find_spawn_point_in_directions(
    start: BlockPos,
    advance: BlockPos,
    loaded: &dyn Fn(BlockPos) -> bool,
    valid: &dyn Fn(BlockPos) -> bool,
    other_colony: &dyn Fn(BlockPos) -> bool,
) -> Option<BlockPos> {
    let mut spawn = start;
    let mut temp = start;
    let x_diff = (start[0] - advance[0]).abs() as f64;
    let z_diff = (start[2] - advance[2]).abs() as f64;
    let x = x_diff * if start[0] < advance[0] { 1.0 } else { -1.0 };
    let z = z_diff * if start[2] < advance[2] { 1.0 } else { -1.0 };
    // `Vec3.normalize` returns zero for tiny vectors.
    let len = (x * x + z * z).sqrt();
    let (rx, rz) = if len < 1.0e-4 {
        (0.0, 0.0)
    } else {
        (x / len * 3.0, z / len * 3.0)
    };
    let mut valid_count = 0;
    for i in 0..10 {
        if !loaded(temp) {
            break;
        }
        temp = [
            temp[0] + (16.0 * rx) as i32,
            temp[1],
            temp[2] + (16.0 * rz) as i32,
        ];
        if !loaded(temp) {
            break;
        }
        if valid(temp) && !other_colony(temp) {
            spawn = temp;
            valid_count += 1;
            if valid_count > 2 || i > 2 {
                return Some(spawn);
            }
        }
    }
    (spawn != start).then_some(spawn)
}

fn above(p: BlockPos) -> BlockPos {
    [p[0], p[1] + 1, p[2]]
}

fn below(p: BlockPos) -> BlockPos {
    [p[0], p[1] - 1, p[2]]
}

/// The colony's raid state.
#[derive(Debug, Clone, PartialEq)]
pub struct RaidManager {
    pub raid_difficulty: i32,
    /// Lowers the difficulty when the raider amount hit the configured maximum.
    pub spawn_count_adjusted_difficulty: f64,
    pub can_have_raider_events: bool,
    pub nights_since_last_raid: i32,
    pub spies_enabled: bool,
    pub last_building: Option<BlockPos>,
    pub building_pos_usage: i32,
    /// A raid comes tonight.
    pub next_raid: Option<RaidSettings>,
    pub histories: Vec<RaidHistory>,
    pub passing_through_raid_time: i64,
    pub extra_days_to_next_raid: i32,
    pub dirty: bool,
}

impl Default for RaidManager {
    fn default() -> Self {
        Self {
            raid_difficulty: INITIAL_RAID_DIFFICULTY,
            spawn_count_adjusted_difficulty: 1.0,
            can_have_raider_events: true,
            nights_since_last_raid: 0,
            spies_enabled: false,
            last_building: None,
            building_pos_usage: 0,
            next_raid: None,
            histories: Vec::new(),
            passing_through_raid_time: 0,
            extra_days_to_next_raid: 0,
            dirty: false,
        }
    }
}

impl RaidManager {
    pub fn will_raid_tonight(&self) -> bool {
        self.next_raid.is_some()
    }

    pub fn set_spies_enabled(&mut self, enabled: bool) {
        if self.spies_enabled != enabled {
            self.dirty = true;
        }
        self.spies_enabled = enabled;
    }

    pub fn last_raid(&self) -> Option<&RaidHistory> {
        self.histories.last()
    }

    pub fn last_spawn_points(&self) -> Vec<BlockPos> {
        self.last_raid()
            .map(|h| h.spawns.iter().map(|(_, p)| *p).collect())
            .unwrap_or_default()
    }

    /// `getLostCitizen`.
    pub fn lost_citizens(&self) -> i32 {
        self.last_raid().map_or(0, |h| h.lost_citizens)
    }

    /// `getRaidDifficultyModifier`.
    pub fn difficulty_modifier(&self, config: &RaidConfig, world_difficulty: i32) -> f64 {
        (self.raid_difficulty as f64 / 10.0 + MIN_DIFFICULTY_MODIFIER)
            * (config.raid_difficulty as f64 / DEFAULT_BARBARIAN_DIFFICULTY as f64)
            * (world_difficulty as f64 / 2.0)
            * self.spawn_count_adjusted_difficulty
    }

    /// `calculateRaiderAmount` (draws one random double).
    pub fn raider_amount(
        &self,
        raid_level: i32,
        players: usize,
        world_difficulty: i32,
        config: &RaidConfig,
        rand: &mut dyn Rand,
    ) -> i32 {
        let v = (raid_level as f64 / SPAWN_MODIFIER)
            * self.difficulty_modifier(config, world_difficulty)
            * (1.0 + players as f64 * INCREASE_PER_PLAYER)
            * (rand.next_double() * 0.3 + 0.85);
        1 + config.max_raiders.min(v as i32)
    }

    /// `isRaided`.
    pub fn is_raided(&self, w: &dyn RaidWorld) -> bool {
        w.game_time() <= self.passing_through_raid_time || w.raid_active()
    }

    /// `setPassThroughRaid`.
    pub fn set_pass_through_raid(&mut self, game_time: i64) {
        self.passing_through_raid_time = game_time + PASS_THROUGH_TICKS;
    }

    /// `canRaid`.
    pub fn can_raid(&self, w: &dyn RaidWorld, config: &RaidConfig) -> bool {
        !w.peaceful()
            && config.enable_colony_raids
            && self.can_have_raider_events
            && w.important_players() > 0
    }

    /// `raidThisNight` (draws a random double after the minimum number of nights).
    fn raid_this_night(&self, config: &RaidConfig, rand: &mut dyn Rand) -> bool {
        if self.nights_since_last_raid
            < config.minimum_nights_between_raids + self.extra_days_to_next_raid
        {
            return false;
        }
        if self.nights_since_last_raid > config.average_nights_between_raids + 2 {
            return true;
        }
        rand.next_double()
            < 1.0
                / (config.average_nights_between_raids - config.minimum_nights_between_raids) as f64
    }

    /// `determineRaidForNextDay`.
    fn determine_raid_for_next_day(
        &mut self,
        w: &dyn RaidWorld,
        config: &RaidConfig,
        rand: &mut dyn Rand,
    ) {
        let raid = self.can_raid(w, config) && self.raid_this_night(config, rand);
        self.next_raid = raid.then(RaidSettings::default);
    }

    /// `onNightFall`: adapts the difficulty to the last raid's losses, counts nights, and
    /// either starts tonight's raid or decides whether one comes tomorrow.
    pub fn on_night_fall(
        &mut self,
        w: &mut dyn RaidWorld,
        colony: RaidColony,
        rand: &mut dyn Rand,
    ) -> Option<RaidOutcome> {
        let config = colony.config;
        if !self.is_raided(w) || self.passing_through_raid_time > 0 {
            if self.nights_since_last_raid == 0
                && let Some(h) = self.histories.last()
            {
                let lost = h.lost_citizens as f64 / colony.max_citizens as f64;
                if lost > LOST_CITIZEN_DIFF_REDUCE_PCT {
                    self.raid_difficulty = MIN_RAID_DIFFICULTY
                        .max(self.raid_difficulty - (lost / LOST_CITIZEN_DIFF_REDUCE_PCT) as i32);
                    self.extra_days_to_next_raid =
                        (config.average_nights_between_raids as f64 * 0.4).ceil() as i32;
                } else if lost < LOST_CITIZEN_DIFF_INCREASE_PCT {
                    self.raid_difficulty = MAX_RAID_DIFFICULTY.min(self.raid_difficulty + 1);
                }
            }
            self.nights_since_last_raid += 1;
        } else {
            self.nights_since_last_raid = 0;
        }
        if let Some(settings) = self.next_raid.clone() {
            let out = self.raider_event(settings, w, colony, rand);
            if matches!(
                out.result,
                RaidSpawnResult::Success | RaidSpawnResult::TooSmall
            ) {
                self.extra_days_to_next_raid = 0;
                self.next_raid = None;
            }
            Some(out)
        } else {
            self.determine_raid_for_next_day(w, config, rand);
            None
        }
    }

    /// `raiderEvent`: works out the raider amount and spawn points and picks the raid for
    /// each point by the blocks there, the biome and chance.
    pub fn raider_event(
        &mut self,
        mut settings: RaidSettings,
        w: &mut dyn RaidWorld,
        colony: RaidColony,
        rand: &mut dyn Rand,
    ) -> RaidOutcome {
        let config = colony.config;
        let done = |result| RaidOutcome {
            result,
            raids: Vec::new(),
        };
        if !settings.forced && !self.can_raid(w, config) {
            return done(RaidSpawnResult::CannotRaid);
        }
        let raid_level = colony.raid_level;
        let mut amount;
        if let Some(a) = settings.raider_amount {
            self.spawn_count_adjusted_difficulty = 1.0;
            amount = a;
        } else {
            amount = self.raider_amount(
                raid_level,
                w.message_players(),
                w.difficulty(),
                config,
                rand,
            );
            if amount <= 0 || raid_level < MIN_REQUIRED_RAIDLEVEL {
                return done(RaidSpawnResult::TooSmall);
            }
            self.spawn_count_adjusted_difficulty = 1.0;
            if amount >= config.max_raiders {
                self.spawn_count_adjusted_difficulty = amount as f64 / config.max_raiders as f64;
            }
        }

        // Java keeps a `HashSet`; insertion order here.
        let mut points: Vec<BlockPos> = Vec::new();
        if let Some(l) = settings.location {
            points.push(l);
        } else {
            let count = 1.max(amount / BIG_HORDE_SIZE);
            let mut retries = 0;
            let mut i = 0;
            while i < count {
                match w.spawn_location(rand) {
                    Some(p) if p != colony.center && w.within_border(p) => {
                        if !points.contains(&p) {
                            points.push(p);
                        }
                    }
                    _ => {
                        if retries < 10 {
                            retries += 1;
                            continue;
                        }
                    }
                }
                i += 1;
            }
        }
        if points.is_empty() {
            return done(RaidSpawnResult::NoSpawnPoint);
        }

        self.histories.push(RaidHistory::new(amount, w.game_time()));
        self.nights_since_last_raid = 0;
        self.next_raid = None;
        amount = (amount as f32 / points.len() as f32).ceil() as i32;

        let mut raids = Vec::new();
        for mut target in points {
            if config.sky_raiders && w.is_air(target) && w.is_air(below(target)) {
                settings.raid_type = Some(raid_type::PIRATE.into());
            } else if (settings.raid_type.is_none() || settings.is_type(raid_type::DROWNED_PIRATE))
                && (w.is_water(above(target)) || rand.next_int(100) <= 20)
                && w.is_water(target)
                && w.is_water(below(target))
            {
                settings.raid_type = Some(raid_type::DROWNED_PIRATE.into());
                for _ in 0..DROWNED_DEPTH_REQ {
                    if !w.is_liquid(above(target)) {
                        break;
                    }
                    target = above(target);
                }
            }

            let rotation = rand.next_int(4) as i32;
            let biome = w.biome();
            let r = rand.next_int(100);
            let any = settings.raid_type.is_none();
            let ship_raid = |kind, underwater| PlannedRaid {
                raid_type: kind,
                spawn: target,
                ship: Some((ShipSize::for_raiders(amount), rotation)),
                max_raider_count: amount * 2,
                horde: None,
                underwater_path: underwater,
            };
            let raid = if settings.allow_ships
                && (any && (biome.taiga || r < IGNORE_BIOME_CHANCE)
                    || settings.is_type(raid_type::NORSEMEN))
                && w.can_spawn_ship(ship::NORSEMEN, target, amount, rotation, SHIP_DEPTH_REQ)
            {
                ship_raid(raid_type::NORSEMEN_SHIP, false)
            } else if settings.allow_ships
                && (any && biome.ocean || settings.is_type(raid_type::DROWNED_PIRATE))
                && w.can_spawn_ship(ship::DROWNED, target, amount, rotation, DROWNED_DEPTH_REQ)
            {
                ship_raid(raid_type::DROWNED_PIRATE, true)
            } else if settings.allow_ships
                && w.can_spawn_ship(ship::PIRATE, target, amount, rotation, SHIP_DEPTH_REQ)
                && (any || settings.is_type(raid_type::PIRATE))
            {
                ship_raid(raid_type::PIRATE, false)
            } else {
                let c = IGNORE_BIOME_CHANCE;
                let kind = if ((biome.desert_pyramid || (r > c && r < c * 2)) && any)
                    || settings.is_type(raid_type::EGYPTIAN)
                {
                    raid_type::EGYPTIAN
                } else if ((biome.jungle || (r > c * 2 && r < c * 3)) && any)
                    || settings.is_type(raid_type::AMAZON)
                {
                    raid_type::AMAZON
                } else if ((biome.taiga || (r > c * 3 && r < c * 4)) && any)
                    || settings.is_type(raid_type::NORSEMEN)
                {
                    raid_type::NORSEMEN
                } else if settings.is_type(raid_type::PIRATE) {
                    raid_type::PIRATE_GROUND
                } else if any {
                    if rand.next_double() > 0.33 {
                        raid_type::BARBARIAN
                    } else {
                        raid_type::NORSEMEN
                    }
                } else if settings.is_type(raid_type::BARBARIAN) {
                    raid_type::BARBARIAN
                } else {
                    self.dirty = true;
                    return RaidOutcome {
                        result: RaidSpawnResult::NoSpawnPoint,
                        raids,
                    };
                };
                PlannedRaid {
                    raid_type: kind,
                    spawn: target,
                    ship: None,
                    max_raider_count: 0,
                    horde: Some(Horde::new(amount)),
                    underwater_path: false,
                }
            };
            let difficulty =
                (self.difficulty_modifier(config, w.difficulty()) * 100.0) as i32 as f64 / 100.0;
            let last = self.histories.last_mut().expect("pushed above");
            last.spawns
                .push((format!("minecolonies:{}", raid.raid_type), target));
            last.difficulty = difficulty;
            raids.push(raid);
        }
        self.dirty = true;
        RaidOutcome {
            result: RaidSpawnResult::Success,
            raids,
        }
    }

    /// `onLostCitizen`: guards count once, others twice. `true` when more than half the colony
    /// is lost and the raid events should end (`EventStatus.DONE`).
    pub fn on_lost_citizen(&mut self, raided: bool, guard: bool, max_citizens: i32) -> bool {
        if !raided {
            return false;
        }
        let Some(h) = self.histories.last_mut() else {
            return false;
        };
        h.lost_citizens += if guard { 1 } else { 2 };
        h.lost_citizens as f64 / max_citizens as f64 > 0.5
    }

    /// `onRaiderDeath`.
    pub fn on_raider_death(&mut self) {
        if let Some(h) = self.histories.last_mut() {
            h.dead_raiders += 1;
        }
    }

    /// `onRaidEventFinished`: once no raid event is still in progress, the end message (mercy
    /// after heavy losses pushes the next raid back), the sound and the happiness bonus.
    pub fn on_raid_event_finished(
        &mut self,
        any_in_progress: bool,
        max_citizens: i32,
        config: &RaidConfig,
        rand: &mut dyn Rand,
    ) -> Option<RaidFinished> {
        if any_in_progress {
            return None;
        }
        let last = self.histories.last()?;
        let message = if last.lost_citizens as f64 / max_citizens as f64 > 0.5 {
            self.extra_days_to_next_raid = config.average_nights_between_raids * 2;
            RAID_END_MERCY.to_owned()
        } else {
            let rng = rand.next_int(3);
            if rng > 0 {
                format!("{RAID_END}{rng}")
            } else {
                RAID_END.to_owned()
            }
        };
        Some(RaidFinished {
            message,
            victory_early: self.histories[0].raider_amount <= SMALL_HORDE_SIZE,
            happiness_bonus: self.lost_citizens() == 0,
        })
    }

    /// `getRandomBuilding`: raiders keep walking to one building for a while, then pick another
    /// (`world.random.nextInt`). Returns the target and, when it changed, the previous target
    /// (the platform sends up to four nearby guards that can help there).
    pub fn random_building(
        &mut self,
        buildings: &[BlockPos],
        center: BlockPos,
        rand: &mut dyn Rand,
    ) -> (BlockPos, Option<BlockPos>) {
        self.building_pos_usage += 1;
        let amount = self.last_raid().map_or(0, |h| h.raider_amount);
        let mut previous = None;
        if self.building_pos_usage > 6.max(amount / 3) || self.last_building.is_none() {
            self.building_pos_usage = 0;
            if buildings.is_empty() {
                self.last_building = Some(center);
            } else {
                let pick = buildings[rand.next_int(buildings.len() as u32) as usize];
                previous = self.last_building;
                self.last_building = Some(pick);
            }
        }
        (self.last_building.unwrap_or(center), previous)
    }

    /// `write`: its keys go straight into the colony's save.
    pub fn write_json(&self, o: &mut Map<String, Value>) {
        o.insert("raidable".into(), json!(self.can_have_raider_events));
        o.insert("nightsRaid".into(), json!(self.nights_since_last_raid));
        o.insert("difficulty".into(), json!(self.raid_difficulty));
        o.insert("delay".into(), json!(self.extra_days_to_next_raid));
        o.insert(
            "raidhistory".into(),
            Value::Array(self.histories.iter().map(RaidHistory::to_json).collect()),
        );
    }

    /// The colony save keys `write_json` writes.
    pub const KEYS: [&'static str; 5] = [
        "raidable",
        "nightsRaid",
        "difficulty",
        "delay",
        "raidhistory",
    ];

    /// `read`. A missing difficulty reads as 0 and is clamped to 1, as in Java.
    pub fn read_json(v: &Value) -> Self {
        let mut m = Self::default();
        let i = |k: &str| v.get(k).and_then(Value::as_i64);
        m.can_have_raider_events = v.get("raidable").and_then(Value::as_bool).unwrap_or(true);
        if let Some(n) = i("nightsRaid") {
            m.nights_since_last_raid = n as i32;
        }
        if let Some(d) = i("delay") {
            m.extra_days_to_next_raid = d as i32;
        }
        m.raid_difficulty =
            (i("difficulty").unwrap_or(0) as i32).clamp(MIN_RAID_DIFFICULTY, MAX_RAID_DIFFICULTY);
        if let Some(h) = v.get("raidhistory").and_then(Value::as_array) {
            m.histories = h.iter().map(RaidHistory::from_json).collect();
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;

    /// A raid world with fixed answers.
    struct W {
        time: i64,
        peaceful: bool,
        important: usize,
        players: usize,
        active: bool,
        spawns: Vec<Option<BlockPos>>,
        water: bool,
        air: bool,
        biome: RaidBiome,
        ships: Vec<&'static str>,
    }

    impl Default for W {
        fn default() -> Self {
            Self {
                time: 1000,
                peaceful: false,
                important: 1,
                players: 1,
                active: false,
                spawns: vec![Some([100, 64, 0])],
                water: false,
                air: false,
                biome: RaidBiome::default(),
                ships: Vec::new(),
            }
        }
    }

    impl RaidWorld for W {
        fn game_time(&self) -> i64 {
            self.time
        }
        fn peaceful(&self) -> bool {
            self.peaceful
        }
        fn difficulty(&self) -> i32 {
            2
        }
        fn important_players(&self) -> usize {
            self.important
        }
        fn message_players(&self) -> usize {
            self.players
        }
        fn raid_active(&self) -> bool {
            self.active
        }
        fn spawn_location(&mut self, _: &mut dyn Rand) -> Option<BlockPos> {
            if self.spawns.len() > 1 {
                self.spawns.remove(0)
            } else {
                self.spawns.first().copied().flatten()
            }
        }
        fn within_border(&self, _: BlockPos) -> bool {
            true
        }
        fn is_air(&self, _: BlockPos) -> bool {
            self.air
        }
        fn is_water(&self, _: BlockPos) -> bool {
            self.water
        }
        fn is_liquid(&self, p: BlockPos) -> bool {
            self.water && p[1] < 70
        }
        fn biome(&self) -> RaidBiome {
            self.biome
        }
        fn can_spawn_ship(&self, ship: &str, _: BlockPos, _: i32, _: i32, _: i32) -> bool {
            self.ships.contains(&ship)
        }
    }

    fn colony(config: &RaidConfig) -> RaidColony<'_> {
        RaidColony {
            center: [0, 64, 0],
            raid_level: 600,
            max_citizens: 20,
            config,
        }
    }

    #[test]
    fn raid_level_and_amount() {
        // Two adults with 250 skill points, a child, a level 3 and an unbuilt building, two
        // research, 3 of 4 citizens housed.
        let lvl = colony_raid_level([(false, 250), (false, 250), (true, 999)], [3, 0], 2, 3, 4);
        assert_eq!(lvl, ((7 + 7 + 5 + 9 / 5 + 6) as f64 * 0.75) as i32);
        let m = RaidManager::default();
        let cfg = RaidConfig::default();
        // (0.7 + 0.2) * 1 * 1 * 1.
        assert!((m.difficulty_modifier(&cfg, 2) - 0.9).abs() < 1e-12);
        let mut r = JavaRandom::new(4);
        let d = JavaRandom::new(4).next_double();
        let expected = 1 + (600.0 / 60.0 * 0.9 * 1.1 * (d * 0.3 + 0.85)) as i32;
        assert_eq!(m.raider_amount(600, 2, 2, &cfg, &mut r), expected);
        // Capped by the config.
        assert_eq!(m.raider_amount(1_000_000, 0, 3, &cfg, &mut r), 81);
    }

    #[test]
    fn nights_between_raids() {
        let cfg = RaidConfig::default();
        let mut w = W::default();
        let mut r = JavaRandom::new(1);
        let mut m = RaidManager::default();
        for _ in 0..10 {
            assert_eq!(m.on_night_fall(&mut w, colony(&cfg), &mut r), None);
            assert!(!m.will_raid_tonight());
        }
        // From the 10th night on, 1 in 4 a night; past 16 nights always.
        let mut nights = 10;
        while !m.will_raid_tonight() {
            m.on_night_fall(&mut w, colony(&cfg), &mut r);
            nights += 1;
            assert!(nights <= 17);
        }
        let out = m.on_night_fall(&mut w, colony(&cfg), &mut r).unwrap();
        assert_eq!(out.result, RaidSpawnResult::Success);
        assert_eq!(m.nights_since_last_raid, 0);
        assert!(!m.will_raid_tonight());
        assert_eq!(m.histories.len(), 1);
        // Without important players there is no raid.
        let mut m = RaidManager {
            nights_since_last_raid: 30,
            ..Default::default()
        };
        w.important = 0;
        m.on_night_fall(&mut w, colony(&cfg), &mut r);
        assert!(!m.will_raid_tonight());
    }

    #[test]
    fn losses_adapt_the_difficulty() {
        let cfg = RaidConfig::default();
        let mut w = W::default();
        let mut r = JavaRandom::new(1);
        let mut m = RaidManager::default();
        m.histories.push(RaidHistory::new(10, 0));
        // Raided: no counting.
        w.active = true;
        assert!(m.on_lost_citizen(true, false, 3));
        assert!(!m.on_lost_citizen(false, false, 3));
        m.on_night_fall(&mut w, colony(&cfg), &mut r);
        assert_eq!(m.nights_since_last_raid, 0);
        assert_eq!(m.raid_difficulty, 7);
        // Next night: 2 of 20 lost (10 %): no change; 0 lost: harder; 8 of 20: easier and later.
        w.active = false;
        m.on_night_fall(&mut w, colony(&cfg), &mut r);
        assert_eq!(m.raid_difficulty, 7);
        m.nights_since_last_raid = 0;
        m.histories[0].lost_citizens = 0;
        m.on_night_fall(&mut w, colony(&cfg), &mut r);
        assert_eq!(m.raid_difficulty, 8);
        m.nights_since_last_raid = 0;
        m.histories[0].lost_citizens = 8;
        m.on_night_fall(&mut w, colony(&cfg), &mut r);
        assert_eq!(m.raid_difficulty, 6);
        assert_eq!(m.extra_days_to_next_raid, 6);
        let fin = m.on_raid_event_finished(false, 20, &cfg, &mut r).unwrap();
        assert!(fin.message.starts_with(RAID_END));
        assert_eq!(m.extra_days_to_next_raid, 6);
        let fin = m.on_raid_event_finished(false, 4, &cfg, &mut r).unwrap();
        assert_eq!(fin.message, RAID_END_MERCY);
        assert_eq!(m.extra_days_to_next_raid, 28);
        assert!(!fin.victory_early && !fin.happiness_bonus);
        assert_eq!(m.on_raid_event_finished(true, 4, &cfg, &mut r), None);
    }

    fn raid(w: &mut W, settings: RaidSettings, seed: i64) -> (RaidManager, RaidOutcome) {
        let cfg = RaidConfig::default();
        let mut m = RaidManager::default();
        let out = m.raider_event(settings, w, colony(&cfg), &mut JavaRandom::new(seed));
        (m, out)
    }

    #[test]
    fn raid_type_by_biome_and_place() {
        // Taiga with a norsemen ship spot: a norsemen ship raid.
        let mut w = W {
            biome: RaidBiome {
                taiga: true,
                ..Default::default()
            },
            ships: vec![ship::NORSEMEN, ship::PIRATE],
            ..Default::default()
        };
        let (m, out) = raid(&mut w, RaidSettings::default(), 1);
        assert_eq!(out.result, RaidSpawnResult::Success);
        assert_eq!(out.raids[0].raid_type, raid_type::NORSEMEN_SHIP);
        assert_eq!(
            out.raids[0].max_raider_count,
            m.histories[0].raider_amount * 2
        );
        assert_eq!(
            m.histories[0].spawns[0].0,
            "minecolonies:norsemen_ship_raid"
        );
        // No ship fits: norsemen on foot in the taiga.
        w.ships.clear();
        let (_, out) = raid(&mut w, RaidSettings::default(), 1);
        assert_eq!(out.raids[0].raid_type, raid_type::NORSEMEN);
        let h = out.raids[0].horde.unwrap();
        assert_eq!(h.size, h.initial_size);
        // Jungle: amazons; desert: egyptians.
        w.biome = RaidBiome {
            jungle: true,
            ..Default::default()
        };
        assert_eq!(
            raid(&mut w, RaidSettings::default(), 1).1.raids[0].raid_type,
            raid_type::AMAZON
        );
        w.biome = RaidBiome {
            desert_pyramid: true,
            ..Default::default()
        };
        assert_eq!(
            raid(&mut w, RaidSettings::default(), 1).1.raids[0].raid_type,
            raid_type::EGYPTIAN
        );
        // Deep water in the ocean: drowned pirates moved up to the surface.
        w.biome = RaidBiome {
            ocean: true,
            ..Default::default()
        };
        w.water = true;
        w.ships = vec![ship::DROWNED];
        w.spawns = vec![Some([100, 60, 0])];
        let (_, out) = raid(&mut w, RaidSettings::default(), 1);
        assert_eq!(out.raids[0].raid_type, raid_type::DROWNED_PIRATE);
        assert_eq!(out.raids[0].spawn, [100, 69, 0]);
        assert!(out.raids[0].underwater_path);
        // Asked for pirates without a ship: pirates on foot.
        w.water = false;
        w.ships.clear();
        let s = RaidSettings {
            raid_type: Some(raid_type::PIRATE.into()),
            ..Default::default()
        };
        assert_eq!(
            raid(&mut w, s, 1).1.raids[0].raid_type,
            raid_type::PIRATE_GROUND
        );
        // An unknown type: no spawn point, but the raid was counted.
        let s = RaidSettings {
            raid_type: Some("dragons".into()),
            ..Default::default()
        };
        let (m, out) = raid(&mut w, s, 1);
        assert_eq!(out.result, RaidSpawnResult::NoSpawnPoint);
        assert_eq!(m.histories.len(), 1);
    }

    #[test]
    fn raid_size_spawns_and_refusals() {
        // Too weak a colony.
        let cfg = RaidConfig::default();
        let mut w = W::default();
        let mut m = RaidManager::default();
        let weak = RaidColony {
            raid_level: 74,
            ..colony(&cfg)
        };
        let out = m.raider_event(
            RaidSettings::default(),
            &mut w,
            weak,
            &mut JavaRandom::new(1),
        );
        assert_eq!(out.result, RaidSpawnResult::TooSmall);
        // Peaceful worlds don't raid unless forced.
        w.peaceful = true;
        assert_eq!(
            raid(&mut w, RaidSettings::default(), 1).1.result,
            RaidSpawnResult::CannotRaid
        );
        // A forced raid of 45 splits over two spawn points, retrying failed spots.
        w.spawns = vec![None, Some([0, 64, 0]), Some([50, 64, 0]), Some([0, 64, 60])];
        let s = RaidSettings {
            forced: true,
            raider_amount: Some(45),
            ..Default::default()
        };
        let (m, out) = raid(&mut w, s, 2);
        assert_eq!(out.result, RaidSpawnResult::Success);
        assert_eq!(m.histories[0].raider_amount, 45);
        assert_eq!(m.last_spawn_points(), vec![[50, 64, 0], [0, 64, 60]]);
        assert_eq!(out.raids[0].horde.unwrap().initial_size, 23);
        // 0.9 * 100 is 89.99…, cut to 89 as in Java.
        assert_eq!(m.histories[0].difficulty, 0.89);
        // Nowhere to spawn.
        w.spawns = vec![None];
        let s = RaidSettings {
            forced: true,
            ..Default::default()
        };
        assert_eq!(raid(&mut w, s, 2).1.result, RaidSpawnResult::NoSpawnPoint);
    }

    #[test]
    fn hordes_ships_and_spawn_points() {
        let h = Horde::new(20);
        assert_eq!((h.bosses, h.archers, h.raiders, h.size), (2, 6, 12, 20));
        assert_eq!(h.message_id(), 4);
        let h = Horde::new(1);
        assert_eq!((h.bosses, h.archers, h.raiders, h.size), (1, 1, 0, 2));
        assert_eq!(Horde::from_json(&h.to_json()).size, 2);
        assert_eq!(Horde::from_json(&json!({})), Horde::new(5));
        assert_eq!(ShipSize::for_raiders(5), ShipSize::Small);
        assert_eq!(ShipSize::for_raiders(17), ShipSize::Medium);
        assert_eq!(ShipSize::for_raiders(18), ShipSize::Big);

        let b = [
            ([0, 64, 0], 2, SpawnBuildingKind::TownHall),
            ([200, 64, 0], 0, SpawnBuildingKind::GuardTower),
        ];
        assert!(!is_valid_spawn_point(&b, [30, 70, 20]));
        assert!(is_valid_spawn_point(&b, [30, 70, 21]));
        assert!(is_valid_spawn_point(&b, [200, 64, 0]));

        // Straight east, all loaded and valid: three steps of 48 blocks.
        let p =
            find_spawn_point_in_directions([0, 64, 0], [500, 64, 0], &|_| true, &|_| true, &|_| {
                false
            });
        assert_eq!(p, Some([144, 64, 0]));
        // Only the first step is loaded and valid.
        let p = find_spawn_point_in_directions(
            [0, 64, 0],
            [500, 64, 0],
            &|p| p[0] <= 48,
            &|_| true,
            &|_| false,
        );
        assert_eq!(p, Some([48, 64, 0]));
        // Nothing valid.
        let p = find_spawn_point_in_directions(
            [0, 64, 0],
            [0, 64, 500],
            &|_| true,
            &|_| false,
            &|_| false,
        );
        assert_eq!(p, None);
        let (c, a) = spawn_target(&[[0, 64, 0], [10, 70, 20]], &mut JavaRandom::new(1)).unwrap();
        assert_eq!(c, [5, 67, 10]);
        let d = ((a[0] - c[0]) as f64).hypot((a[2] - c[2]) as f64);
        assert!((d - 500.0).abs() < 1.0);
        assert_eq!(spawn_target(&[], &mut JavaRandom::new(1)), None);
    }

    #[test]
    fn random_building_and_save() {
        let mut m = RaidManager::default();
        let mut r = JavaRandom::new(5);
        let bs = [[1, 0, 0], [2, 0, 0], [3, 0, 0]];
        let (first, prev) = m.random_building(&bs, [0; 3], &mut r);
        assert!(bs.contains(&first) && prev.is_none());
        for _ in 0..6 {
            assert_eq!(m.random_building(&bs, [0; 3], &mut r), (first, None));
        }
        let (_, prev) = m.random_building(&bs, [0; 3], &mut r);
        assert_eq!(prev, Some(first));

        m.histories.push(RaidHistory {
            lost_citizens: 3,
            raider_amount: 12,
            dead_raiders: 5,
            raid_time: 48000,
            difficulty: 0.9,
            spawns: vec![("minecolonies:barbarian_raid".into(), [1, 2, 3])],
        });
        m.nights_since_last_raid = 4;
        m.extra_days_to_next_raid = 2;
        m.can_have_raider_events = false;
        let mut o = Map::new();
        m.write_json(&mut o);
        let v = Value::Object(o);
        assert_eq!(
            v["raidhistory"][0]["spawnInfo"][0]["raidtype"],
            "minecolonies:barbarian_raid"
        );
        let l = RaidManager::read_json(&v);
        assert_eq!(l.histories[0].dead_raiders, 0);
        assert_eq!(l.histories[0].spawns, m.histories[0].spawns);
        assert_eq!(
            (
                l.nights_since_last_raid,
                l.extra_days_to_next_raid,
                l.can_have_raider_events
            ),
            (4, 2, false)
        );
        // No difficulty saved: clamped up to 1.
        assert_eq!(RaidManager::read_json(&json!({})).raid_difficulty, 1);
    }
}
