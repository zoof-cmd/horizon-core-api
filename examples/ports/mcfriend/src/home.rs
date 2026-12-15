//! Game-independent confirmation and night tracking from home/HomeMemory.java.
//! TODO(group home): compute candidates with HomeGuess and connect
//! bed/sleep behavior to marked cats.
use mod_api::{Compound, Host, ServerHost, Tag};

/// The ordinal and thresholds are HomeGuess.Ступень's save/display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeStage {
    Building,
    Shelter,
    AlmostHome,
    Home,
}

impl HomeStage {
    const ALL: [Self; 4] = [Self::Building, Self::Shelter, Self::AlmostHome, Self::Home];
    const THRESHOLDS: [f64; 4] = [0.0, 0.2, 0.5, 0.8];

    pub fn from_probability(probability: f64) -> Self {
        let mut result = Self::Building;
        for (stage, threshold) in Self::ALL.into_iter().zip(Self::THRESHOLDS) {
            if probability >= threshold {
                result = stage;
            }
        }
        result
    }

    /// The existing stage uses HomeGuess's 0.05 hysteresis in both directions.
    pub fn update(probability: f64, previous: Option<Self>) -> Self {
        let Some(previous) = previous else {
            return Self::from_probability(probability);
        };
        let mut index = Self::ALL
            .iter()
            .position(|stage| *stage == previous)
            .unwrap_or(0);
        while index + 1 < Self::ALL.len() && probability >= Self::THRESHOLDS[index + 1] + 0.05 {
            index += 1;
        }
        while index > 0 && probability < Self::THRESHOLDS[index] - 0.05 {
            index -= 1;
        }
        Self::ALL[index]
    }
}

/// Feature bits and material proportions have the order of HomeGuess.Улика
/// and HomeGuess.Материал respectively. This is scoring only: live evidence
/// collection and zone detection must precede any home assignment.
#[derive(Clone, Copy, Debug, Default)]
pub struct HomeFeatures {
    pub clues: u32,
    pub materials: [f32; 4],
    pub natural: f32,
    pub inhabited: f32,
}

impl HomeFeatures {
    pub fn probability(self) -> f64 {
        const CLUE_WEIGHTS: [f64; 15] = [
            0.0, 0.69, 0.62, 0.45, 0.52, 1.0, 0.79, 0.06, 0.515, 0.515, 0.26, 0.72, -0.31, -0.83,
            1.5,
        ];
        const MATERIAL_WEIGHTS: [f64; 4] = [-0.74, -0.08, 0.0, 0.53];
        let mut sum = -2.74;
        for (index, weight) in CLUE_WEIGHTS.into_iter().enumerate() {
            if self.clues & (1 << index) != 0 {
                sum += weight;
            }
        }
        for (weight, share) in MATERIAL_WEIGHTS.into_iter().zip(self.materials) {
            sum += weight * f64::from(share);
        }
        sum += -0.33 * f64::from(self.natural);
        sum += 1.2 * f64::from(self.inhabited);
        1.0 / (1.0 + (-sum).exp())
    }
}

/// BoryaBed.save/load fields for the remembered bed. Other fields, including
/// a bed being carried, remain untouched in the entity's compound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BedMemory {
    pub head: Option<[i32; 3]>,
    pub assigned: bool,
}

/// Persistent substitute for the sleeping position unavailable to cat bodies.
/// TODO(Fork): `host/living.rs::living_start_sleeping` refuses ordinary mobs;
/// the future task must coordinate this with the cat's Sitting NBT.
/// A missing position means awake; this prevents a sleeping flag without a bed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SleepState {
    pub sleeping_pos: Option<[i32; 3]>,
}

impl SleepState {
    pub fn load(nbt: &Compound) -> Self {
        Self {
            sleeping_pos: match nbt.get(&"hcaSleepingPos".into()) {
                Some(Tag::Long(pos)) => Some(crate::state::unpack(*pos)),
                _ => None,
            },
        }
    }

    pub fn save(&self, nbt: &mut Compound) {
        if let Some(pos) = self.sleeping_pos {
            nbt.insert("hcaSleepingPos".into(), Tag::Long(crate::state::pack(pos)));
        } else {
            nbt.remove(&"hcaSleepingPos".into());
        }
    }

    pub fn sleeping(&self) -> bool {
        self.sleeping_pos.is_some()
    }
}

impl BedMemory {
    pub fn load(nbt: &Compound) -> Self {
        let Some(Tag::Compound(bed)) = nbt.get(&"Кровать".into()) else {
            return Self::default();
        };
        let head = match bed.get(&"где".into()) {
            Some(Tag::Long(pos)) => Some(crate::state::unpack(*pos)),
            _ => None,
        };
        Self {
            head,
            assigned: matches!(bed.get(&"назначена".into()), Some(Tag::Byte(v)) if *v != 0),
        }
    }

    pub fn save(&self, nbt: &mut Compound) {
        let mut bed = match nbt.get(&"Кровать".into()) {
            Some(Tag::Compound(bed)) => bed.clone(),
            _ => Compound::new(),
        };
        if let Some(head) = self.head {
            bed.insert("где".into(), Tag::Long(crate::state::pack(head)));
            bed.insert("назначена".into(), Tag::Byte(i8::from(self.assigned)));
        } else {
            bed.remove(&"где".into());
            bed.remove(&"назначена".into());
        }
        if bed.is_empty() {
            nbt.remove(&"Кровать".into());
        } else {
            nbt.insert("Кровать".into(), Tag::Compound(bed));
        }
    }
}

fn night(day_time: i64) -> bool {
    (12542..23460).contains(&day_time.rem_euclid(24000))
}

/// Resolve either half of a loaded bed to its head, without treating a broken
/// or unloaded other half as a valid bed.
pub(crate) fn bed_head(
    host: &dyn Host,
    level: mod_api::LevelRef,
    pos: [i32; 3],
) -> Option<[i32; 3]> {
    if !level.is_loaded(host, pos) {
        return None;
    }
    let value = host.block_state_string(level.block_state(host, pos)?)?;
    let (name, props) = value.split_once('[')?;
    if host.block_in_tag(host.block_key(name)?, "minecraft:beds") != Some(true) {
        return None;
    }
    let props: Vec<_> = props.trim_end_matches(']').split(',').collect();
    if props.contains(&"part=head") {
        return Some(pos);
    }
    if !props.contains(&"part=foot") {
        return None;
    }
    let [dx, dz] = if props.contains(&"facing=north") {
        [0, -1]
    } else if props.contains(&"facing=south") {
        [0, 1]
    } else if props.contains(&"facing=west") {
        [-1, 0]
    } else if props.contains(&"facing=east") {
        [1, 0]
    } else {
        return None;
    };
    let head = [pos[0].checked_add(dx)?, pos[1], pos[2].checked_add(dz)?];
    if !level.is_loaded(host, head) {
        return None;
    }
    let other = host.block_state_string(level.block_state(host, head)?)?;
    let (other_name, other_props) = other.split_once('[')?;
    if other_name != name
        || !other_props
            .trim_end_matches(']')
            .split(',')
            .any(|p| p == "part=head")
    {
        return None;
    }
    Some(head)
}

/// None means that the block could not be read, not that the bed vanished.
pub(crate) fn bed_available(
    host: &dyn Host,
    level: mod_api::LevelRef,
    pos: [i32; 3],
) -> Option<bool> {
    if !level.is_loaded(host, pos) {
        return None;
    }
    let state = level.block_state(host, pos)?;
    let value = host.block_state_string(state)?;
    let (name, properties) = value.split_once('[').unwrap_or((&value, ""));
    let key = host.block_key(name)?;
    if !host.block_in_tag(key, "minecraft:beds")? {
        return Some(false);
    }
    if properties.is_empty() {
        return None;
    }
    Some(
        properties
            .trim_end_matches(']')
            .split(',')
            .any(|p| p == "part=head")
            && !properties
                .trim_end_matches(']')
                .split(',')
                .any(|p| p == "occupied=true"),
    )
}

pub(crate) fn sleep_busy(host: &dyn Host, entity: mod_api::EntityRef) -> bool {
    if crate::borya::sleep_state(host, entity).is_some_and(|state| state.sleeping()) {
        return true;
    }
    let Some(bed) = crate::borya::bed_memory(host, entity).and_then(|bed| bed.head) else {
        return false;
    };
    let Some(level) = entity.level(host) else {
        return false;
    };
    if let (Some(until), Some(now)) = (
        crate::borya::sleep_yield_until(host, entity),
        level.game_time(host),
    ) {
        if now < until {
            return false;
        }
    }
    level.day_time(host).is_some_and(night) && bed_available(host, level, bed) == Some(true)
}

fn set_sitting(host: &mut dyn ServerHost, entity: mod_api::EntityRef, sitting: bool) -> bool {
    let current = entity
        .nbt(host)
        .and_then(|tag| tag.get(&"Sitting".into()).cloned());
    if matches!(current, Some(Tag::Byte(value)) if (value != 0) == sitting) {
        return true;
    }
    let mut change = Compound::new();
    change.insert("Sitting".into(), Tag::Byte(i8::from(sitting)));
    // merge_nbt returns false if the value was already set, so read it back.
    let _ = entity.merge_nbt(host, change);
    matches!(entity.nbt(host).and_then(|tag| tag.get(&"Sitting".into()).cloned()),
        Some(Tag::Byte(value)) if (value != 0) == sitting)
}

pub(crate) fn yield_bed(host: &mut dyn ServerHost, entity: mod_api::EntityRef) -> bool {
    let Some(now) = entity.level(host).and_then(|level| level.game_time(host)) else {
        return false;
    };
    if !set_sitting(host, entity, false) {
        return false;
    }
    if let Err(error) = crate::borya::remember_sleep_yield(host, entity, now.saturating_add(200)) {
        let _ = set_sitting(host, entity, true);
        eprintln!("mcfriend: bed yield save: {error}");
        return false;
    }
    true
}

/// Tick only a marked Borya. Do not infer a bed when the saved one is absent.
pub(crate) fn sleep_tick(host: &mut dyn ServerHost, entity: mod_api::EntityRef) -> bool {
    let Some(level) = entity.level(host) else {
        return false;
    };
    let Some(day_time) = level.day_time(host) else {
        return false;
    };
    let Some(state) = crate::borya::sleep_state(host, entity) else {
        return false;
    };
    if !state.sleeping() {
        if let (Some(until), Some(now)) = (
            crate::borya::sleep_yield_until(host, entity),
            level.game_time(host),
        ) {
            if now < until {
                return false;
            }
        }
    }
    let bed = crate::borya::bed_memory(host, entity).and_then(|bed| bed.head);
    let available = bed.and_then(|pos| bed_available(host, level, pos));
    if state.sleeping()
        && (!night(day_time) || bed != state.sleeping_pos || available == Some(false))
    {
        if set_sitting(host, entity, false) {
            if let Err(error) = crate::borya::set_sleep_state(host, entity, SleepState::default()) {
                eprintln!("mcfriend: wake save: {error}");
            }
        }
        return true;
    }
    if state.sleeping() {
        // Restore the vanilla posture after loading a saved sleeper.
        let _ = set_sitting(host, entity, true);
        return true;
    }
    if !night(day_time) || available != Some(true) {
        return false;
    }
    let Some(bed) = bed else { return false };
    let Some(pos) = entity.position(host) else {
        return true;
    };
    let Some(mob) = host.mob(entity) else {
        return true;
    };
    let target = [
        bed[0] as f64 + 0.5,
        bed[1] as f64 + 0.5625,
        bed[2] as f64 + 0.5,
    ];
    let distance = (0..3).map(|i| (pos[i] - target[i]).powi(2)).sum::<f64>();
    if distance > 2.25 {
        let _ = mob.move_to(host, target, 1.0);
        return true;
    }
    let _ = mob.stop(host);
    if !entity.teleport_to(host, target, None) {
        return true;
    }
    // TODO(Fork): living_start_sleeping refuses cat bodies; sitting is a visual substitute.
    if set_sitting(host, entity, true) {
        if let Err(error) = crate::borya::set_sleep_state(
            host,
            entity,
            SleepState {
                sleeping_pos: Some(bed),
            },
        ) {
            let _ = set_sitting(host, entity, false);
            eprintln!("mcfriend: sleep save: {error}");
        }
    }
    true
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Home {
    pub x: f64,
    pub z: f64,
    pub stage: String,
    pub low: i32,
    pub high: i32,
    pub corners_x: Vec<f32>,
    pub corners_z: Vec<f32>,
    pub probability: f64,
    pub sleeping: bool,
    pub since: i64,
    pub owner: Option<u128>,
}
impl Home {
    pub fn contains_bed(&self, pos: [i32; 3]) -> bool {
        if pos[1] < self.low.saturating_sub(1)
            || pos[1] > self.high
            || self.corners_x.len() < 3
            || self.corners_x.len() != self.corners_z.len()
        {
            return false;
        }
        let (x, z) = (f64::from(pos[0]) + 0.5, f64::from(pos[2]) + 0.5);
        (0..self.corners_x.len()).all(|i| {
            let j = (i + 1) % self.corners_x.len();
            let (x0, z0) = (f64::from(self.corners_x[i]), f64::from(self.corners_z[i]));
            let (x1, z1) = (f64::from(self.corners_x[j]), f64::from(self.corners_z[j]));
            (x1 - x0) * (z - z0) - (z1 - z0) * (x - x0) >= -1e-9
        })
    }
    pub fn same_place(&self, other: &Self) -> bool {
        (self.x - other.x).hypot(self.z - other.z) <= 3.0
    }
    fn same(&self, other: &Self) -> bool {
        self.same_place(other) && self.stage == other.stage
    }
}

#[derive(Clone, Debug, Default)]
pub struct HomeMemory {
    pub home: Option<Home>,
    pub pending: Option<Home>,
    pub nights: i32,
    pub other_x: f64,
    pub other_z: f64,
    pub day: Option<i64>,
}
impl HomeMemory {
    pub fn save(&self, tag: &mut Compound) {
        tag.insert("ДомНочей".into(), Tag::Int(self.nights));
        tag.insert("ДомДругойX".into(), Tag::Double(self.other_x.to_bits()));
        tag.insert("ДомДругойZ".into(), Tag::Double(self.other_z.to_bits()));
        tag.insert("ДомДень".into(), Tag::Long(self.day.unwrap_or(-1)));
        if let Some(home) = &self.home {
            let mut data = Compound::new();
            data.insert("x".into(), Tag::Double(home.x.to_bits()));
            data.insert("z".into(), Tag::Double(home.z.to_bits()));
            data.insert("низ".into(), Tag::Int(home.low));
            data.insert("верх".into(), Tag::Int(home.high));
            data.insert(
                "углыX".into(),
                Tag::IntArray(home.corners_x.iter().map(|v| v.to_bits() as i32).collect()),
            );
            data.insert(
                "углыZ".into(),
                Tag::IntArray(home.corners_z.iter().map(|v| v.to_bits() as i32).collect()),
            );
            data.insert("ступень".into(), Tag::String(home.stage.as_str().into()));
            data.insert(
                "вероятность".into(),
                Tag::Double(home.probability.to_bits()),
            );
            data.insert("ночует".into(), Tag::Byte(i8::from(home.sleeping)));
            data.insert("с".into(), Tag::Long(home.since));
            if let Some(owner) = home.owner {
                data.insert(
                    "чей".into(),
                    Tag::IntArray([96, 64, 32, 0].map(|s| (owner >> s) as i32).to_vec()),
                );
            }
            tag.insert("Дом".into(), Tag::Compound(data));
        } else {
            tag.remove(&"Дом".into());
        }
    }

    pub fn load(tag: &Compound) -> Self {
        fn double(tag: &Compound, key: &str) -> f64 {
            match tag.get(&key.into()) {
                Some(Tag::Double(v)) => f64::from_bits(*v),
                _ => 0.0,
            }
        }
        fn int(tag: &Compound, key: &str) -> i32 {
            match tag.get(&key.into()) {
                Some(Tag::Int(v)) => *v,
                _ => 0,
            }
        }
        fn long(tag: &Compound, key: &str, default: i64) -> i64 {
            match tag.get(&key.into()) {
                Some(Tag::Long(v)) => *v,
                _ => default,
            }
        }
        fn corners(tag: &Compound, key: &str) -> Vec<f32> {
            match tag.get(&key.into()) {
                Some(Tag::IntArray(values)) => {
                    values.iter().map(|v| f32::from_bits(*v as u32)).collect()
                }
                _ => Vec::new(),
            }
        }
        let home = match tag.get(&"Дом".into()) {
            Some(Tag::Compound(data)) => {
                let stage = match data.get(&"ступень".into()) {
                    Some(Tag::String(s)) => s.to_string().unwrap_or_default(),
                    _ => String::new(),
                };
                let owner = match data.get(&"чей".into()) {
                    Some(Tag::IntArray(id)) if id.len() == 4 => Some(
                        id.iter()
                            .fold(0u128, |value, part| (value << 32) | *part as u32 as u128),
                    ),
                    _ => None,
                };
                Some(Home {
                    x: double(data, "x"),
                    z: double(data, "z"),
                    stage: if ["ПОСТРОЙКА", "ВРЕМЯНКА", "ПОЧТИ_ДОМ", "ДОМ"]
                        .contains(&stage.as_str())
                    {
                        stage
                    } else {
                        "ПОСТРОЙКА".into()
                    },
                    low: int(data, "низ"),
                    high: int(data, "верх"),
                    corners_x: corners(data, "углыX"),
                    corners_z: corners(data, "углыZ"),
                    probability: double(data, "вероятность"),
                    sleeping: matches!(data.get(&"ночует".into()), Some(Tag::Byte(v)) if *v != 0),
                    since: long(data, "с", 0),
                    owner,
                })
            }
            _ => None,
        };
        let day = long(tag, "ДомДень", -1);
        Self {
            home,
            pending: None,
            nights: int(tag, "ДомНочей"),
            other_x: double(tag, "ДомДругойX"),
            other_z: double(tag, "ДомДругойZ"),
            day: (day >= 0).then_some(day),
        }
    }
    pub fn assign(&mut self, home: Home) {
        self.home = Some(home);
        self.pending = None;
    }
    pub fn forget(&mut self) {
        self.home = None;
        self.pending = None;
        self.nights = 0;
    }
    /// Returns the old and new home only when a proposal is confirmed.
    pub fn observe(&mut self, proposed: Option<Home>) -> Option<(Option<Home>, Option<Home>)> {
        let same = |a: &Option<Home>, b: &Option<Home>| match (a, b) {
            (Some(a), Some(b)) => a.same(b),
            (None, None) => true,
            _ => false,
        };
        if same(&proposed, &self.home) {
            self.home = proposed;
            self.pending = None;
            return None;
        }
        if self.pending.is_some() && same(&proposed, &self.pending) {
            let old = self.home.take();
            if let (Some(old), Some(new)) = (&old, &proposed) {
                if !old.same_place(new) {
                    self.nights = 0;
                }
            }
            self.home = proposed.clone();
            self.pending = None;
            return Some((old, proposed));
        }
        self.pending = proposed;
        None
    }
    /// `other` is the qualifying slept-at candidate chosen by HomeGuess.
    pub fn day_changed(&mut self, day: i64, other: Option<(f64, f64)>) {
        let Some(previous) = self.day else {
            self.day = Some(day);
            return;
        };
        if day < previous {
            self.day = Some(day);
            return;
        }
        if day == previous {
            return;
        }
        let candidate = if self.home.is_some() && day - previous == 1 {
            other
        } else {
            None
        };
        if let Some((x, z)) = candidate {
            self.nights = if self.nights > 0 && (x - self.other_x).hypot(z - self.other_z) <= 9.0 {
                self.nights + 1
            } else {
                1
            };
            self.other_x = x;
            self.other_z = z;
        } else {
            self.nights = 0;
        }
        self.day = Some(day);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn home_guess_scoring_matches_original_weights() {
        let features = HomeFeatures {
            clues: (1 << 1) | (1 << 2) | (1 << 5) | (1 << 14),
            materials: [0.0, 0.0, 0.0, 1.0],
            natural: 0.25,
            inhabited: 0.5,
        };
        let logit: f64 = -2.74 + 0.69 + 0.62 + 1.0 + 1.5 + 0.53 - 0.33 * 0.25 + 1.2 * 0.5;
        assert!((features.probability() - 1.0 / (1.0 + (-logit).exp())).abs() < 1e-12);
    }
    #[test]
    fn home_guess_stage_hysteresis_matches_original() {
        assert_eq!(HomeStage::from_probability(0.8), HomeStage::Home);
        assert_eq!(
            HomeStage::update(0.82, Some(HomeStage::AlmostHome)),
            HomeStage::AlmostHome
        );
        assert_eq!(
            HomeStage::update(0.86, Some(HomeStage::AlmostHome)),
            HomeStage::Home
        );
        assert_eq!(
            HomeStage::update(0.76, Some(HomeStage::Home)),
            HomeStage::Home
        );
        assert_eq!(
            HomeStage::update(0.74, Some(HomeStage::Home)),
            HomeStage::AlmostHome
        );
    }
    #[test]
    fn home_contains_bed_checks_polygon_and_height() {
        let home = Home {
            low: 64,
            high: 70,
            corners_x: vec![0.0, 4.0, 4.0, 0.0],
            corners_z: vec![0.0, 0.0, 4.0, 4.0],
            ..Home::default()
        };
        assert!(home.contains_bed([1, 64, 1]));
        assert!(home.contains_bed([1, 63, 1]));
        assert!(!home.contains_bed([1, 62, 1]));
        assert!(!home.contains_bed([4, 64, 1]));
    }
    #[test]
    fn nighttime_wraps_across_days() {
        assert!(!night(12541));
        assert!(night(13000));
        assert!(night(24000 + 13000));
        assert!(!night(23460));
        assert!(!night(1000));
    }
    #[test]
    fn sleep_state_round_trips_and_waking_clears_position() {
        let mut nbt = Compound::new();
        let asleep = SleepState {
            sleeping_pos: Some([-23, 72, 41]),
        };
        asleep.save(&mut nbt);
        assert!(SleepState::load(&nbt).sleeping());
        assert_eq!(SleepState::load(&nbt), asleep);
        SleepState::default().save(&mut nbt);
        assert!(!SleepState::load(&nbt).sleeping());
        assert_eq!(SleepState::load(&nbt).sleeping_pos, None);
    }
    #[test]
    fn bed_memory_round_trips_and_keeps_carried_bed() {
        let mut nbt = Compound::new();
        let mut bed = Compound::new();
        bed.insert("несу".into(), Tag::String("minecraft:red_bed".into()));
        nbt.insert("Кровать".into(), Tag::Compound(bed));
        let memory = BedMemory {
            head: Some([-17, 75, 24]),
            assigned: true,
        };
        memory.save(&mut nbt);
        assert_eq!(BedMemory::load(&nbt), memory);
        BedMemory::default().save(&mut nbt);
        let Some(Tag::Compound(bed)) = nbt.get(&"Кровать".into()) else {
            panic!("carried bed lost")
        };
        assert!(bed.contains_key(&"несу".into()));
        assert_eq!(BedMemory::load(&nbt), BedMemory::default());
    }
    fn home(x: f64, stage: &str) -> Home {
        Home {
            x,
            z: 0.0,
            stage: stage.into(),
            ..Home::default()
        }
    }
    #[test]
    fn proposal_requires_two_observations() {
        let mut memory = HomeMemory::default();
        assert!(memory.observe(Some(home(2.0, "HOME"))).is_none());
        assert!(memory.home.is_none());
        assert!(memory.observe(Some(home(2.5, "HOME"))).is_some());
        assert_eq!(memory.home.as_ref().unwrap().x, 2.5);
    }
    #[test]
    fn consecutive_other_nights_reset_after_skipped_day() {
        let mut memory = HomeMemory::default();
        memory.assign(home(0.0, "HOME"));
        memory.day_changed(1, None);
        memory.day_changed(2, Some((100.0, 0.0)));
        memory.day_changed(3, Some((105.0, 0.0)));
        assert_eq!(memory.nights, 2);
        memory.day_changed(5, Some((105.0, 0.0)));
        assert_eq!(memory.nights, 0);
    }

    #[test]
    fn home_memory_round_trips_full_geometry_and_owner() {
        let mut memory = HomeMemory::default();
        let mut house = home(12.5, "ПОСТРОЙКА");
        house.low = 40;
        house.high = 70;
        house.corners_x = vec![1.0, 2.5, -3.0];
        house.corners_z = vec![3.0, -1.0, 8.0];
        house.probability = 0.8;
        house.sleeping = true;
        house.since = 900;
        house.owner = Some(0x123456789abcdef);
        memory.assign(house.clone());
        memory.nights = 3;
        memory.other_x = 10.25;
        memory.other_z = -90.5;
        memory.day = Some(8);
        let mut tag = mod_api::Compound::new();
        memory.save(&mut tag);
        let restored = HomeMemory::load(&tag);
        assert_eq!(restored.home, Some(house));
        assert_eq!(
            (
                restored.nights,
                restored.other_x,
                restored.other_z,
                restored.day
            ),
            (3, 10.25, -90.5, Some(8))
        );
        assert!(restored.pending.is_none());
    }
}
