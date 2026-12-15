//! `СвояШахта` staircase bookkeeping. World digging is not yet connected.
use std::collections::HashSet;

pub type Pos = [i32; 3];

#[derive(Default)]
pub struct MineTrail {
    entrance: Option<Pos>,
    steps: Vec<Pos>,
    floors: HashSet<Pos>,
    own: HashSet<Pos>,
    places: HashSet<Pos>,
}

impl MineTrail {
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
