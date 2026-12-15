//! The bounded perception memory from task/Enemies.java.
//! No world scanning, target mutation or combat task is installed yet.
use std::collections::HashMap;

#[derive(Default)]
pub struct Enemies {
    seen: HashMap<u128, i64>,
    heard: HashMap<u128, i64>,
    first: HashMap<u128, i64>,
    now: i64,
}

impl Enemies {
    pub fn tick(&mut self, now: i64) {
        self.now = now;
        self.seen.retain(|_, time| now.saturating_sub(*time) <= 600);
        self.heard
            .retain(|_, time| now.saturating_sub(*time) <= 600);
        self.first
            .retain(|id, _| self.seen.contains_key(id) || self.heard.contains_key(id));
    }

    pub fn observe(&mut self, id: u128, seen: bool, heard: bool) {
        let was_known = self.immediate(id);
        if seen {
            self.seen.insert(id, self.now);
        }
        if heard {
            self.heard.insert(id, self.now);
        }
        if !was_known && self.immediate(id) {
            self.first.insert(id, self.now.saturating_sub(2));
        }
    }

    fn immediate(&self, id: u128) -> bool {
        [self.seen.get(&id), self.heard.get(&id)]
            .into_iter()
            .flatten()
            .any(|time| self.now.saturating_sub(*time) <= 200)
    }

    fn reacted(&self, id: u128) -> bool {
        self.first
            .get(&id)
            .is_none_or(|time| self.now.saturating_sub(*time) >= 4)
    }

    pub fn knows(&self, id: u128) -> bool {
        self.immediate(id) && self.reacted(id)
    }

    pub fn visible(&self, id: u128) -> bool {
        self.seen
            .get(&id)
            .is_some_and(|time| self.now.saturating_sub(*time) <= 5)
            && self.reacted(id)
    }

    pub fn nearest_visible(&self, candidates: &[(u128, f64)], radius: f64) -> Option<u128> {
        if !radius.is_finite() || radius < 0.0 {
            return None;
        }
        let mut closest = None;
        let mut best = radius * radius;
        for &(id, squared_distance) in candidates {
            if squared_distance.is_finite()
                && squared_distance >= 0.0
                && squared_distance <= best
                && self.visible(id)
            {
                best = squared_distance;
                closest = Some(id);
            }
        }
        closest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sight_has_reaction_delay_and_expires_before_memory() {
        let mut enemies = Enemies::default();
        enemies.tick(100);
        enemies.observe(1, true, false);
        assert!(!enemies.knows(1));
        enemies.tick(102);
        assert!(enemies.knows(1));
        assert!(enemies.visible(1));
        enemies.tick(106);
        assert!(!enemies.visible(1));
        assert!(enemies.knows(1));
        enemies.tick(301);
        assert!(!enemies.knows(1));
        assert!(enemies.seen.contains_key(&1));
        enemies.tick(701);
        assert!(!enemies.seen.contains_key(&1));
    }

    #[test]
    fn nearest_uses_visible_targets_and_radius() {
        let mut enemies = Enemies::default();
        enemies.tick(100);
        enemies.observe(1, true, false);
        enemies.observe(2, false, true);
        enemies.observe(3, true, false);
        enemies.tick(102);
        assert_eq!(
            enemies.nearest_visible(&[(1, 25.0), (2, 1.0), (3, 4.0)], 5.0),
            Some(3)
        );
        assert_eq!(enemies.nearest_visible(&[(1, 25.0)], 4.0), None);
    }
}
