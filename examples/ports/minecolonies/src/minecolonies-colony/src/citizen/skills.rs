//! Skills, experience and levels: `Skill`, `CitizenSkillHandler`, `ExperienceUtils`, and the
//! XP split of `CitizenExperienceHandler.addExperience`.

use minecolonies_data::rand::Rand;
use serde_json::{Value, json};

/// `CitizenConstants.MAX_CITIZEN_LEVEL`.
pub const MAX_CITIZEN_LEVEL: i32 = 99;
/// `Constants.MAX_BUILDING_LEVEL`.
pub const MAX_BUILDING_LEVEL: f64 = 5.0;
/// Share of XP that goes to (or is taken from) the related skills of the primary skill, in %.
pub const PRIMARY_DEPENDENCY_SHARE: f64 = 10.0;
pub const SECONDARY_DEPENDENCY_SHARE: f64 = 5.0;

/// `Skill`, in enum order (the order is saved as the skill's ordinal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Skill {
    Athletics,
    Dexterity,
    Strength,
    Agility,
    Stamina,
    Mana,
    Adaptability,
    Focus,
    Creativity,
    Knowledge,
    Intelligence,
}

impl Skill {
    pub const ALL: [Skill; 11] = [
        Skill::Athletics,
        Skill::Dexterity,
        Skill::Strength,
        Skill::Agility,
        Skill::Stamina,
        Skill::Mana,
        Skill::Adaptability,
        Skill::Focus,
        Skill::Creativity,
        Skill::Knowledge,
        Skill::Intelligence,
    ];

    pub fn name(self) -> &'static str {
        minecolonies_data::visitors::SKILLS[self as usize]
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }

    pub fn from_ordinal(i: usize) -> Option<Self> {
        Self::ALL.get(i).copied()
    }

    /// The skill that gains some XP along with this one.
    pub fn complimentary(self) -> Option<Skill> {
        use Skill::*;
        Some(match self {
            Athletics => Strength,
            Dexterity => Agility,
            Strength => Athletics,
            Agility => Dexterity,
            Stamina => Knowledge,
            Mana => Focus,
            Adaptability => Creativity,
            Focus => Mana,
            Creativity => Adaptability,
            Knowledge => Stamina,
            Intelligence => return None,
        })
    }

    /// The skill that loses some XP when this one gains.
    pub fn adverse(self) -> Option<Skill> {
        use Skill::*;
        Some(match self {
            Athletics => Dexterity,
            Dexterity => Athletics,
            Strength => Agility,
            Agility => Strength,
            Stamina => Mana,
            Mana => Stamina,
            Adaptability => Focus,
            Focus => Adaptability,
            Creativity => Knowledge,
            Knowledge => Creativity,
            Intelligence => return None,
        })
    }
}

/// `ExperienceUtils.getXPNeededForNextLevel`.
pub fn xp_for_next_level(level: i32) -> f64 {
    if level <= 0 {
        return 1.0;
    }
    let l = f64::from(level);
    let cube = level.wrapping_mul(level).wrapping_mul(level);
    (1.0 + 5.0 * l + 0.005 * f64::from(cube)).max(1.0)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkillData {
    pub level: i32,
    /// XP towards the next level.
    pub experience: f64,
}

/// The citizen's home, as far as XP caps go: `None` when homeless.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Home {
    /// `getBuildingLevelEquivalent`.
    pub level: f64,
    pub max_level: f64,
}

/// What happened to levels, so the caller can play effects and tell the job (`levelUp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LevelChange {
    pub levels_gained: i32,
    pub levels_lost: i32,
}

/// `CitizenSkillHandler`.
#[derive(Debug, Clone, PartialEq)]
pub struct Skills {
    pub skills: [SkillData; 11],
}

impl Default for Skills {
    fn default() -> Self {
        Self {
            skills: [SkillData {
                level: 1,
                experience: 0.0,
            }; 11],
        }
    }
}

impl Skills {
    pub fn get(&self, s: Skill) -> SkillData {
        self.skills[s as usize]
    }

    pub fn level(&self, s: Skill) -> i32 {
        self.skills[s as usize].level
    }

    /// `init(levelCap)`: every skill at a random level in `1..levelCap` (1 if the cap is ≤ 1).
    pub fn init(level_cap: i32, rand: &mut dyn Rand) -> Self {
        let mut s = Self::default();
        if level_cap > 1 {
            for d in &mut s.skills {
                d.level = rand.next_int((level_cap - 1) as u32) as i32 + 1;
            }
        }
        s
    }

    /// `init(colony, parentA, parentB, rand)`: a child's skills. `level_cap` is the colony's
    /// overall happiness; the role models are the parents, or random citizens for a missing
    /// parent. 25–49 bonus points are split by the role models' combined levels per skill.
    pub fn init_child(level_cap: i32, a: &Skills, b: &Skills, rand: &mut dyn Rand) -> Self {
        let mut s = Self::init(level_cap, rand);
        let bonus = f64::from(25 + rand.next_int(25) as i32);
        let total: i32 = Skill::ALL.iter().map(|&k| a.level(k) + b.level(k)).sum();
        for k in Skill::ALL {
            let both = f64::from(a.level(k) + b.level(k));
            s.skills[k as usize].level += (both / f64::from(total) * bonus) as i32;
        }
        s
    }

    /// `incrementLevel`: clamped to `1..=99`.
    pub fn increment_level(&mut self, s: Skill, by: i32) {
        let d = &mut self.skills[s as usize];
        d.level = d.level.wrapping_add(by).clamp(1, MAX_CITIZEN_LEVEL);
    }

    /// `addXpToSkill`. Levels stop at `(home level + 1) * 10` while the home can still be
    /// upgraded (or the citizen is homeless), and at 99. As in Java the cap is checked before
    /// the grant, so one very large grant can pass it; loading clamps to 99.
    pub fn add_xp(&mut self, s: Skill, xp: f64, home: Option<Home>) -> LevelChange {
        let (hut, hut_max) = home.map_or((0.0, MAX_BUILDING_LEVEL), |h| (h.level, h.max_level));
        let d = &mut self.skills[s as usize];
        if ((hut < hut_max || hut_max < MAX_BUILDING_LEVEL)
            && (hut + 1.0) * 10.0 <= f64::from(d.level))
            || d.level >= MAX_CITIZEN_LEVEL
        {
            return LevelChange::default();
        }
        let start = d.level;
        let sum = d.experience + xp;
        let mut left = if sum.is_nan() { sum } else { sum.min(f64::MAX) };
        while left > 0.0 {
            let next = xp_for_next_level(d.level);
            if next > left {
                d.experience = left;
                break;
            }
            left -= next;
            d.level += 1;
        }
        LevelChange {
            levels_gained: d.level - start,
            levels_lost: 0,
        }
    }

    /// `removeXpFromSkill`: can drop levels, never below 1.
    pub fn remove_xp(&mut self, s: Skill, xp: f64) -> LevelChange {
        let d = &mut self.skills[s as usize];
        let start = d.level;
        let mut left = xp;
        while left > 0.0 {
            if d.experience >= left || d.level <= 1 {
                let remaining = d.experience - left;
                d.experience = if remaining.is_nan() { remaining } else { remaining.max(0.0) };
                break;
            }
            left -= d.experience;
            d.experience = xp_for_next_level(d.level - 1);
            d.level -= 1;
        }
        LevelChange {
            levels_gained: 0,
            levels_lost: start - d.level,
        }
    }

    /// `tryLevelUpIntelligence`: with `chance` % success; on success adds 10 XP to
    /// intelligence unless it is already at `happiness * 9`.
    pub fn try_level_up_intelligence(
        &mut self,
        rand: &mut dyn Rand,
        chance: f64,
        happiness: f64,
        home: Option<Home>,
    ) -> bool {
        if !(rand.next_double() * 100.0 < chance) {
            return false;
        }
        if self.level(Skill::Intelligence) < happiness as i32 * 9 {
            self.add_xp(Skill::Intelligence, 10.0, home);
        }
        true
    }

    pub fn total_xp(&self) -> f64 {
        self.skills.iter().map(|d| d.experience).sum()
    }

    /// `CitizenSkillHandler.write`: `{"levelMap": [{"skill": ordinal, "level", "experience"}]}`
    /// (key names as in Java's NBT; the platform converts to NBT).
    pub fn to_json(&self) -> Value {
        let list: Vec<Value> = Skill::ALL
            .iter()
            .map(|&s| {
                let d = self.get(s);
                json!({"skill": s as usize, "level": d.level, "experience": d.experience})
            })
            .collect();
        json!({ "levelMap": list })
    }

    /// `read`: levels clamped to `1..=99`; unknown ordinals are ignored.
    pub fn from_json(v: &Value) -> Self {
        let mut s = Self::default();
        for e in v
            .get("levelMap")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(k) = e
                .get("skill")
                .and_then(Value::as_u64)
                .and_then(|i| Skill::from_ordinal(i as usize))
            else {
                continue;
            };
            let level = e.get("level").and_then(Value::as_i64).unwrap_or(0);
            s.skills[k as usize] = SkillData {
                level: level.clamp(1, i64::from(MAX_CITIZEN_LEVEL)) as i32,
                experience: e.get("experience").and_then(Value::as_f64).unwrap_or(0.0),
            };
        }
        s
    }
}

/// Inputs of `CitizenExperienceHandler.addExperience`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkXp {
    /// The workplace's level equivalent.
    pub work_building_level: f64,
    pub home: Option<Home>,
    pub saturation: f64,
    /// Strength of the `LEVELING` research effect.
    pub leveling_effect: f64,
    pub primary: Skill,
    pub secondary: Skill,
}

impl Skills {
    /// `CitizenExperienceHandler.addExperience`: XP from work. Scaled by the work and home
    /// building levels, intelligence and research; none while starving. The primary skill gets
    /// it all, the secondary half; related skills gain, opposite skills lose a share.
    pub fn add_work_xp(&mut self, xp: f64, w: &WorkXp) -> LevelChange {
        let hut = w.home.map_or(0.0, |h| h.level);
        let mut local = xp * (1.0 + (w.work_building_level + hut) / 10.0);
        local += local * (f64::from(self.level(Skill::Intelligence)) / 100.0);
        if w.saturation <= 0.0 {
            return LevelChange::default();
        }
        local *= 1.0 + w.leveling_effect;
        let mut change = LevelChange::default();
        let mut add = |c: LevelChange| {
            change.levels_gained += c.levels_gained;
            change.levels_lost += c.levels_lost;
        };
        for (skill, amount, share) in [
            (w.primary, local, PRIMARY_DEPENDENCY_SHARE),
            (w.secondary, local / 2.0, SECONDARY_DEPENDENCY_SHARE),
        ] {
            add(self.add_xp(skill, amount, w.home));
            let part = local / (100.0 / share);
            if let Some(c) = skill.complimentary() {
                add(self.add_xp(c, part, w.home));
            }
            if let Some(a) = skill.adverse() {
                add(self.remove_xp(a, part));
            }
        }
        change
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;

    #[test]
    fn xp_curve() {
        assert_eq!(xp_for_next_level(0), 1.0);
        assert_eq!(xp_for_next_level(1), 6.005);
        assert_eq!(xp_for_next_level(10), 56.0);
        assert_eq!(xp_for_next_level(98), 1.0 + 490.0 + 0.005 * 941_192.0);
        let cube = 2000_i32.wrapping_mul(2000).wrapping_mul(2000);
        assert_eq!(xp_for_next_level(2000), (1.0 + 10_000.0 + 0.005 * f64::from(cube)).max(1.0));
    }

    #[test]
    fn nan_xp_does_not_turn_into_maximum_experience() {
        let mut skills = Skills::default();
        skills.skills[Skill::Mana as usize].experience = f64::NAN;
        assert_eq!(skills.add_xp(Skill::Mana, 10.0, None).levels_gained, 0);
        assert!(skills.get(Skill::Mana).experience.is_nan());
        let mut random = JavaRandom::new(1);
        assert!(!skills.try_level_up_intelligence(&mut random, f64::NAN, 10.0, None));
    }

    #[test]
    fn levels_and_caps() {
        let mut s = Skills::default();
        let home = Some(Home {
            level: 1.0,
            max_level: 5.0,
        });
        // 6.005 for level 1→2, 11.04 for 2→3.
        let c = s.add_xp(Skill::Strength, 6.005 + 11.04 + 1.0, home);
        assert_eq!(c.levels_gained, 2);
        assert_eq!(s.level(Skill::Strength), 3);
        assert!((s.get(Skill::Strength).experience - 1.0).abs() < 1e-9);
        // Level-1 home: capped at 20 (the cap is checked before each grant, so XP arrives in
        // small portions as in play).
        for _ in 0..10_000 {
            s.add_xp(Skill::Strength, 5.0, home);
        }
        assert_eq!(s.level(Skill::Strength), 20);
        // Max-level home: up to 99.
        let top = Some(Home {
            level: 5.0,
            max_level: 5.0,
        });
        for _ in 0..100_000 {
            s.add_xp(Skill::Strength, 5.0, top);
        }
        assert_eq!(s.level(Skill::Strength), 99);
        // Losing XP drops levels.
        let mut t = Skills::default();
        t.add_xp(Skill::Mana, 6.005 + 2.0, top);
        let c = t.remove_xp(Skill::Mana, 3.0);
        assert_eq!((t.level(Skill::Mana), c.levels_lost), (1, 1));
        assert!((t.get(Skill::Mana).experience - 5.005).abs() < 1e-9);
    }

    #[test]
    fn work_xp_split() {
        let mut s = Skills::default();
        let w = WorkXp {
            work_building_level: 0.0,
            home: None,
            saturation: 10.0,
            leveling_effect: 0.0,
            primary: Skill::Strength,
            secondary: Skill::Focus,
        };
        s.add_work_xp(2.0, &w);
        // Intelligence 1: x1.01.
        assert!((s.get(Skill::Strength).experience - 2.02).abs() < 1e-9);
        assert!((s.get(Skill::Focus).experience - 1.01).abs() < 1e-9);
        assert!((s.get(Skill::Athletics).experience - 0.202).abs() < 1e-9);
        assert!((s.get(Skill::Mana).experience - 0.101).abs() < 1e-9);
        let hungry = WorkXp {
            saturation: 0.0,
            ..w
        };
        let before = s.clone();
        s.add_work_xp(5.0, &hungry);
        assert_eq!(s, before);
    }

    #[test]
    fn init_and_save() {
        let mut r = JavaRandom::new(3);
        let a = Skills::init(10, &mut r);
        assert!(a.skills.iter().all(|d| (1..10).contains(&d.level)));
        let b = Skills::init(10, &mut r);
        let child = Skills::init_child(5, &a, &b, &mut r);
        let gained: i32 = child.skills.iter().map(|d| d.level).sum::<i32>();
        assert!(gained >= 11 + 25 - 11, "{gained}");
        assert_eq!(Skills::from_json(&child.to_json()), child);
        assert_eq!(Skill::from_name("Mana"), Some(Skill::Mana));
    }
}
