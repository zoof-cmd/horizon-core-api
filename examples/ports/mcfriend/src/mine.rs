//! `СвояШахта` staircase and expedition state. World digging is not yet connected.
use mod_api::{Compound, Tag};
use std::collections::HashSet;

pub type Pos = [i32; 3];

/// `СвояШахта.норма`, including the original rounding and level bounds.
pub fn quota(level: i32, last: i32) -> i32 {
    if last <= 1 {
        return 32;
    }
    let level = level.clamp(1, last);
    8 + (24.0 * f64::from(level - 1) / f64::from(last - 1)).round() as i32
}

/// The saved trip retains fields this slice does not yet interpret.
#[derive(Clone)]
pub struct MineTrip {
    tag: Compound,
}

impl MineTrip {
    pub fn new(owner: u128, now: i64, amount: i32, following: bool, has_mine: bool) -> Self {
        let amount = amount.max(1);
        let shares = (0..3)
            .map(|i| amount / 3 + i32::from(i < amount % 3))
            .collect();
        let mut tag = Compound::new();
        tag.insert(
            "owner".into(),
            Tag::IntArray([96, 64, 32, 0].map(|s| (owner >> s) as i32).to_vec()),
        );
        tag.insert("start".into(), Tag::Long(now));
        tag.insert("quota".into(), Tag::Int(amount));
        tag.insert("share".into(), Tag::IntArray(shares));
        tag.insert("got".into(), Tag::IntArray(vec![0; 3]));
        tag.insert("kinds".into(), Tag::IntArray(vec![0; 21]));
        tag.insert(
            "step".into(),
            Tag::String(if has_mine { "ВНИЗ" } else { "МЕСТО" }.into()),
        );
        tag.insert("follow".into(), Tag::Byte(i8::from(following)));
        tag.insert("quit".into(), Tag::String("".into()));
        tag.insert("notBefore".into(), Tag::Long(-1));
        tag.insert("guest".into(), Tag::Byte(0));
        tag.insert("scared".into(), Tag::Int(0));
        tag.insert("upself".into(), Tag::Byte(0));
        Self { tag }
    }

    pub fn load(tag: Compound) -> Self {
        Self { tag }
    }

    pub fn save(&self) -> Compound {
        self.tag.clone()
    }

    pub fn active(&self) -> bool {
        !matches!(self.tag.get(&"step".into()), Some(Tag::String(step)) if step.to_string_lossy() == "ПРИ_ВСТРЕЧЕ")
    }
}

#[derive(Default)]
pub struct MineTrail {
    entrance: Option<Pos>,
    steps: Vec<Pos>,
    floors: HashSet<Pos>,
    own: HashSet<Pos>,
    places: HashSet<Pos>,
}

impl MineTrail {
    /// Read the Java `СвояШахта` fields; derived lookup sets are reconstructed.
    pub fn load(root: &Compound) -> Self {
        let Some(Tag::Compound(tag)) = root.get(&"СвояШахта".into()) else {
            return Self::default();
        };
        let Some(Tag::Long(entry)) = tag.get(&"entry".into()) else {
            return Self::default();
        };
        let mut trail = Self::default();
        trail.entrance = Some(crate::state::unpack(*entry));
        if let Some(Tag::LongArray(steps)) = tag.get(&"steps".into()) {
            for &step in steps {
                let pos = crate::state::unpack(step);
                if let Some((floor, head, above)) = cells(pos) {
                    trail.insert(pos, floor, head, above);
                }
            }
        }
        if trail.steps.is_empty() {
            let _ = trail.add(crate::state::unpack(*entry));
        }
        trail
    }

    /// Update just the trail fields; the trip, floors and unknown fields survive.
    pub fn save(&self, root: &mut Compound) {
        let mut tag = match root.get(&"СвояШахта".into()) {
            Some(Tag::Compound(tag)) => tag.clone(),
            _ => Compound::new(),
        };
        if let Some(entry) = self.entrance {
            tag.insert("entry".into(), Tag::Long(crate::state::pack(entry)));
            tag.insert(
                "steps".into(),
                Tag::LongArray(self.steps.iter().copied().map(crate::state::pack).collect()),
            );
        } else {
            tag.remove(&"entry".into());
            tag.remove(&"steps".into());
        }
        root.insert("СвояШахта".into(), Tag::Compound(tag));
    }

    pub fn establish(&mut self, entrance: Pos) -> bool {
        let Some((floor, head, above)) = cells(entrance) else {
            return false;
        };
        *self = Self::default();
        self.entrance = Some(entrance);
        self.insert(entrance, floor, head, above);
        true
    }

    pub fn add(&mut self, feet: Pos) -> bool {
        if self.entrance.is_none() {
            return false;
        }
        let Some((floor, head, above)) = cells(feet) else {
            return false;
        };
        self.insert(feet, floor, head, above);
        true
    }

    fn insert(&mut self, feet: Pos, floor: Pos, head: Pos, above: Pos) {
        self.steps.push(feet);
        self.places.insert(feet);
        self.floors.insert(floor);
        self.own.extend([feet, head, above]);
    }

    pub fn is_place(&self, pos: Pos) -> bool {
        self.places.contains(&pos)
    }
    pub fn is_floor(&self, pos: Pos) -> bool {
        self.floors.contains(&pos)
    }
    pub fn is_own(&self, pos: Pos) -> bool {
        self.own.contains(&pos)
    }
    pub fn steps(&self) -> &[Pos] {
        &self.steps
    }
}

fn cells([x, y, z]: Pos) -> Option<(Pos, Pos, Pos)> {
    Some((
        [x, y.checked_sub(1)?, z],
        [x, y.checked_add(1)?, z],
        [x, y.checked_add(2)?, z],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quota_matches_original_boundaries_and_rounding() {
        assert_eq!(quota(0, 10), 8);
        assert_eq!(quota(10, 10), 32);
        assert_eq!(quota(5, 10), 19);
        assert_eq!(quota(1, 1), 32);
    }

    #[test]
    fn trip_distributes_quota_and_preserves_unknown_fields() {
        let trip = MineTrip::new(0x1234, 55, 8, true, false);
        let mut tag = trip.save();
        assert_eq!(
            tag.get(&"share".into()),
            Some(&Tag::IntArray(vec![3, 3, 2]))
        );
        assert_eq!(tag.get(&"step".into()), Some(&Tag::String("МЕСТО".into())));
        tag.insert("future".into(), Tag::Int(42));
        let trip = MineTrip::load(tag.clone());
        assert!(trip.active());
        assert_eq!(trip.save(), tag);
    }

    #[test]
    fn trail_round_trips_without_erasing_existing_trip() {
        let mut root = Compound::new();
        let mut other = Compound::new();
        other.insert(
            "trip".into(),
            Tag::Compound(MineTrip::new(9, 0, 8, false, false).save()),
        );
        root.insert("СвояШахта".into(), Tag::Compound(other));
        let mut original = MineTrail::default();
        assert!(original.establish([-2, 60, 3]));
        assert!(original.add([-1, 59, 3]));
        original.save(&mut root);
        let restored = MineTrail::load(&root);
        assert_eq!(restored.steps(), original.steps());
        assert!(restored.is_floor([-1, 58, 3]));
        assert!(
            matches!(root.get(&"СвояШахта".into()), Some(Tag::Compound(tag)) if tag.contains_key(&"trip".into()))
        );
    }
    #[test]
    fn tracks_feet_floor_and_three_tall_tunnel() {
        let mut mine = MineTrail::default();
        assert!(!mine.add([0, 50, 0]));
        assert!(mine.establish([2, 50, 3]));
        assert!(mine.add([3, 49, 3]));
        assert_eq!(mine.steps(), &[[2, 50, 3], [3, 49, 3]]);
        assert!(mine.is_floor([3, 48, 3]));
        assert!(mine.is_place([3, 49, 3]));
        assert!(mine.is_own([3, 51, 3]));
        assert!(!mine.is_own([3, 48, 3]));
    }

    #[test]
    fn rejects_overflow_without_destroying_existing_mine() {
        let mut mine = MineTrail::default();
        assert!(mine.establish([0, 60, 0]));
        assert!(!mine.establish([0, i32::MAX, 0]));
        assert!(!mine.add([0, i32::MIN, 0]));
        assert_eq!(mine.steps(), &[[0, 60, 0]]);
    }
}
