//! Game-independent confirmation and night tracking from home/HomeMemory.java.
//! TODO(group home): compute candidates with HomeGuess, persist the complete
//! Home compound, and connect bed/sleep behavior to marked cats.

#[derive(Clone, Debug, PartialEq)]
pub struct Home {
    pub x: f64,
    pub z: f64,
    pub stage: String,
}
impl Home {
    pub fn same_place(&self, other: &Self) -> bool {
        (self.x - other.x).hypot(self.z - other.z) <= 3.0
    }
    fn same(&self, other: &Self) -> bool {
        self.same_place(other) && self.stage == other.stage
    }
}

#[derive(Clone, Debug, Default)]
pub struct HomeMemory {
    pub home: Option<Home>,
    pub pending: Option<Home>,
    pub nights: i32,
    pub other_x: f64,
    pub other_z: f64,
    pub day: Option<i64>,
}
impl HomeMemory {
    pub fn assign(&mut self, home: Home) {
        self.home = Some(home);
        self.pending = None;
    }
    pub fn forget(&mut self) {
        self.home = None;
        self.pending = None;
        self.nights = 0;
    }
    /// Returns the old and new home only when a proposal is confirmed.
    pub fn observe(&mut self, proposed: Option<Home>) -> Option<(Option<Home>, Option<Home>)> {
        let same = |a: &Option<Home>, b: &Option<Home>| match (a, b) {
            (Some(a), Some(b)) => a.same(b),
            (None, None) => true,
            _ => false,
        };
        if same(&proposed, &self.home) {
            self.home = proposed;
            self.pending = None;
            return None;
        }
        if self.pending.is_some() && same(&proposed, &self.pending) {
            let old = self.home.take();
            if let (Some(old), Some(new)) = (&old, &proposed) {
                if !old.same_place(new) {
                    self.nights = 0;
                }
            }
            self.home = proposed.clone();
            self.pending = None;
            return Some((old, proposed));
        }
        self.pending = proposed;
        None
    }
    /// `other` is the qualifying slept-at candidate chosen by HomeGuess.
    pub fn day_changed(&mut self, day: i64, other: Option<(f64, f64)>) {
        let Some(previous) = self.day else {
            self.day = Some(day);
            return;
        };
        if day < previous {
            self.day = Some(day);
            return;
        }
        if day == previous {
            return;
        }
        let candidate = if self.home.is_some() && day - previous == 1 {
            other
        } else {
            None
        };
        if let Some((x, z)) = candidate {
            self.nights = if self.nights > 0 && (x - self.other_x).hypot(z - self.other_z) <= 9.0 {
                self.nights + 1
            } else {
                1
            };
            self.other_x = x;
            self.other_z = z;
        } else {
            self.nights = 0;
        }
        self.day = Some(day);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn home(x: f64, stage: &str) -> Home {
        Home {
            x,
            z: 0.0,
            stage: stage.into(),
        }
    }
    #[test]
    fn proposal_requires_two_observations() {
        let mut memory = HomeMemory::default();
        assert!(memory.observe(Some(home(2.0, "HOME"))).is_none());
        assert!(memory.home.is_none());
        assert!(memory.observe(Some(home(2.5, "HOME"))).is_some());
        assert_eq!(memory.home.as_ref().unwrap().x, 2.5);
    }
    #[test]
    fn consecutive_other_nights_reset_after_skipped_day() {
        let mut memory = HomeMemory::default();
        memory.assign(home(0.0, "HOME"));
        memory.day_changed(1, None);
        memory.day_changed(2, Some((100.0, 0.0)));
        memory.day_changed(3, Some((105.0, 0.0)));
        assert_eq!(memory.nights, 2);
        memory.day_changed(5, Some((105.0, 0.0)));
        assert_eq!(memory.nights, 0);
    }
}
