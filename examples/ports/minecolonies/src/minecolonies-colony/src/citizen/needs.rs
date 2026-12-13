//! A citizen's bodily needs: saturation and food history (`CitizenFoodHandler`, `FoodUtils`),
//! disease (`CitizenDiseaseHandler`), when to go to bed (`CitizenSleepHandler.shouldGoSleep`)
//! and mourning (`CitizenMournHandler`).

use std::collections::{BTreeSet, VecDeque};

use minecolonies_data::colony::Diseases;
use minecolonies_data::rand::Rand;
use serde_json::{Value, json};

/// `ICitizenData.MAX_SATURATION`.
pub const MAX_SATURATION: f64 = 60.0;
pub const AVERAGE_SATURATION: f64 = 10.0;
/// Below this a citizen looks for food; an injured citizen above it goes to the doctor.
pub const LOW_SATURATION: f64 = 6.0;
/// Foods remembered for diversity and quality.
pub const FOOD_QUEUE_SIZE: usize = 10;
/// Health under which a (non-guard) citizen seeks a doctor.
pub const SEEK_DOCTOR_HEALTH: f64 = 6.0;
/// `CitizenConstants.NIGHT`: day time (ticks) when the night starts.
pub const NIGHT: i64 = 12_600;

/// `FoodUtils.computeSaturationConsumptionFactor`: idle hunger by home level.
pub fn saturation_consumption(home_level: i32) -> f64 {
    match home_level {
        1 => 0.6,
        2 => 0.725,
        3 => 1.0,
        4 => 1.2,
        5 => 1.5,
        _ => 0.3,
    }
}

/// `EntityCitizen.decreaseIdleSaturation`: the periodic hunger (not at night, not asleep).
/// `action_extra` is the extra hunger from work actions since the last call; it adds at most
/// half the base.
pub fn idle_saturation_decrease(
    home_level: i32,
    job_factor: Option<f64>,
    action_extra: f64,
    child: bool,
) -> f64 {
    let mut d = saturation_consumption(home_level) * job_factor.unwrap_or(1.0);
    if action_extra != 0.0 {
        d += (d / 2.0).min(action_extra);
    }
    if child { d / 2.0 } else { d }
}

/// What the game knows about a food item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Food {
    pub nutrition: i32,
    pub saturation_modifier: f64,
    /// A MineColonies dish (`IMinecoloniesFoodItem`): counts as quality food, fills twice.
    pub colony_dish: bool,
    pub crop: bool,
    pub poisonous: bool,
    /// Needs cooking first (`ISCOOKABLE`).
    pub cookable: bool,
}

/// `FoodUtils.canEatLevel` (and the edibility part of `canEat`): from home level 3 on, food
/// needs at least `level + 1` nutrition. The work building's own menu check is the caller's.
pub fn can_eat(food: &Food, home_level: i32) -> bool {
    if food.poisonous || food.cookable || food.crop {
        return false;
    }
    home_level < 3 || food.nutrition > home_level
}

/// `FoodUtils.getFoodValue`: saturation gained.
pub fn food_value(food: &Food, saturation_research: f64) -> f64 {
    let bonus = if food.colony_dish { 2.0 } else { 1.0 };
    f64::from(food.nutrition) * bonus * (1.0 + saturation_research)
}

/// `FoodUtils.getFoodTier` for vanilla food (dishes carry their own tier): 1 for food with
/// nutrition ≥ 12 and saturation modifier ≥ 0.8, else 0.
pub fn vanilla_food_tier(food: &Food) -> i32 {
    i32::from(food.nutrition >= 12 && food.saturation_modifier >= 0.8)
}

/// `CitizenFoodHandler`: the last ten foods eaten.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FoodHistory {
    pub last: VecDeque<String>,
}

/// `CitizenFoodStats`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoodStats {
    /// Distinct foods, at least 1.
    pub diversity: u32,
    /// MineColonies dishes eaten.
    pub quality: u32,
}

impl FoodHistory {
    /// `addLastEaten`. Returns true when the history is full, the moment Java raises the
    /// food diversity and quality interactions.
    pub fn add(&mut self, item: &str) -> bool {
        if self.last.len() == FOOD_QUEUE_SIZE {
            self.last.pop_front();
        }
        self.last.push_back(item.to_owned());
        self.is_full()
    }

    pub fn last_eaten(&self) -> Option<&str> {
        self.last.back().map(String::as_str)
    }

    /// `checkLastEaten`: index of the latest occurrence, oldest first.
    pub fn index_of(&self, item: &str) -> Option<usize> {
        self.last.iter().rposition(|x| x == item)
    }

    pub fn is_full(&self) -> bool {
        self.last.len() >= FOOD_QUEUE_SIZE
    }

    pub fn stats(&self, is_dish: &dyn Fn(&str) -> bool) -> FoodStats {
        let unique: BTreeSet<&str> = self.last.iter().map(String::as_str).collect();
        FoodStats {
            diversity: (unique.len() as u32).max(1),
            quality: self.last.iter().filter(|x| is_dish(x)).count() as u32,
        }
    }

    /// `getDiseaseModifier`: a varied diet halves the chance of falling ill (down to ×0.5 at
    /// 5+ foods, up to ×1.25 at one food), once the history is full.
    pub fn disease_modifier(&self, base: f64, is_dish: &dyn Fn(&str) -> bool) -> f64 {
        if !self.is_full() || base == 0.0 {
            return base;
        }
        base * 0.5 * (5.0 / f64::from(self.stats(is_dish).diversity)).min(2.5)
    }

    pub fn to_json(&self) -> Value {
        json!(self.last)
    }

    pub fn from_json(v: &Value) -> Self {
        let mut h = Self::default();
        for s in v.as_array().into_iter().flatten().filter_map(Value::as_str) {
            if s != "minecraft:air" {
                h.add(s);
            }
        }
        h
    }
}

/// `CitizenDiseaseHandler` constants.
pub const DISEASE_FACTOR: u32 = 100_000 / 3;
/// Ticks of immunity after a cure in a hospital bed (90 minutes).
pub const IMMUNITY_TIME: i32 = 20 * 60 * 90;
pub const COLLISION_COOLDOWN: i32 = 20 * 30;
pub const VACCINE_MODIFIER: i32 = 10;

/// The colony-side conditions of `canBecomeSick`, besides the handler's own state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SickConditions {
    /// The citizen entity exists.
    pub has_entity: bool,
    pub colony_active: bool,
    pub is_healer: bool,
    pub citizen_count: u32,
    /// Config `initialcitizenamount` (default 4): small colonies never get sick.
    pub initial_citizens: u32,
}

/// `CitizenDiseaseHandler`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiseaseState {
    pub disease: Option<String>,
    pub immunity_ticks: i32,
    pub sleeps_at_hospital: bool,
}

impl DiseaseState {
    pub fn is_sick(&self) -> bool {
        self.disease.is_some()
    }

    fn can_become_sick(&self, c: &SickConditions) -> bool {
        !self.is_sick()
            && c.has_entity
            && c.colony_active
            && !c.is_healer
            && self.immunity_ticks <= 0
            && c.citizen_count > c.initial_citizens
    }

    /// `update(tickRate)`: a random chance to fall ill, `modifier * 10` in
    /// `config_modifier * 33333` per call; immunity runs down.
    pub fn update(
        &mut self,
        tick_rate: i32,
        c: &SickConditions,
        modifier: f64,
        config_modifier: u32,
        diseases: &Diseases,
        rand: &mut dyn Rand,
    ) {
        if self.can_become_sick(c)
            && f64::from(rand.next_int(config_modifier * DISEASE_FACTOR)) < modifier * 10.0
        {
            self.disease = diseases.random(rand).map(|d| d.id.clone());
        }
        if self.immunity_ticks > 0 {
            self.immunity_ticks -= tick_rate;
        }
    }

    /// `setDisease`: only if the citizen can get sick now.
    pub fn set_disease(&mut self, disease: Option<String>, c: &SickConditions) -> bool {
        if self.can_become_sick(c) {
            self.disease = disease;
            true
        } else {
            false
        }
    }

    /// `onCollission` with another citizen: a 1 % chance of catching their disease; masks
    /// (research) block half of those, giving short immunity instead (longer with vaccines).
    pub fn on_collision(
        &mut self,
        other: &DiseaseState,
        c: &SickConditions,
        masks: f64,
        vaccines: f64,
        rand: &mut dyn Rand,
    ) {
        if other.is_sick() && self.can_become_sick(c) && rand.next_int(100) < 1 {
            if masks <= 0.0 || rand.next_bool() {
                self.disease = other.disease.clone();
            } else {
                let t = if vaccines > 0.0 {
                    COLLISION_COOLDOWN * 2
                } else {
                    COLLISION_COOLDOWN
                };
                self.immunity_ticks = self.immunity_ticks.max(t);
            }
        }
    }

    /// `cure`: cured in a hospital bed (asleep) gives full immunity, otherwise half.
    pub fn cure(&mut self, asleep: bool, vaccines: f64) {
        self.disease = None;
        self.sleeps_at_hospital = false;
        self.immunity_ticks = match (asleep, vaccines > 0.0) {
            (true, true) => IMMUNITY_TIME * VACCINE_MODIFIER,
            (true, false) => IMMUNITY_TIME,
            (false, _) => IMMUNITY_TIME / 2,
        };
    }

    pub fn to_json(&self) -> Value {
        let mut o = json!({"immunity": self.immunity_ticks});
        if let Some(d) = &self.disease {
            o["disease_id"] = json!(d);
        }
        o
    }

    /// `read`: an unknown disease id is dropped, as `DiseasesListener.getDisease` returns null.
    pub fn from_json(v: &Value, diseases: &Diseases) -> Self {
        Self {
            disease: v
                .get("disease_id")
                .and_then(Value::as_str)
                .filter(|id| diseases.get(id).is_some())
                .map(str::to_owned),
            immunity_ticks: v.get("immunity").and_then(Value::as_i64).unwrap_or(0) as i32,
            sleeps_at_hospital: false,
        }
    }
}

/// `isHurt`: a non-guard citizen with low health who is not starving goes to the doctor.
pub fn is_hurt(health: f64, is_guard: bool, saturation: f64) -> bool {
    !is_guard && health < SEEK_DOCTOR_HEALTH && saturation > LOW_SATURATION
}

/// Inputs of [`should_go_sleep`]. Positions are block coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SleepCheck {
    pub home: Option<[i32; 3]>,
    pub citizen: [i32; 3],
    pub invisible: bool,
    /// Set for a miner deep in the mine: the mine's position. Its walk out is added.
    pub deep_miner_work: Option<[i32; 3]>,
    /// World day time, any day.
    pub day_time: i64,
    /// `WORK_LONGER` research strength: each point adds 1000 ticks before bedtime.
    pub work_longer: f64,
}

/// `shouldGoSleep`: true when walking home (6 ticks per block, height counts 1.5×) would not
/// finish before the night starts.
pub fn should_go_sleep(s: &SleepCheck) -> bool {
    let Some(home) = s.home else { return false };
    if s.invisible {
        return false;
    }
    let mut from = s.citizen;
    let mut extra = 0i64;
    if let Some(work) = s.deep_miner_work {
        extra = i64::from((from[0] - work[0]).abs())
            + i64::from((from[2] - work[2]).abs())
            + i64::from((from[1] - work[1]).abs()) * 3;
        from = work;
    }
    let dx = f64::from((home[0] - from[0]).abs());
    let dz = f64::from((home[2] - from[2]).abs());
    let dy = f64::from((f64::from((home[1] - from[1]).abs()) * 1.5) as i32);
    let needed = ((dx * dx + dz * dz + dy * dy).sqrt() + extra as f64) * 6.0;
    let night = if s.work_longer == 0.0 {
        NIGHT as f64
    } else {
        NIGHT as f64 + s.work_longer * 1000.0
    };
    let left = night - (s.day_time % 24_000) as f64;
    left <= 0.0 || left - needed <= 0.0
}

/// `CitizenMournHandler`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Mourning {
    pub deceased: BTreeSet<String>,
    pub mourning: bool,
}

impl Mourning {
    pub fn should_mourn(&self) -> bool {
        !self.deceased.is_empty()
    }

    pub fn to_json(&self) -> Value {
        json!({"mourning": self.mourning, "deceased": self.deceased})
    }

    pub fn from_json(v: &Value) -> Self {
        Self {
            mourning: v.get("mourning").and_then(Value::as_bool).unwrap_or(false),
            deceased: v
                .get("deceased")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;
    use std::collections::BTreeMap;

    #[test]
    fn food_history() {
        let mut h = FoodHistory::default();
        for i in 0..9 {
            assert!(!h.add(if i % 2 == 0 {
                "minecraft:bread"
            } else {
                "minecolonies:pasta"
            }));
        }
        assert!(h.add("minecraft:apple"));
        let dish = |s: &str| s.starts_with("minecolonies:");
        assert_eq!(
            h.stats(&dish),
            FoodStats {
                diversity: 3,
                quality: 4
            }
        );
        assert_eq!(h.index_of("minecraft:bread"), Some(8));
        assert_eq!(h.disease_modifier(1.0, &dish), 0.5 * (5.0_f64 / 3.0));
        h.add("minecraft:apple");
        assert_eq!(h.last.len(), FOOD_QUEUE_SIZE);
        assert_eq!(
            h.last.front().map(String::as_str),
            Some("minecolonies:pasta")
        );
        assert_eq!(FoodHistory::from_json(&h.to_json()), h);
    }

    #[test]
    fn eating_rules() {
        let steak = Food {
            nutrition: 8,
            saturation_modifier: 0.8,
            colony_dish: false,
            crop: false,
            poisonous: false,
            cookable: false,
        };
        assert!(can_eat(&steak, 5));
        let bread = Food {
            nutrition: 5,
            ..steak
        };
        assert!(can_eat(&bread, 2) && can_eat(&bread, 4) && !can_eat(&bread, 5));
        let dish = Food {
            colony_dish: true,
            ..bread
        };
        assert_eq!(food_value(&dish, 0.5), 15.0);
        assert_eq!(vanilla_food_tier(&steak), 0);
        assert_eq!(idle_saturation_decrease(3, Some(2.0), 5.0, true), 1.5);
    }

    fn conditions() -> SickConditions {
        SickConditions {
            has_entity: true,
            colony_active: true,
            is_healer: false,
            citizen_count: 10,
            initial_citizens: 4,
        }
    }

    #[test]
    fn disease_cycle() {
        let mut files = BTreeMap::new();
        files.insert(
            "minecolonies:flu".to_owned(),
            json!({"name": "flu", "rarity": 1, "items": [{"item": "carrot"}]}),
        );
        let diseases = Diseases::from_json(&files);
        let mut r = JavaRandom::new(2);
        let mut d = DiseaseState::default();
        // Chance 10 in 5 * 33333 per call: on average ~16 666 calls.
        let mut calls = 0;
        while !d.is_sick() {
            d.update(20, &conditions(), 1.0, 5, &diseases, &mut r);
            calls += 1;
            assert!(calls < 1_000_000);
        }
        assert_eq!(d.disease.as_deref(), Some("minecolonies:flu"));
        d.cure(true, 0.0);
        assert_eq!(d.immunity_ticks, IMMUNITY_TIME);
        assert!(!d.set_disease(Some("minecolonies:flu".into()), &conditions()));
        let small = SickConditions {
            citizen_count: 4,
            ..conditions()
        };
        let mut e = DiseaseState::default();
        assert!(!e.set_disease(Some("x".into()), &small));
        assert_eq!(DiseaseState::from_json(&d.to_json(), &diseases), d);
    }

    #[test]
    fn bedtime() {
        let mut s = SleepCheck {
            home: Some([0, 64, 0]),
            citizen: [100, 64, 0],
            invisible: false,
            deep_miner_work: None,
            day_time: 12_000,
            work_longer: 0.0,
        };
        // 100 blocks take 600 ticks; 600 left.
        assert!(should_go_sleep(&s));
        s.day_time = 11_999;
        assert!(!should_go_sleep(&s));
        s.work_longer = 1.0;
        s.day_time = 12_999;
        assert!(!should_go_sleep(&s));
        s.home = None;
        assert!(!should_go_sleep(&s));
    }
}
