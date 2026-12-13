//! The colony's statistics (`StatisticsManager`) and its chronicle of events
//! (`EventDescriptionManager` with the citizen and building event descriptions).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde_json::{Value, json};

use crate::buildings::BlockPos;

/// `MAX_COLONY_EVENTS`: the chronicle keeps this many entries, dropping the oldest.
pub const MAX_COLONY_EVENTS: usize = 100;
/// Prefix of the nightly news message.
pub const NEWS_PREFIX: &str = "com.minecolonies.core.event.summary.prefix";

/// Per-statistic counts by colony day.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Statistics {
    /// Statistic id → (day, quantity) in insertion order (`Int2IntLinkedOpenHashMap`).
    pub stats: BTreeMap<String, Vec<(i32, i32)>>,
    /// Statistics changed since the last sync to the clients.
    pub dirty: BTreeSet<String>,
}

impl Statistics {
    pub fn increment(&mut self, id: &str, day: i32) {
        self.increment_by(id, 1, day);
    }

    pub fn increment_by(&mut self, id: &str, qty: i32, day: i32) {
        let days = self.stats.entry(id.to_owned()).or_default();
        match days.iter_mut().find(|(d, _)| *d == day) {
            Some((_, q)) => *q = q.wrapping_add(qty),
            None => days.push((day, qty)),
        }
        self.dirty.insert(id.to_owned());
    }

    /// `getStatTotal`.
    pub fn total(&self, id: &str) -> i32 {
        self.stats
            .get(id)
            .map_or(0, |d| d.iter().fold(0i32, |a, (_, q)| a.wrapping_add(*q)))
    }

    /// `getStatsInPeriod`: the sum over `start..=end` days.
    pub fn in_period(&self, id: &str, start: i32, end: i32) -> i32 {
        let Some(days) = self.stats.get(id) else {
            return 0;
        };
        days.iter()
            .filter(|(d, _)| (start..=end).contains(d))
            .fold(0i32, |a, (_, q)| a.wrapping_add(*q))
    }

    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.stats.keys().map(String::as_str)
    }

    pub fn clear(&mut self) {
        self.dirty.extend(self.stats.keys().cloned());
        self.stats.clear();
    }

    /// `writeToNBT`: the `stat_manager` list.
    pub fn to_json(&self) -> Value {
        Value::Array(
            self.stats
                .iter()
                .map(|(id, days)| {
                    json!({
                        "id": id,
                        "stat": days.iter().map(|(d, q)| json!({"time": d, "quantity": q})).collect::<Vec<_>>(),
                    })
                })
                .collect(),
        )
    }

    /// `readFromNBT` from the `stat_manager` list.
    pub fn from_json(v: &Value) -> Self {
        let mut s = Self::default();
        for st in v.as_array().into_iter().flatten() {
            let id = st
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let mut days: Vec<(i32, i32)> = Vec::new();
            for t in st
                .get("stat")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let g = |k: &str| t.get(k).and_then(Value::as_i64).unwrap_or(0) as i32;
                let (d, q) = (g("time"), g("quantity"));
                // `put` replaces a repeated day.
                match days.iter_mut().find(|(x, _)| *x == d) {
                    Some(e) => e.1 = q,
                    None => days.push((d, q)),
                }
            }
            s.stats.insert(id, days);
        }
        s
    }
}

/// The kinds of chronicle entries, with their registry paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventKind {
    CitizenBorn,
    CitizenSpawned,
    VisitorSpawned,
    CitizenDied,
    CitizenGrownUp,
    BuildingBuilt,
    BuildingUpgraded,
    BuildingRepaired,
    BuildingDeconstructed,
}

impl EventKind {
    pub const ALL: [EventKind; 9] = [
        Self::CitizenBorn,
        Self::CitizenSpawned,
        Self::VisitorSpawned,
        Self::CitizenDied,
        Self::CitizenGrownUp,
        Self::BuildingBuilt,
        Self::BuildingUpgraded,
        Self::BuildingRepaired,
        Self::BuildingDeconstructed,
    ];

    /// The saved `name` (the event type id's path).
    pub fn path(self) -> &'static str {
        match self {
            Self::CitizenBorn => "citizen_born",
            Self::CitizenSpawned => "citizen_spawn",
            Self::VisitorSpawned => "visitor_spawn",
            Self::CitizenDied => "citizen_died",
            Self::CitizenGrownUp => "citizen_grown_up",
            Self::BuildingBuilt => "building_built",
            Self::BuildingUpgraded => "building_upgraded",
            Self::BuildingRepaired => "building_repaired",
            Self::BuildingDeconstructed => "building_deconstructed",
        }
    }

    pub fn from_path(p: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.path() == p)
    }

    pub fn is_building(self) -> bool {
        matches!(
            self,
            Self::BuildingBuilt
                | Self::BuildingUpgraded
                | Self::BuildingRepaired
                | Self::BuildingDeconstructed
        )
    }

    /// Whether new entries of this kind go into the nightly news.
    pub fn summarized(self) -> bool {
        matches!(
            self,
            Self::CitizenBorn | Self::CitizenDied | Self::CitizenGrownUp
        )
    }

    /// `getSummaryTranslationKey` ("" for kinds without one).
    pub fn summary_key(self) -> &'static str {
        match self {
            Self::CitizenBorn => "com.minecolonies.core.event.summary.citizen.born",
            Self::CitizenGrownUp => "com.minecolonies.core.event.summary.citizen.grownup",
            Self::CitizenDied => "com.minecolonies.core.event.summary.citizen.died",
            _ => "",
        }
    }
}

/// One chronicle entry.
#[derive(Debug, Clone, PartialEq)]
pub struct EventDescription {
    pub kind: EventKind,
    pub day: i32,
    pub include_in_summary: bool,
    pub pos: BlockPos,
    /// The citizen's or the building's name.
    pub name: String,
    /// Building events only.
    pub level: i32,
    /// `citizen_died` only.
    pub death_cause: String,
}

impl EventDescription {
    pub fn citizen(kind: EventKind, pos: BlockPos, citizen_name: &str) -> Self {
        Self {
            kind,
            day: 0,
            include_in_summary: kind.summarized(),
            pos,
            name: citizen_name.to_owned(),
            level: 0,
            death_cause: String::new(),
        }
    }

    pub fn died(pos: BlockPos, citizen_name: &str, cause: &str) -> Self {
        Self {
            death_cause: cause.to_owned(),
            ..Self::citizen(EventKind::CitizenDied, pos, citizen_name)
        }
    }

    /// A building event; `building_built` is always level 1.
    pub fn building(kind: EventKind, pos: BlockPos, building_name: &str, level: i32) -> Self {
        Self {
            kind,
            day: 0,
            include_in_summary: false,
            pos,
            name: building_name.to_owned(),
            level: if kind == EventKind::BuildingBuilt {
                1
            } else {
                level
            },
            death_cause: String::new(),
        }
    }

    /// `serializeNBT` plus the `name` the manager adds.
    pub fn to_json(&self) -> Value {
        let mut o = json!({
            "day": self.day,
            "summarize": self.include_in_summary,
            "eventPos": {"x": self.pos[0], "y": self.pos[1], "z": self.pos[2]},
        });
        if self.kind.is_building() {
            o["buildingName"] = json!(self.name);
            o["buildingLevel"] = json!(self.level);
        } else {
            o["citizenName"] = json!(self.name);
        }
        if self.kind == EventKind::CitizenDied {
            o["deathCause"] = json!(self.death_cause);
        }
        o["name"] = json!(self.kind.path());
        o
    }

    /// `None` for an unknown kind (Java logs and skips it).
    pub fn from_json(v: &Value) -> Option<Self> {
        let kind = EventKind::from_path(v.get("name")?.as_str()?)?;
        let i = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0) as i32;
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        let p = v.get("eventPos");
        let c = |a: &str| {
            p.and_then(|p| p.get(a))
                .and_then(Value::as_i64)
                .unwrap_or(0) as i32
        };
        Some(Self {
            kind,
            day: i("day"),
            include_in_summary: v.get("summarize").and_then(Value::as_bool).unwrap_or(false),
            pos: [c("x"), c("y"), c("z")],
            name: if kind.is_building() {
                s("buildingName")
            } else {
                s("citizenName")
            },
            level: if kind.is_building() {
                i("buildingLevel")
            } else {
                0
            },
            death_cause: if kind == EventKind::CitizenDied {
                s("deathCause")
            } else {
                String::new()
            },
        })
    }
}

/// The nightly news: `prefix` followed by each summary key with its count, `", "`-separated,
/// and `"!"` (translation keys; the platform translates and sends it to the important players).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct News {
    pub entries: Vec<(String, i32)>,
}

/// The colony's chronicle.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chronicle {
    pub events: VecDeque<EventDescription>,
}

impl Chronicle {
    /// `addEventDescription`: stamps the day and drops the oldest entry when full.
    pub fn add(&mut self, mut e: EventDescription, day: i32) {
        if self.events.len() >= MAX_COLONY_EVENTS {
            self.events.pop_front();
        }
        e.day = day;
        self.events.push_back(e);
    }

    /// `computeNews`: today's summarized entries counted by summary key, in first-seen order.
    pub fn compute_news(&self, day: i32) -> Option<News> {
        let mut entries: Vec<(String, i32)> = Vec::new();
        for e in &self.events {
            if e.include_in_summary && e.day == day {
                let key = e.kind.summary_key();
                match entries.iter_mut().find(|(k, _)| k == key) {
                    Some((_, n)) => *n += 1,
                    None => entries.push((key.to_owned(), 1)),
                }
            }
        }
        (!entries.is_empty()).then_some(News { entries })
    }

    /// `serializeNBT`.
    pub fn to_json(&self) -> Value {
        json!({"event_descs_list": self.events.iter().map(EventDescription::to_json).collect::<Vec<_>>()})
    }

    /// `deserializeNBT`. Java appends to whatever is there; loading always starts empty here.
    pub fn from_json(v: &Value) -> Self {
        Self {
            events: v
                .get("event_descs_list")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(EventDescription::from_json)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statistics_count_and_save() {
        let mut s = Statistics::default();
        s.increment("trees_cut", 3);
        s.increment_by("trees_cut", 4, 3);
        s.increment("trees_cut", 5);
        s.increment_by("ores_mined", 7, 1);
        assert_eq!(s.total("trees_cut"), 6);
        assert_eq!(s.in_period("trees_cut", 3, 4), 5);
        assert_eq!(s.in_period("trees_cut", 0, 10), 6);
        assert_eq!(s.in_period("none", 0, 10), 0);
        let saved = s.to_json();
        assert_eq!(
            saved[1],
            json!({"id": "trees_cut", "stat": [{"time": 3, "quantity": 5}, {"time": 5, "quantity": 1}]})
        );
        let l = Statistics::from_json(&saved);
        assert_eq!(l.stats, s.stats);
        assert!(l.dirty.is_empty());
        let mut c = l.clone();
        c.clear();
        assert_eq!(c.total("trees_cut"), 0);
        assert!(c.dirty.contains("ores_mined"));
    }

    #[test]
    fn chronicle_keeps_a_hundred_and_makes_news() {
        let mut c = Chronicle::default();
        for i in 0..105 {
            c.add(
                EventDescription::citizen(EventKind::CitizenSpawned, [i, 0, 0], "A"),
                1,
            );
        }
        assert_eq!(c.events.len(), MAX_COLONY_EVENTS);
        assert_eq!(c.events[0].pos, [5, 0, 0]);
        assert_eq!(c.compute_news(1), None);
        c.add(
            EventDescription::citizen(EventKind::CitizenBorn, [0; 3], "B"),
            2,
        );
        c.add(EventDescription::died([0; 3], "C", "zombie"), 2);
        c.add(
            EventDescription::citizen(EventKind::CitizenBorn, [0; 3], "D"),
            2,
        );
        c.add(
            EventDescription::citizen(EventKind::CitizenBorn, [0; 3], "E"),
            1,
        );
        let news = c.compute_news(2).unwrap();
        assert_eq!(
            news.entries,
            vec![
                ("com.minecolonies.core.event.summary.citizen.born".into(), 2),
                ("com.minecolonies.core.event.summary.citizen.died".into(), 1),
            ]
        );
    }

    #[test]
    fn chronicle_saves_with_java_keys() {
        let mut c = Chronicle::default();
        c.add(EventDescription::died([1, 2, 3], "Ann", "drown"), 4);
        c.add(
            EventDescription::building(EventKind::BuildingBuilt, [4, 5, 6], "Bakery", 3),
            4,
        );
        c.add(
            EventDescription::building(EventKind::BuildingUpgraded, [4, 5, 6], "Bakery", 3),
            5,
        );
        let v = c.to_json();
        assert_eq!(
            v["event_descs_list"][0],
            json!({"day": 4, "summarize": true, "eventPos": {"x": 1, "y": 2, "z": 3},
                   "citizenName": "Ann", "deathCause": "drown", "name": "citizen_died"})
        );
        assert_eq!(v["event_descs_list"][1]["buildingLevel"], 1);
        assert_eq!(v["event_descs_list"][2]["buildingLevel"], 3);
        let mut with_unknown = v.clone();
        with_unknown["event_descs_list"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name": "raid_started", "day": 1}));
        assert_eq!(Chronicle::from_json(&with_unknown), c);
    }
}
