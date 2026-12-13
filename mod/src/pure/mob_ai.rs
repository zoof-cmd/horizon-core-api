//! Game-independent state and distance rules for companion goals.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TameState {
    pub owner: Option<u128>,
    pub ordered_to_sit: bool,
}

impl TameState {
    pub fn tame(&mut self, owner: u128) {
        self.owner = Some(owner);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FollowDistance {
    start_squared: f64,
    stop_squared: f64,
}

impl FollowDistance {
    pub fn new(start: f64, stop: f64) -> Option<Self> {
        if !start.is_finite() || !stop.is_finite() || stop < 0.0 || start < stop
            || !(start * start).is_finite() || !(stop * stop).is_finite()
        {
            return None;
        }
        Some(Self { start_squared: start * start, stop_squared: stop * stop })
    }
    pub fn should_start(self, squared: f64) -> bool { squared > self.start_squared }
    pub fn should_continue(self, squared: f64) -> bool { squared > self.stop_squared }
    pub fn should_teleport(self, squared: f64) -> bool { squared > 144.0 }
}
