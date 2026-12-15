//! Happiness: `CitizenHappinessHandler` and its modifiers (`StaticHappinessModifier`,
//! `TimeBasedHappinessModifier`, `ExpirationBasedHappinessModifier`), plus the colony-wide
//! factors (`getSocialModifier`, `getGuardFactor`, `getFoodFactor`, `getMysticalSiteFactor`).
//!
//! Happiness is 0–10: the weighted mean of every modifier that is not neutral (factor 1),
//! times 10, raised by the `HAPPINESS` research effect. Values come from *functions* that look
//! at the citizen and colony ([`HappinessContext`]) or from fixed values (quest rewards,
//! raids, injuries).

use serde_json::{Value, json};

/// Modifier ids (`HappinessConstants`).
pub const HOMELESSNESS: &str = "homelessness";
pub const UNEMPLOYMENT: &str = "unemployment";
pub const HEALTH: &str = "health";
pub const IDLEATJOB: &str = "idleatjob";
pub const SCHOOL: &str = "school";
pub const MYSTICAL_SITE: &str = "mysticalsite";
pub const SECURITY: &str = "security";
pub const SOCIAL: &str = "social";
pub const SLEPTTONIGHT: &str = "slepttonight";
pub const FOOD: &str = "food";
pub const HADGREATFOOD: &str = "greatfood";
pub const DAMAGE: &str = "damage";
pub const DEATH: &str = "death";
pub const RAIDWITHOUTDEATH: &str = "raidwithoutdeath";
pub const QUEST: &str = "quest";

/// Happiness function keys (`HappinessRegistry.*_FUNCTION`).
pub mod functions {
    pub const SCHOOL: &str = "minecolonies:school";
    pub const SECURITY: &str = "minecolonies:security";
    pub const SOCIAL: &str = "minecolonies:social";
    pub const MYSTICAL_SITE: &str = "minecolonies:mystical";
    pub const HOUSING: &str = "minecolonies:housing";
    pub const UNEMPLOYMENT: &str = "minecolonies:unemployment";
    pub const HEALTH: &str = "minecolonies:health";
    pub const IDLEATJOB: &str = "minecolonies:idleatjob";
    pub const SLEPTTONIGHT: &str = "minecolonies:slepttonight";
    pub const FOOD: &str = "minecolonies:food";
}

/// Evaluates happiness functions for one citizen. Return `None` for an unknown key; the
/// modifier then keeps its last value, as in Java.
pub trait HappinessContext {
    fn function(&self, key: &str) -> Option<f64>;
    /// Strength of the `HAPPINESS` research effect.
    fn happiness_effect(&self) -> f64 {
        0.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Supplier {
    Static(f64),
    /// A function key and its last value.
    Dynamic {
        key: String,
        last: f64,
    },
}

impl Supplier {
    pub fn dynamic(key: &str) -> Self {
        Self::Dynamic {
            key: key.to_owned(),
            last: 0.0,
        }
    }

    fn value(&mut self, ctx: Option<&dyn HappinessContext>) -> f64 {
        match self {
            Self::Static(v) => *v,
            Self::Dynamic { key, last } => {
                if let Some(v) = ctx.and_then(|c| c.function(key)) {
                    *last = v;
                }
                *last
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModifierKind {
    Static,
    /// Gets worse the longer the factor stays below 1: after `days >= threshold` days the
    /// factor is multiplied by the last matching multiplier. `always_count` counts every day
    /// (`slepttonight`); otherwise only days with a factor below 1 count, and a good day resets.
    TimeBased {
        days: i32,
        thresholds: Vec<(i32, f64)>,
        always_count: bool,
    },
    /// Active for `period` days, then neutral.
    Expiration {
        days: i32,
        period: i32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Modifier {
    pub id: String,
    pub weight: f64,
    pub supplier: Supplier,
    pub kind: ModifierKind,
}

impl Modifier {
    pub fn fixed(id: &str, weight: f64, supplier: Supplier) -> Self {
        Self {
            id: id.to_owned(),
            weight,
            supplier,
            kind: ModifierKind::Static,
        }
    }

    pub fn time_based(id: &str, weight: f64, function: &str, thresholds: &[(i32, f64)]) -> Self {
        Self {
            id: id.to_owned(),
            weight,
            supplier: Supplier::dynamic(function),
            kind: ModifierKind::TimeBased {
                days: 0,
                thresholds: thresholds.to_vec(),
                always_count: false,
            },
        }
    }

    /// `ExpirationBasedHappinessModifier` with a fixed value, e.g. a quest reward.
    pub fn expiring(id: &str, weight: f64, value: f64, period: i32) -> Self {
        Self {
            id: id.to_owned(),
            weight,
            supplier: Supplier::Static(value),
            kind: ModifierKind::Expiration {
                days: period,
                period,
            },
        }
    }

    /// `getFactor`. With no context (Java: no citizen) the last cached value is used.
    pub fn factor(&mut self, ctx: Option<&dyn HappinessContext>) -> f64 {
        match &self.kind {
            ModifierKind::Expiration { days, period } if !(*days > 0 && days <= period) => 1.0,
            _ => {
                let base = self.supplier.value(ctx);
                match &self.kind {
                    ModifierKind::TimeBased {
                        days, thresholds, ..
                    } if base < 1.0 => thresholds
                        .iter()
                        .rfind(|(d, _)| days >= d)
                        .map_or(base, |(_, m)| base * m),
                    _ => base,
                }
            }
        }
    }

    pub fn days(&self) -> i32 {
        match self.kind {
            ModifierKind::Static => 0,
            ModifierKind::TimeBased { days, .. } | ModifierKind::Expiration { days, .. } => days,
        }
    }

    /// `ITimeBasedHappinessModifier.reset`.
    pub fn reset(&mut self) {
        match &mut self.kind {
            ModifierKind::Static => {}
            ModifierKind::TimeBased { days, .. } => *days = 0,
            ModifierKind::Expiration { days, period } => *days = *period,
        }
    }

    /// `dayEnd`.
    pub fn day_end(&mut self, ctx: &dyn HappinessContext) {
        let below = self.factor(Some(ctx)) < 1.0;
        match &mut self.kind {
            ModifierKind::Static => {}
            ModifierKind::TimeBased {
                days, always_count, ..
            } => {
                if *always_count || below {
                    *days += 1;
                } else {
                    *days = 0;
                }
            }
            ModifierKind::Expiration { days, .. } => {
                if *days > 0 {
                    *days -= 1;
                }
            }
        }
    }

    /// `write(compound, persist)`: with `persist == false` (network sync) time-based
    /// thresholds are included.
    pub fn to_json(&self, persist: bool) -> Value {
        let supplier = match &self.supplier {
            Supplier::Static(v) => json!({"Value": v}),
            Supplier::Dynamic { key, last } => json!({"id": key, "Value": last}),
        };
        let mut o = json!({"id": self.id, "weight": self.weight, "supplier": supplier});
        match &self.kind {
            ModifierKind::Static => o["modifier"] = json!("minecolonies:static"),
            ModifierKind::TimeBased {
                days, thresholds, ..
            } => {
                o["modifier"] = json!("minecolonies:time");
                o["day"] = json!(days);
                if !persist {
                    o["List"] = thresholds
                        .iter()
                        .map(|(d, v)| json!({"day": d, "Value": v}))
                        .collect();
                }
            }
            ModifierKind::Expiration { days, period } => {
                o["modifier"] = json!("minecolonies:expiration");
                o["day"] = json!(days);
                o["period"] = json!(period);
            }
        }
        o
    }
}

/// `CitizenHappinessHandler`.
#[derive(Debug, Clone, PartialEq)]
pub struct HappinessHandler {
    /// In insertion order; ids are unique (adding an id replaces the old modifier).
    pub modifiers: Vec<Modifier>,
    cached: Option<f64>,
}

/// The modifier ids that are saved and restored (`VALID_HAPPINESS_MODIFIERS`).
pub const VALID_MODIFIERS: [&str; 15] = [
    HOMELESSNESS,
    UNEMPLOYMENT,
    HEALTH,
    IDLEATJOB,
    SCHOOL,
    MYSTICAL_SITE,
    SECURITY,
    SOCIAL,
    SLEPTTONIGHT,
    FOOD,
    HADGREATFOOD,
    DAMAGE,
    DEATH,
    RAIDWITHOUTDEATH,
    QUEST,
];

impl Default for HappinessHandler {
    /// The modifiers every citizen starts with.
    fn default() -> Self {
        use functions as f;
        let mut h = Self {
            modifiers: Vec::new(),
            cached: None,
        };
        h.add(Modifier::fixed(SCHOOL, 1.0, Supplier::dynamic(f::SCHOOL)));
        h.add(Modifier::fixed(
            SECURITY,
            4.0,
            Supplier::dynamic(f::SECURITY),
        ));
        h.add(Modifier::fixed(SOCIAL, 2.0, Supplier::dynamic(f::SOCIAL)));
        h.add(Modifier::fixed(
            MYSTICAL_SITE,
            1.0,
            Supplier::dynamic(f::MYSTICAL_SITE),
        ));
        h.add(Modifier::fixed(FOOD, 3.0, Supplier::dynamic(f::FOOD)));
        h.add(Modifier::time_based(
            HOMELESSNESS,
            3.0,
            f::HOUSING,
            &[(7, 0.75), (14, 0.5)],
        ));
        h.add(Modifier::time_based(
            UNEMPLOYMENT,
            2.0,
            f::UNEMPLOYMENT,
            &[(7, 0.75), (14, 0.5)],
        ));
        h.add(Modifier::time_based(
            HEALTH,
            2.0,
            f::HEALTH,
            &[(7, 0.5), (14, 0.1)],
        ));
        h.add(Modifier::time_based(
            IDLEATJOB,
            1.0,
            f::IDLEATJOB,
            &[(7, 0.5), (14, 0.1)],
        ));
        let mut slept = Modifier::time_based(
            SLEPTTONIGHT,
            1.5,
            f::SLEPTTONIGHT,
            &[(0, 2.0), (2, 1.6), (3, 1.0)],
        );
        if let ModifierKind::TimeBased { always_count, .. } = &mut slept.kind {
            *always_count = true;
        }
        h.add(slept);
        h
    }
}

impl HappinessHandler {
    /// `addModifier`.
    pub fn add(&mut self, m: Modifier) {
        match self.modifiers.iter_mut().find(|x| x.id == m.id) {
            Some(x) => *x = m,
            None => self.modifiers.push(m),
        }
        self.cached = None;
    }

    pub fn get(&self, id: &str) -> Option<&Modifier> {
        self.modifiers.iter().find(|m| m.id == id)
    }

    /// `resetModifier`, e.g. `slepttonight` when the citizen sleeps.
    pub fn reset(&mut self, id: &str) {
        if let Some(m) = self.modifiers.iter_mut().find(|m| m.id == id) {
            m.reset();
            self.cached = None;
        }
    }

    /// `processDailyHappiness` without the chat interactions (the caller triggers
    /// `NO`/`DEMANDS` interactions from [`Self::complaints`]).
    pub fn day_end(&mut self, ctx: &dyn HappinessContext) {
        for m in &mut self.modifiers {
            m.day_end(ctx);
        }
        self.cached = None;
    }

    /// Modifiers currently below neutral, with their day counts, for complaint interactions.
    pub fn complaints(&mut self, ctx: &dyn HappinessContext) -> Vec<(String, i32)> {
        self.modifiers
            .iter_mut()
            .filter_map(|m| (m.factor(Some(ctx)) < 1.0).then(|| (m.id.clone(), m.days())))
            .collect()
    }

    /// Drops the cached value (Java recomputes after modifiers change or a day ends).
    pub fn invalidate(&mut self) {
        self.cached = None;
    }

    /// `getHappiness`: cached until a modifier changes or a day ends.
    ///
    pub fn happiness(&mut self, ctx: &dyn HappinessContext) -> f64 {
        if let Some(c) = self.cached {
            return c;
        }
        let mut total = 0.0;
        let mut weight = 0.0;
        for m in &mut self.modifiers {
            let f = m.factor(Some(ctx));
            if f == 1.0 {
                continue;
            }
            total += f * m.weight;
            weight += m.weight;
        }
        let result = total / weight * (1.0 + ctx.happiness_effect());
        // Java Math.min propagates NaN, unlike f64::min.
        let value = 10.0 * result;
        let h = if value.is_nan() { value } else { value.min(10.0) };
        self.cached = Some(h);
        h
    }

    pub fn to_json(&self, persist: bool) -> Value {
        Value::Array(self.modifiers.iter().map(|m| m.to_json(persist)).collect())
    }

    /// `read(compound, persist)`: known ids update the existing modifier (its thresholds are
    /// kept unless the data has them); other valid ids are restored as saved.
    pub fn read_json(&mut self, v: &Value) {
        for e in v.as_array().into_iter().flatten() {
            let Some(id) = e.get("id").and_then(Value::as_str) else {
                continue;
            };
            let existing = self.modifiers.iter().position(|m| m.id == id);
            if existing.is_none() && !VALID_MODIFIERS.contains(&id) {
                continue;
            }
            let Some(m) = parse_modifier(e, existing.map(|i| &self.modifiers[i])) else {
                continue;
            };
            match existing {
                Some(i) => self.modifiers[i] = m,
                None => self.modifiers.push(m),
            }
        }
        self.cached = None;
    }
}

fn parse_modifier(e: &Value, old: Option<&Modifier>) -> Option<Modifier> {
    let id = e.get("id")?.as_str()?.to_owned();
    let weight = e.get("weight").and_then(Value::as_f64).unwrap_or(0.0);
    let s = e.get("supplier");
    let value = s
        .and_then(|s| s.get("Value"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let supplier = match s.and_then(|s| s.get("id")).and_then(Value::as_str) {
        Some(key) => Supplier::Dynamic {
            key: key.to_owned(),
            last: value,
        },
        None => Supplier::Static(value),
    };
    let day = e.get("day").and_then(Value::as_i64).unwrap_or(0) as i32;
    let kind = match e.get("modifier").and_then(Value::as_str)? {
        "minecolonies:static" => ModifierKind::Static,
        "minecolonies:expiration" => ModifierKind::Expiration {
            days: day,
            period: e.get("period").and_then(Value::as_i64).unwrap_or(0) as i32,
        },
        "minecolonies:time" => {
            let (old_thresholds, always) = match old.map(|m| &m.kind) {
                Some(ModifierKind::TimeBased {
                    thresholds,
                    always_count,
                    ..
                }) => (thresholds.clone(), *always_count),
                _ => (Vec::new(), id == SLEPTTONIGHT),
            };
            let thresholds = match e.get("List").and_then(Value::as_array) {
                Some(l) => l
                    .iter()
                    .map(|x| {
                        (
                            x.get("day").and_then(Value::as_i64).unwrap_or(0) as i32,
                            x.get("Value").and_then(Value::as_f64).unwrap_or(0.0),
                        )
                    })
                    .collect(),
                None => old_thresholds,
            };
            ModifierKind::TimeBased {
                days: day,
                thresholds,
                always_count: always,
            }
        }
        _ => return None,
    };
    Some(Modifier {
        id,
        weight,
        supplier,
        kind,
    })
}

/// Colony counts for [`social_factor`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SocialCounts {
    pub citizens: u32,
    pub unemployed_adults: u32,
    pub homeless: u32,
    pub sick: u32,
    /// Saturation ≤ 1.
    pub hungry: u32,
}

/// `getSocialModifier`: share of citizens without any of the four problems (each problem
/// counts separately, so this can go negative).
pub fn social_factor(c: SocialCounts) -> f64 {
    let total = f64::from(c.citizens);
    (total - f64::from(c.unemployed_adults + c.homeless + c.sick + c.hungry)) / total
}

/// `getGuardFactor`: guards per two thirds of the workers, at most 2.
pub fn guard_factor(guards: u32, others: u32) -> f64 {
    let g = f64::from(guards) + 1.0;
    let w = f64::from(others) + 1.0;
    (g / (w * 2.0 / 3.0)).min(2.0)
}

/// `getFoodFactor`: food diversity and quality against the home level, 1 (neutral) without a
/// home or a full food history.
pub fn food_factor(home_level: i32, full_history: bool, diversity: u32, quality: u32) -> f64 {
    if home_level == 0 || !full_history {
        return 1.0;
    }
    let h = f64::from(home_level);
    let d = (f64::from(diversity) / h).min(5.0);
    let q = (f64::from(quality) / (h - 2.0).max(1.0)).min(5.0);
    (d + q) / 2.0
}

/// `getMysticalSiteFactor`.
pub fn mystical_site_factor(max_mystical_site_level: i32) -> f64 {
    (f64::from(max_mystical_site_level) / 2.0).max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct Ctx(HashMap<&'static str, f64>);
    impl HappinessContext for Ctx {
        fn function(&self, key: &str) -> Option<f64> {
            self.0.get(key).copied()
        }
    }

    fn neutral() -> Ctx {
        use functions as f;
        Ctx(HashMap::from([
            (f::SCHOOL, 1.0),
            (f::SECURITY, 1.0),
            (f::SOCIAL, 1.0),
            (f::MYSTICAL_SITE, 1.0),
            (f::FOOD, 1.0),
            (f::HOUSING, 1.0),
            (f::UNEMPLOYMENT, 1.0),
            (f::HEALTH, 1.0),
            (f::IDLEATJOB, 1.0),
            (f::SLEPTTONIGHT, 1.0),
        ]))
    }

    #[test]
    fn weighted_mean() {
        let mut h = HappinessHandler::default();
        let mut ctx = neutral();
        assert!(h.happiness(&ctx).is_nan());
        h.invalidate();
        // Homeless (0 * 3) and great security (2 * 4): (0 + 8) / 7 * 10.
        ctx.0.insert(functions::HOUSING, 0.0);
        ctx.0.insert(functions::SECURITY, 2.0);
        assert_eq!(h.happiness(&ctx), 10.0); // 8 / 7 * 10, capped
        h.invalidate();
        ctx.0.insert(functions::HOUSING, 0.5);
        ctx.0.insert(functions::SECURITY, 1.2);
        assert!((h.happiness(&ctx) - (1.5 + 4.8) / 7.0 * 10.0).abs() < 1e-9);
        h.invalidate();
        ctx.0.insert(functions::HOUSING, 0.0);
        ctx.0.insert(functions::SECURITY, 1.0);
        assert_eq!(h.happiness(&ctx), 0.0);
    }

    #[test]
    fn time_based_worsens() {
        let mut h = HappinessHandler::default();
        let mut ctx = neutral();
        ctx.0.insert(functions::UNEMPLOYMENT, 0.5);
        for _ in 0..7 {
            h.day_end(&ctx);
        }
        let m = h
            .modifiers
            .iter_mut()
            .find(|m| m.id == UNEMPLOYMENT)
            .unwrap();
        assert_eq!(m.days(), 7);
        assert_eq!(m.factor(Some(&ctx)), 0.375);
        // A good day resets the count.
        ctx.0.insert(functions::UNEMPLOYMENT, 1.0);
        h.day_end(&ctx);
        assert_eq!(h.get(UNEMPLOYMENT).unwrap().days(), 0);
    }

    #[test]
    fn sleep_and_expiry() {
        let mut h = HappinessHandler::default();
        let mut ctx = neutral();
        ctx.0.insert(functions::SLEPTTONIGHT, 0.5);
        let f = |h: &mut HappinessHandler, ctx: &Ctx| {
            h.modifiers
                .iter_mut()
                .find(|m| m.id == SLEPTTONIGHT)
                .unwrap()
                .factor(Some(ctx))
        };
        assert_eq!(f(&mut h, &ctx), 1.0);
        h.day_end(&ctx);
        h.day_end(&ctx);
        assert_eq!(f(&mut h, &ctx), 0.8);
        h.day_end(&ctx);
        assert_eq!(f(&mut h, &ctx), 0.5);
        h.reset(SLEPTTONIGHT);
        assert_eq!(f(&mut h, &ctx), 1.0);

        h.add(Modifier::expiring(QUEST, 2.0, 2.0, 2));
        let q = |h: &mut HappinessHandler| {
            h.modifiers
                .iter_mut()
                .find(|m| m.id == QUEST)
                .unwrap()
                .factor(None)
        };
        assert_eq!(q(&mut h), 2.0);
        h.day_end(&ctx);
        assert_eq!(q(&mut h), 2.0);
        h.day_end(&ctx);
        assert_eq!(q(&mut h), 1.0);
    }

    #[test]
    fn save_load() {
        let mut h = HappinessHandler::default();
        let ctx = neutral();
        h.add(Modifier::expiring(DAMAGE, 2.0, 0.0, 1));
        let mut c = neutral();
        c.0.insert(functions::HEALTH, 0.5);
        h.day_end(&c);
        let saved = h.to_json(true);
        let mut loaded = HappinessHandler::default();
        loaded.read_json(&saved);
        assert_eq!(loaded.modifiers, h.modifiers);
        assert!(loaded.happiness(&ctx).is_nan());
        assert!(h.happiness(&ctx).is_nan());
        loaded.invalidate();
        h.invalidate();
        assert_eq!(loaded.happiness(&c), h.happiness(&c));
    }

    #[test]
    fn colony_factors() {
        assert_eq!(guard_factor(0, 2), 0.5);
        assert_eq!(guard_factor(10, 2), 2.0);
        assert_eq!(food_factor(0, true, 9, 9), 1.0);
        assert_eq!(food_factor(2, true, 4, 3), (2.0 + 3.0) / 2.0);
        assert_eq!(mystical_site_factor(0), 1.0);
        let s = SocialCounts {
            citizens: 10,
            unemployed_adults: 1,
            homeless: 1,
            ..Default::default()
        };
        assert_eq!(social_factor(s), 0.8);
    }
}
