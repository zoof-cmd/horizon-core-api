//! Special tavern visitors: `data/<ns>/visitors/*.json` (`CustomVisitorListener`). When the
//! tavern spawns a visitor, each special visitor in turn gets a `chance` roll; the first that
//! passes replaces the visitor's look, name, story and price.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::rand::Rand;
use crate::recipes::ItemStack;

/// MineColonies' `Skill` names, in enum order.
pub const SKILLS: [&str; 11] = [
    "Athletics",
    "Dexterity",
    "Strength",
    "Agility",
    "Stamina",
    "Mana",
    "Adaptability",
    "Focus",
    "Creativity",
    "Knowledge",
    "Intelligence",
];

/// `CustomVisitorData`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CustomVisitor {
    pub id: String,
    /// Skin UUID.
    pub texture: Option<String>,
    pub name: Option<String>,
    /// Translation key of the recruitment story; `%s` is the visitor's first name.
    pub story_key: Option<String>,
    pub chance: f64,
    pub citizen_suffix: Option<String>,
    pub recruit_cost: Option<ItemStack>,
    /// `Some(true)` female, `Some(false)` male.
    pub female: Option<bool>,
    pub voice_profile: Option<u32>,
    pub primary_skill: Option<&'static str>,
    pub secondary_skill: Option<&'static str>,
}

fn is_uuid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    parts.len() == 5
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 16 && p.chars().all(|c| c.is_ascii_hexdigit()))
}

impl CustomVisitor {
    /// `tryParse`. Java skips files it cannot parse; unknown skills only fail later in Java
    /// (`Skill.valueOf` when the visitor arrives), here at load.
    pub fn parse(id: &str, json: &Value) -> Result<Self, String> {
        let o = json.as_object().ok_or("not a JSON object")?;
        let s = |k: &str| o.get(k).and_then(Value::as_str).map(str::to_owned);
        let skill = |k: &str| -> Result<Option<&'static str>, String> {
            match o.get(k).and_then(Value::as_str) {
                None => Ok(None),
                Some(n) => SKILLS
                    .iter()
                    .find(|x| **x == n)
                    .map(|x| Some(*x))
                    .ok_or(format!("unknown skill '{n}'")),
            }
        };
        let texture = s("texture");
        if let Some(t) = &texture
            && !is_uuid(t)
        {
            return Err(format!("bad texture UUID '{t}'"));
        }
        let mut recruit_cost = s("recruitcost").map(|c| ItemStack::parse(&c));
        if let (Some(c), Some(n)) = (
            &mut recruit_cost,
            o.get("recruitcostcount").and_then(Value::as_i64),
        ) {
            c.count = n.max(0) as u32;
        }
        let female = match s("gender").as_deref().and_then(|g| g.chars().next()) {
            None => None,
            Some('f') => Some(true),
            Some('m') => Some(false),
            Some(_) => return Err("gender must be m/f".to_owned()),
        };
        Ok(Self {
            id: id.to_owned(),
            texture,
            name: s("name"),
            story_key: s("storylangkey"),
            chance: o.get("chance").and_then(Value::as_f64).unwrap_or(0.0),
            citizen_suffix: s("citizensuffix"),
            recruit_cost,
            female,
            voice_profile: o
                .get("voiceprofile")
                .and_then(Value::as_i64)
                .and_then(|v| u32::try_from(v).ok()),
            primary_skill: skill("primaryskill")?,
            secondary_skill: skill("secondaryskill")?,
        })
    }

    /// The skill levels `applyToVisitor` adds: `0..20` to each given skill.
    pub fn skill_bonus(&self, rand: &mut dyn Rand) -> Vec<(&'static str, u32)> {
        [self.primary_skill, self.secondary_skill]
            .into_iter()
            .flatten()
            .map(|s| (s, rand.next_int(20)))
            .collect()
    }
}

#[derive(Debug, Clone, Default)]
pub struct CustomVisitors {
    pub visitors: Vec<CustomVisitor>,
    pub errors: Vec<(String, String)>,
}

impl CustomVisitors {
    pub fn from_json(files: &BTreeMap<String, Value>) -> Self {
        let mut out = Self::default();
        for (id, v) in files {
            match CustomVisitor::parse(id, v) {
                Ok(c) => out.visitors.push(c),
                Err(e) => out.errors.push((id.clone(), e)),
            }
        }
        out
    }

    /// `chanceCustomVisitors`: one `nextDouble` roll per visitor, in load order, until one hits.
    pub fn roll(&self, rand: &mut dyn Rand) -> Option<&CustomVisitor> {
        self.visitors.iter().find(|v| rand.next_double() < v.chance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rand::JavaRandom;
    use serde_json::json;

    #[test]
    fn parse_and_roll() {
        let v = CustomVisitor::parse(
            "m:x",
            &json!({"texture": "e99aad77-ecbb-47a7-9653-73ca110b1c6c", "gender": "female", "chance": 1.0,
                "recruitcost": "minecraft:piston", "recruitcostcount": 8, "primaryskill": "Agility"}),
        )
        .unwrap();
        assert_eq!(v.female, Some(true));
        assert_eq!(v.recruit_cost.as_ref().unwrap().count, 8);
        assert!(CustomVisitor::parse("m:y", &json!({"primaryskill": "Luck"})).is_err());
        assert!(CustomVisitor::parse("m:y", &json!({"gender": "x"})).is_err());
        let all = CustomVisitors {
            visitors: vec![v],
            errors: vec![],
        };
        let mut r = JavaRandom::new(1);
        assert!(all.roll(&mut r).is_some());
        let bonus = all.visitors[0].skill_bonus(&mut r);
        assert!(bonus.len() == 1 && bonus[0].1 < 20);
    }
}
