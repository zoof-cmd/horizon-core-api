//! Pure parts of wood/Axes and the persistent wood/Request envelope.
use mod_api::{Compound, Tag};

/// Reads must refuse unloaded positions instead of treating them as air.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeCell {
    Log(u32),
    LiveLeaves,
    Sapling,
    Torch,
    Other,
    Unloaded,
}
pub trait TreeView {
    fn cell(&self, pos: [i32; 3]) -> TreeCell;
    fn placed(&self, pos: [i32; 3]) -> bool;
    fn grown(&self, pos: [i32; 3]) -> bool;
    /// Original Trees also checks the canopy, structures and nearby hives.
    /// None means this protection cannot be established; never chop then.
    fn protections_clear(&self, logs: &[[i32; 3]]) -> Option<bool>;
}
#[derive(Debug, PartialEq, Eq)]
pub struct Tree {
    pub logs: Vec<[i32; 3]>,
    pub grown_by_player: bool,
}
pub fn inspect_tree(
    view: &impl TreeView,
    start: [i32; 3],
    started: bool,
) -> Result<Tree, &'static str> {
    use std::collections::{HashSet, VecDeque};
    let TreeCell::Log(species) = view.cell(start) else {
        return Err("not a log");
    };
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    let mut logs = Vec::new();
    while let Some(pos) = queue.pop_front() {
        logs.push(pos);
        if logs.len() > 400 {
            return Err("more than 400 logs");
        }
        for dx in -1i32..=1 {
            for dy in -1i32..=1 {
                for dz in -1i32..=1 {
                    let Some(x) = pos[0].checked_add(dx) else {
                        continue;
                    };
                    let Some(y) = pos[1].checked_add(dy) else {
                        continue;
                    };
                    let Some(z) = pos[2].checked_add(dz) else {
                        continue;
                    };
                    let next = [x, y, z];
                    if (i64::from(x) - i64::from(start[0])).abs() > 12
                        || (i64::from(z) - i64::from(start[2])).abs() > 12
                        || !seen.insert(next)
                    {
                        continue;
                    }
                    match view.cell(next) {
                        TreeCell::Unloaded => return Err("unloaded search block"),
                        TreeCell::Log(found) if found == species => queue.push_back(next),
                        _ => {}
                    }
                }
            }
        }
    }
    logs.sort_by_key(|p| (p[1], p[0], p[2]));
    let mut grown = false;
    let mut leaves = 0;
    for &pos in &logs {
        if view.placed(pos) {
            return Err("player-placed log");
        }
        grown |= view.grown(pos);
        for delta in [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ] {
            let Some(x) = pos[0].checked_add(delta[0]) else {
                return Err("position overflow");
            };
            let Some(y) = pos[1].checked_add(delta[1]) else {
                return Err("position overflow");
            };
            let Some(z) = pos[2].checked_add(delta[2]) else {
                return Err("position overflow");
            };
            let adjacent = [x, y, z];
            let cell = view.cell(adjacent);
            if cell == TreeCell::Unloaded {
                return Err("unloaded adjacent block");
            }
            if view.placed(adjacent) && !matches!(cell, TreeCell::Sapling | TreeCell::Torch) {
                return Err("player block beside tree");
            }
            if cell == TreeCell::LiveLeaves {
                leaves += 1;
            }
        }
    }
    if leaves < 4 && !started {
        return Err("too few live leaves");
    }
    if view.protections_clear(&logs) != Some(true) {
        return Err("tree protection unresolved or denied");
    }
    Ok(Tree {
        logs,
        grown_by_player: grown,
    })
}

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
    struct View {
        placed: bool,
        safety: Option<bool>,
    }
    impl TreeView for View {
        fn cell(&self, p: [i32; 3]) -> TreeCell {
            if p == [0, 0, 0] {
                TreeCell::Log(1)
            } else if [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].contains(&p) {
                TreeCell::LiveLeaves
            } else {
                TreeCell::Other
            }
        }
        fn placed(&self, p: [i32; 3]) -> bool {
            self.placed && p == [0, 0, 0]
        }
        fn grown(&self, _: [i32; 3]) -> bool {
            false
        }
        fn protections_clear(&self, _: &[[i32; 3]]) -> Option<bool> {
            self.safety
        }
    }
    #[test]
    fn rejects_player_blocks_and_unverified_protection() {
        assert!(
            inspect_tree(
                &View {
                    placed: true,
                    safety: Some(true)
                },
                [0, 0, 0],
                false
            )
            .is_err()
        );
        assert!(
            inspect_tree(
                &View {
                    placed: false,
                    safety: None
                },
                [0, 0, 0],
                false
            )
            .is_err()
        );
        assert_eq!(
            inspect_tree(
                &View {
                    placed: false,
                    safety: Some(true)
                },
                [0, 0, 0],
                false
            )
            .unwrap()
            .logs,
            vec![[0, 0, 0]]
        );
    }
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
