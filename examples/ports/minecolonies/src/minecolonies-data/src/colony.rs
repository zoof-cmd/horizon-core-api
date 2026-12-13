//! Small colony datapack lists: diseases (`DiseasesListener`), tavern recruitment items
//! (`RecruitmentItemsListener`), library study items (`StudyItemListener`) and MineColonies'
//! damage types (`data/minecolonies/damage_type`, vanilla format).

use std::collections::BTreeMap;

use serde_json::Value;

use crate::datapack::rl;
use crate::rand::Rand;
use crate::recipes::{Input, ItemStack, MATCH_NBT_IGNORE};

fn int(v: Option<&Value>) -> Option<i64> {
    v.and_then(|v| {
        v.as_i64()
            .or_else(|| v.as_f64().map(|f| f as i64))
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
    })
}

/// `Disease`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disease {
    pub id: String,
    /// Translation key of the name.
    pub name: String,
    /// Weight when a random disease is picked.
    pub rarity: u32,
    /// Each cure item is needed once: Java forces the count to 1, whatever the JSON says.
    pub cure_items: Vec<Input>,
}

/// `DiseasesListener`.
#[derive(Debug, Clone, Default)]
pub struct Diseases {
    pub diseases: Vec<Disease>,
    pub errors: Vec<(String, String)>,
}

impl Diseases {
    /// Files in id order. Java stops reading at the first non-object file and keeps the
    /// previous list; here such a file is reported and skipped.
    pub fn from_json(files: &BTreeMap<String, Value>) -> Self {
        let mut out = Self::default();
        for (id, v) in files {
            let parsed = (|| -> Result<Disease, String> {
                let o = v.as_object().ok_or("not a JSON object")?;
                let name = o
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or("missing 'name'")?;
                let rarity = int(o.get("rarity")).ok_or("missing 'rarity'")?;
                let items = o
                    .get("items")
                    .and_then(Value::as_array)
                    .ok_or("missing 'items'")?;
                let cure_items = items
                    .iter()
                    .filter_map(Value::as_object)
                    .filter_map(|i| {
                        let item = i.get("item").and_then(Value::as_str)?;
                        Some(Input {
                            stack: ItemStack::parse(item),
                            amount: 1,
                            ignore_nbt: i.get("matchType").and_then(Value::as_str)
                                == Some(MATCH_NBT_IGNORE),
                        })
                    })
                    .collect();
                Ok(Disease {
                    id: id.clone(),
                    name: name.to_owned(),
                    rarity: rarity.max(0) as u32,
                    cure_items,
                })
            })();
            match parsed {
                Ok(d) => out.diseases.push(d),
                Err(e) => out.errors.push((id.clone(), e)),
            }
        }
        out
    }

    pub fn get(&self, id: &str) -> Option<&Disease> {
        self.diseases.iter().find(|d| d.id == id)
    }

    /// `getRandomDisease`: Minecraft's `WeightedRandom` by rarity.
    pub fn random(&self, rand: &mut dyn Rand) -> Option<&Disease> {
        let total: u32 = self.diseases.iter().map(|d| d.rarity).sum();
        if total == 0 {
            return None;
        }
        let mut i = rand.next_int(total) as i64;
        self.diseases.iter().find(|d| {
            i -= i64::from(d.rarity);
            i < 0
        })
    }
}

/// `RecruitmentItemsListener` constants.
pub const BASE_RECRUIT_LEVEL: u32 = 15;
pub const MAX_RARITY: u32 = 9;
pub const BASE_ITEM_COUNT: u32 = 5;

/// `RecruitCost`: what a tavern visitor asks for to join, and how skilled they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecruitCost {
    pub item: ItemStack,
    pub recruit_level: u32,
    /// The boots the visitor wears, showing the tier.
    pub boots: &'static str,
}

fn boots(rarity: u32) -> &'static str {
    match rarity {
        1 | 2 => "minecraft:leather_boots",
        3 | 4 => "minecraft:golden_boots",
        5 | 6 => "minecraft:iron_boots",
        7 | 8 => "minecraft:diamond_boots",
        _ => "minecraft:netherite_boots",
    }
}

/// Recruitment costs by rarity 1..=9.
#[derive(Debug, Clone, Default)]
pub struct RecruitCosts {
    pub by_rarity: BTreeMap<u32, Vec<RecruitCost>>,
    pub errors: Vec<(String, String)>,
}

impl RecruitCosts {
    pub fn from_json(files: &BTreeMap<String, Value>) -> Self {
        let mut out = Self::default();
        if files.is_empty() {
            out.errors.push((
                String::new(),
                "no recruitment items: visitors cannot spawn".to_owned(),
            ));
        }
        for (id, v) in files {
            let item = v.get("item").and_then(Value::as_str).map(ItemStack::parse);
            let rarity = int(v.get("rarity"));
            let (Some(mut item), Some(rarity)) = (item, rarity) else {
                out.errors
                    .push((id.clone(), "needs 'item' and 'rarity'".to_owned()));
                continue;
            };
            if item.id == crate::recipes::AIR {
                out.errors
                    .push((id.clone(), "item not allowed to be air".to_owned()));
                continue;
            }
            if !(1..=i64::from(MAX_RARITY)).contains(&rarity) {
                out.errors
                    .push((id.clone(), format!("rarity {rarity} not in 1-9")));
                continue;
            }
            let rarity = rarity as u32;
            item.count = BASE_ITEM_COUNT * (MAX_RARITY + 1 - rarity);
            out.by_rarity.entry(rarity).or_default().push(RecruitCost {
                item,
                recruit_level: BASE_RECRUIT_LEVEL + rarity * rarity / 2,
                boots: boots(rarity),
            });
        }
        for r in 1..=MAX_RARITY {
            if !out.by_rarity.contains_key(&r) {
                out.errors.push((
                    String::new(),
                    format!("no recruitment items for rarity {r}"),
                ));
            }
        }
        out
    }

    /// `getRandomRecruitCost(buildingLevel)`: rarity ~ normal(limit/2, 2) clamped to
    /// `1..limit` with `limit = 3 * level + 1`, then a uniform pick in that tier. Java throws
    /// when the tier is missing; here that is `None`.
    pub fn random(&self, building_level: u32, rand: &mut dyn Rand) -> Option<&RecruitCost> {
        let limit = 3 * building_level as i64 + 1;
        let mut rarity = (limit as f64 / 2.0 + 2.0 * rand.next_gaussian()) as i64;
        if rarity <= 0 {
            rarity = 1;
        } else if rarity >= limit {
            rarity = limit - 1;
        }
        let tier = self.by_rarity.get(&u32::try_from(rarity).ok()?)?;
        tier.get(rand.next_int(tier.len() as u32) as usize)
    }
}

/// `StudyItem`: chances in percent, clamped to 0..=100.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudyItem {
    pub item: String,
    pub skill_increase_chance: u32,
    pub break_chance: u32,
}

/// `StudyItemListener`, keyed by file id.
#[derive(Debug, Clone, Default)]
pub struct StudyItems {
    pub items: BTreeMap<String, StudyItem>,
    pub warnings: Vec<(String, String)>,
}

impl StudyItems {
    pub fn from_json(files: &BTreeMap<String, Value>) -> Self {
        let mut out = Self::default();
        for (id, v) in files {
            let Some(item) = v.get("item").and_then(Value::as_str) else {
                out.warnings.push((id.clone(), "missing 'item'".to_owned()));
                continue;
            };
            let mut pct = |k: &str| {
                let raw = int(v.get(k)).unwrap_or(0);
                let c = raw.clamp(0, 100);
                if c != raw {
                    out.warnings
                        .push((id.clone(), format!("{k} {raw} clamped to {c}")));
                }
                c as u32
            };
            let s = StudyItem {
                item: rl(item),
                skill_increase_chance: pct("skill_increase_chance"),
                break_chance: pct("break_chance"),
            };
            out.items.insert(id.clone(), s);
        }
        out
    }

    /// `isStudyItem`. Java looks the *item* id up among the *file* ids, so `paper` in
    /// `minecolonies:study_items/paper.json` never matches `minecraft:paper` and the library
    /// keeps no study items; here the item ids are compared.
    pub fn is_study_item(&self, item: &str) -> bool {
        self.items.values().any(|s| s.item == item)
    }
}

/// A vanilla damage type definition.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageType {
    pub message_id: String,
    pub exhaustion: f64,
    pub scaling: String,
    pub effects: Option<String>,
    pub death_message_type: Option<String>,
}

impl DamageType {
    pub fn parse(v: &Value) -> Result<Self, String> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
        Ok(Self {
            message_id: s("message_id").ok_or("missing 'message_id'")?,
            exhaustion: v
                .get("exhaustion")
                .and_then(Value::as_f64)
                .ok_or("missing 'exhaustion'")?,
            scaling: s("scaling").ok_or("missing 'scaling'")?,
            effects: s("effects"),
            death_message_type: s("death_message_type"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rand::JavaRandom;
    use serde_json::json;

    #[test]
    fn weighted_disease() {
        let mut files = BTreeMap::new();
        files.insert(
            "m:a".to_owned(),
            json!({"name": "a", "rarity": 1, "items": [{"item": "carrot", "count": 4}]}),
        );
        files.insert(
            "m:b".to_owned(),
            json!({"name": "b", "rarity": 99, "items": []}),
        );
        let d = Diseases::from_json(&files);
        assert_eq!(d.diseases[0].cure_items[0].amount, 1);
        let mut r = JavaRandom::new(1);
        let picks = (0..1000)
            .filter(|_| d.random(&mut r).unwrap().id == "m:b")
            .count();
        assert!(picks > 950, "{picks}");
    }

    #[test]
    fn recruit_costs() {
        let mut files = BTreeMap::new();
        for r in 1..=9 {
            files.insert(
                format!("m:i{r}"),
                json!({"item": format!("minecraft:i{r}"), "rarity": r}),
            );
        }
        files.insert(
            "m:bad".to_owned(),
            json!({"item": "minecraft:x", "rarity": 10}),
        );
        let c = RecruitCosts::from_json(&files);
        assert_eq!(c.errors.len(), 1);
        let one = &c.by_rarity[&1][0];
        assert_eq!(
            (one.item.count, one.recruit_level, one.boots),
            (45, 15, "minecraft:leather_boots")
        );
        let nine = &c.by_rarity[&9][0];
        assert_eq!((nine.item.count, nine.recruit_level), (5, 55));
        // Level 1 taverns: limit 4, so rarity 1..=3.
        let mut r = JavaRandom::new(3);
        for _ in 0..500 {
            let got = c.random(1, &mut r).unwrap();
            assert!(got.recruit_level <= BASE_RECRUIT_LEVEL + 9 / 2);
        }
    }
}
