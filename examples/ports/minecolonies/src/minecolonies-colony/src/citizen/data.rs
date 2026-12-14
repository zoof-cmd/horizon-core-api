//! `CitizenData`: everything the colony keeps about one citizen, and its save format
//! (`serializeNBT` / `deserializeNBT`, as JSON with Java's NBT key names).
//!
//! The inventory is kept as raw saved data for the platform. Chat interactions are not ported yet.

use std::collections::BTreeSet;

use minecolonies_data::colony::Diseases;
use minecolonies_data::names::NameStyle;
use minecolonies_data::rand::Rand;
use serde_json::{Map, Value, json};

use super::happiness::HappinessHandler;
use super::needs::{DiseaseState, FoodHistory, MAX_SATURATION, Mourning};
use super::skills::Skills;

/// `CitizenData.SUFFIXES`: skin variants.
pub const SUFFIXES: [&str; 4] = ["_b", "_d", "_a", "_w"];
pub const NUM_SOUND_PROFILES: u32 = 4;

/// `JobStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JobStatus {
    #[default]
    Idle,
    Working,
    Stuck,
}

impl JobStatus {
    const ALL: [JobStatus; 3] = [JobStatus::Idle, JobStatus::Working, JobStatus::Stuck];
}

pub type BlockPos = [i32; 3];

#[derive(Debug, Clone, PartialEq)]
pub struct CitizenData {
    pub id: i32,
    pub name: String,
    pub texture_suffix: String,
    pub voice_profile: u32,
    pub female: bool,
    pub paused: bool,
    pub child: bool,
    pub texture_id: u32,
    /// Custom skin (special visitors).
    pub texture_uuid: Option<String>,
    /// Around 1 (normal, σ = 0.05).
    pub height: f64,
    pub skills: Skills,
    pub last_position: BlockPos,
    pub respawn_pos: Option<BlockPos>,
    pub saturation: f64,
    pub just_ate: bool,
    pub happiness: HappinessHandler,
    pub mourning: Mourning,
    pub food: FoodHistory,
    pub disease: DiseaseState,
    /// `[0, 0, 0]` when not in bed.
    pub bed_pos: BlockPos,
    pub asleep: bool,
    pub job_status: JobStatus,
    /// Names of the parents; empty when unknown.
    pub parents: (String, String),
    pub siblings: Vec<i32>,
    pub children: Vec<i32>,
    /// 0 for none.
    pub partner: i32,
    pub working: bool,
    pub leisure_time: i32,
    pub available_quests: BTreeSet<String>,
    pub participating_quests: BTreeSet<String>,
    pub finished_quests: BTreeSet<String>,
    pub finished_participation: BTreeSet<String>,
    pub job: Option<crate::jobs::Job>,
    /// Saved inventory data, for the platform.
    pub inventory: Option<Value>,
}

/// What [`CitizenData::new_civilian`] needs from the colony.
pub struct NewCitizen<'a> {
    pub id: i32,
    pub names: &'a NameStyle,
    /// Is this full name already used in the colony?
    pub name_taken: &'a dyn Fn(&str) -> bool,
    pub overall_happiness: f64,
    pub citizen_count: usize,
    /// Config `initialcitizenamount`.
    pub initial_citizens: usize,
}

impl CitizenData {
    pub(crate) fn blank(id: i32) -> Self {
        Self {
            id,
            name: String::new(),
            texture_suffix: SUFFIXES[0].to_owned(),
            voice_profile: 0,
            female: false,
            paused: false,
            child: false,
            texture_id: 0,
            texture_uuid: None,
            height: 1.0,
            skills: Skills::default(),
            last_position: [0, 0, 0],
            respawn_pos: None,
            saturation: 0.0,
            just_ate: false,
            happiness: HappinessHandler::default(),
            mourning: Mourning::default(),
            food: FoodHistory::default(),
            disease: DiseaseState::default(),
            bed_pos: [0, 0, 0],
            asleep: false,
            job_status: JobStatus::Idle,
            parents: (String::new(), String::new()),
            siblings: Vec::new(),
            children: Vec::new(),
            partner: 0,
            working: false,
            leisure_time: 0,
            available_quests: BTreeSet::new(),
            participating_quests: BTreeSet::new(),
            finished_quests: BTreeSet::new(),
            finished_participation: BTreeSet::new(),
            job: None,
            inventory: None,
        }
    }

    /// `initForNewCivilian`: random sex, skin, voice and name; full; skills up to twice the
    /// colony's happiness (at least 5 while the colony is below its starting size).
    pub fn new_civilian(n: &NewCitizen, rand: &mut dyn Rand) -> Self {
        let mut c = Self::blank(n.id);
        c.female = rand.next_bool();
        c.texture_suffix = SUFFIXES[rand.next_int(SUFFIXES.len() as u32) as usize].to_owned();
        c.voice_profile = rand.next_int(NUM_SOUND_PROFILES);
        c.name = n.names.generate(rand, c.female, n.name_taken);
        c.texture_id = rand.next_int(255);
        c.saturation = MAX_SATURATION;
        let mut cap = n.overall_happiness as i32 * 2;
        if n.citizen_count < n.initial_citizens {
            cap = cap.max(5);
        }
        c.skills = Skills::init(cap, rand);
        c.height = 1.0 + rand.next_gaussian() * 0.05;
        c
    }

    pub fn first_name(&self) -> &str {
        self.name.split(' ').next().unwrap_or("")
    }

    /// `increaseSaturation`.
    pub fn increase_saturation(&mut self, by: f64) {
        self.saturation = (self.saturation + by.abs()).min(MAX_SATURATION);
    }

    /// `decreaseSaturation`: only while the colony is active; scaled by the `foodmodifier`
    /// config (default 1).
    pub fn decrease_saturation(&mut self, by: f64, colony_active: bool, food_modifier: f64) {
        if colony_active {
            self.saturation = (self.saturation - (by * food_modifier).abs()).max(0.0);
            self.just_ate = false;
        }
    }

    /// `serializeNBT`.
    pub fn to_json(&self) -> Value {
        let pos = |p: &BlockPos| json!({"x": p[0], "y": p[1], "z": p[2]});
        let mut o = json!({
            "id": self.id,
            "name": self.name,
            "suffix": self.texture_suffix,
            "soundProfile": self.voice_profile,
            "female": self.female,
            "paused": self.paused,
            "child": self.child,
            "texture": self.texture_id,
            "newSkills": self.skills.to_json(),
            "pos": pos(&self.last_position),
            "saturation": self.saturation,
            "newhappinesshandler": self.happiness.to_json(true),
            "lastfoods": self.food.to_json(),
            "disease": self.disease.to_json(),
            "beds": pos(&self.bed_pos),
            "asleep": self.asleep,
            "justAte": self.just_ate,
            "jobStatus": self.job_status as u32,
            "parentA": self.parents.0,
            "parentB": self.parents.1,
            "siblings": self.siblings,
            "children": self.children,
            "partner": self.partner,
            "activeNodeNode": self.working,
            "leisureSites": self.leisure_time,
            "avquests": self.available_quests,
            "partquests": self.participating_quests,
            "finavquests": self.finished_quests,
            "finpartquests": self.finished_participation,
            "height": self.height,
        });
        let m = o.as_object_mut().unwrap();
        for (k, v) in self.mourning.to_json().as_object().unwrap() {
            m.insert(k.clone(), v.clone());
        }
        if let Some(p) = &self.respawn_pos {
            m.insert("nextrespawnpos".into(), pos(p));
        }
        if let Some(j) = &self.job {
            m.insert("job".into(), j.to_json());
        }
        if let Some(i) = &self.inventory {
            m.insert("inventory".into(), i.clone());
        }
        if let Some(t) = &self.texture_uuid {
            m.insert("textureUUID".into(), json!(t));
        }
        o
    }

    /// `deserializeNBT`. Missing skin suffix, voice or height are rolled anew, and an empty name
    /// is generated, as in Java. Pre-1.15 saves (skills per job) are not converted.
    pub fn from_json(
        v: &Value,
        diseases: &Diseases,
        rand: &mut dyn Rand,
        make_name: &mut dyn FnMut(&mut dyn Rand, bool) -> String,
    ) -> Self {
        let empty = Map::new();
        let o = v.as_object().unwrap_or(&empty);
        let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        let b = |k: &str| o.get(k).and_then(Value::as_bool).unwrap_or(false);
        let i = |k: &str| o.get(k).and_then(Value::as_i64).unwrap_or(0);
        let f = |k: &str| o.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        let pos = |k: &str| -> Option<BlockPos> {
            let p = o.get(k)?;
            let c = |a: &str| p.get(a).and_then(Value::as_i64).unwrap_or(0) as i32;
            Some([c("x"), c("y"), c("z")])
        };
        let ints = |k: &str| -> Vec<i32> {
            o.get(k)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_i64)
                .map(|x| x as i32)
                .collect()
        };
        let strings = |k: &str| -> BTreeSet<String> {
            o.get(k)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        };

        let mut c = Self::blank(i("id") as i32);
        c.name = s("name");
        c.female = b("female");
        c.paused = b("paused");
        c.child = b("child");
        c.texture_id = i("texture") as u32;
        c.texture_suffix = match o.get("suffix").and_then(Value::as_str) {
            Some(x) => x.to_owned(),
            None => SUFFIXES[rand.next_int(SUFFIXES.len() as u32) as usize].to_owned(),
        };
        c.voice_profile = match o.get("soundProfile").and_then(Value::as_i64) {
            Some(x) => x as u32,
            None => rand.next_int(NUM_SOUND_PROFILES),
        };
        c.last_position = pos("pos").unwrap_or([0, 0, 0]);
        c.respawn_pos = pos("nextrespawnpos");
        c.skills = o
            .get("newSkills")
            .map(Skills::from_json)
            .unwrap_or_default();
        c.saturation = f("saturation");
        c.job = o.get("job").and_then(crate::jobs::Job::from_json);
        c.inventory = o.get("inventory").cloned();
        if c.name.is_empty() {
            c.name = make_name(rand, c.female);
        }
        if o.contains_key("asleep") {
            c.bed_pos = pos("beds").unwrap_or([0, 0, 0]);
            c.asleep = b("asleep");
        }
        c.just_ate = b("justAte");
        if let Some(h) = o.get("newhappinesshandler") {
            c.happiness.read_json(h);
        }
        c.mourning = Mourning::from_json(v);
        if let Some(l) = o.get("lastfoods") {
            c.food = FoodHistory::from_json(l);
        }
        if let Some(d) = o.get("disease") {
            c.disease = DiseaseState::from_json(d, diseases);
        }
        c.job_status = if o.contains_key("jobStatus") {
            JobStatus::ALL.get(i("jobStatus") as usize).copied().unwrap_or_default()
        } else if b("idle") { JobStatus::Stuck } else { JobStatus::Idle };
        c.parents = (s("parentA"), s("parentB"));
        c.siblings = ints("siblings");
        c.children = ints("children");
        c.partner = i("partner") as i32;
        c.working = if o.contains_key("activeNodeNode") { b("activeNodeNode") } else { b("active") };
        c.leisure_time = i("leisureSites") as i32;
        c.available_quests = strings("avquests");
        c.participating_quests = strings("partquests");
        c.finished_quests = strings("finavquests");
        c.finished_participation = strings("finpartquests");
        c.texture_uuid = o
            .get("textureUUID")
            .and_then(Value::as_str)
            .map(str::to_owned);
        c.height = match o.get("height").and_then(Value::as_f64) {
            Some(h) => h,
            None => 1.0 + rand.next_gaussian() * 0.05,
        };
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;

    fn style() -> NameStyle {
        NameStyle::parse(&json!({"parts": 2, "order": "WESTERN",
            "male_firstname": ["Adam", "Bob"], "female_firstname": ["Cleo", "Dana"], "surnames": ["Smith", "Stone"]}))
        .unwrap()
    }

    #[test]
    fn new_and_round_trip() {
        let names = style();
        let mut r = JavaRandom::new(11);
        let n = NewCitizen {
            id: 7,
            names: &names,
            name_taken: &|_| false,
            overall_happiness: 1.0,
            citizen_count: 0,
            initial_citizens: 4,
        };
        let mut c = CitizenData::new_civilian(&n, &mut r);
        assert_eq!(c.saturation, MAX_SATURATION);
        assert!(c.skills.skills.iter().all(|d| (1..5).contains(&d.level)));
        assert_eq!(c.name.split(' ').count(), 2);
        c.parents = ("Adam Smith".into(), "Cleo Stone".into());
        c.siblings = vec![3, 4];
        c.partner = 9;
        c.working = true;
        c.respawn_pos = Some([1, 2, 3]);
        c.finished_quests
            .insert("minecolonies:tutorial/welcome".into());
        c.mourning.deceased.insert("Bob Stone".into());
        c.food.add("minecraft:bread");
        c.job = Some(crate::jobs::Job::new("minecolonies:builder"));
        let saved = c.to_json();
        assert_eq!(saved["activeNodeNode"], true);
        let loaded = CitizenData::from_json(
            &saved,
            &Diseases::default(),
            &mut r,
            &mut |_, _| unreachable!(),
        );
        assert_eq!(loaded, c);
    }

    #[test]
    fn old_saves_fill_gaps() {
        let mut r = JavaRandom::new(1);
        let c = CitizenData::from_json(
            &json!({"id": 1, "female": true}),
            &Diseases::default(),
            &mut r,
            &mut |_, f| {
                assert!(f);
                "Dana Smith".to_owned()
            },
        );
        assert_eq!(c.name, "Dana Smith");
        assert!(SUFFIXES.contains(&c.texture_suffix.as_str()));
        assert!((c.height - 1.0).abs() < 0.5);
    }

    #[test]
    fn saturation() {
        let mut c = CitizenData::blank(1);
        c.increase_saturation(-100.0);
        assert_eq!(c.saturation, MAX_SATURATION);
        c.decrease_saturation(10.0, false, 1.0);
        assert_eq!(c.saturation, MAX_SATURATION);
        c.decrease_saturation(10.0, true, 2.0);
        assert_eq!(c.saturation, 40.0);
    }
}
