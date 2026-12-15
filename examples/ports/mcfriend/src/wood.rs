//! Pure parts of wood/Axes and the persistent wood/Request envelope.
use mod_api::{Compound, Tag};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxeMaterial {
    Wood,
    Stone,
    Gold,
    Iron,
    Diamond,
    Other,
}
impl AxeMaterial {
    pub fn tier(self) -> i32 {
        match self {
            Self::Wood => 1,
            Self::Stone | Self::Gold => 2,
            Self::Iron => 3,
            Self::Diamond => 4,
            Self::Other => 5,
        }
    }
}
/// `Axes.сколько`: skill tiers 4 and 5 accept only the original choices.
pub fn amount(tier: i32, selected: i32) -> i32 {
    if tier < 4 {
        if tier >= 2 { 32 } else { 16 }
    } else if matches!(selected, 16 | 32 | 64) || tier >= 5 && selected == 128 {
        selected
    } else {
        32
    }
}
/// Caller supplies vanilla's effective speed and already-resolved Efficiency
/// bonus; do not infer item class, tool durability or enchantments from an ID.
pub fn rank(material: Option<AxeMaterial>, vanilla_speed: f64, efficiency: f64) -> i32 {
    let Some(material) = material else { return 0 };
    let speed = if vanilla_speed > 1.0 {
        vanilla_speed + efficiency
    } else {
        vanilla_speed
    };
    let speed = (speed * 10.0 + 0.5).floor() as i64;
    let speed = speed.min(499) as i32;
    (if material == AxeMaterial::Gold {
        1
    } else {
        500
    }) + speed
}

const STEPS: [&str; 14] = [
    "ТОПОР",
    "ИСКАТЬ",
    "СПРОСИТЬ",
    "ИДТИ",
    "РУБИТЬ",
    "СПУСК",
    "ОТДАТЬ",
    "СУНДУК",
    "ПРЯТАТЬСЯ",
    "ДОЛОЖИТЬ",
    "ПРИ_ВСТРЕЧЕ",
    "МЕСТО",
    "ЖДАТЬ",
    "КРАФТ",
];

/// Preserves every Request.save field and unknown future fields without
/// inventing gameplay state. `from` and `who` retain the original NBT types.
#[derive(Clone)]
pub struct Request {
    tag: Compound,
}
impl Request {
    pub fn new(who: u128, from: i64) -> Self {
        let mut tag = Compound::new();
        tag.insert(
            "who".into(),
            Tag::IntArray([96, 64, 32, 0].map(|s| (who >> s) as i32).to_vec()),
        );
        tag.insert("from".into(), Tag::Long(from));
        tag.insert("step".into(), Tag::String("ТОПОР".into()));
        tag.insert("until".into(), Tag::Long(-1));
        tag.insert("waitDown".into(), Tag::Long(-1));
        tag.insert("notBefore".into(), Tag::Long(-1));
        tag.insert("yourShare".into(), Tag::Int(-1));
        Self { tag }
    }
    pub fn load(mut tag: Compound) -> Self {
        let valid = matches!(tag.get(&"step".into()), Some(Tag::String(s)) if STEPS.contains(&s.to_string_lossy().as_str()));
        if !valid {
            tag.insert("step".into(), Tag::String("ИСКАТЬ".into()));
        }
        Self { tag }
    }
    pub fn save(&self) -> Compound {
        self.tag.clone()
    }
    pub fn active(&self) -> bool {
        match self.tag.get(&"step".into()) {
            Some(Tag::String(s)) => !matches!(
                s.to_string_lossy().as_str(),
                "ДОЛОЖИТЬ" | "ПРИ_ВСТРЕЧЕ" | "МЕСТО"
            ),
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn axe_limits_match_tiers() {
        assert_eq!(amount(1, 128), 16);
        assert_eq!(amount(2, 128), 32);
        assert_eq!(amount(4, 128), 32);
        assert_eq!(amount(5, 128), 128);
        assert_eq!(amount(4, 64), 64);
    }
    #[test]
    fn gold_comes_after_other_axes() {
        assert!(
            rank(Some(AxeMaterial::Gold), 12.0, 25.0) < rank(Some(AxeMaterial::Wood), 2.0, 0.0)
        );
        assert_eq!(rank(None, 0.0, 0.0), 0);
    }
}
