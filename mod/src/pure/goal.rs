//! Game-free selector model. Game mobs use the SDK's own selector instead.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GoalFlags(u8);
impl GoalFlags {
    pub const NONE: Self = Self(0);
    pub const MOVE: Self = Self(1);
    pub const LOOK: Self = Self(2);
    pub const JUMP: Self = Self(4);
    pub const TARGET: Self = Self(8);
    pub const fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}

/// Standalone goal contract; this is not the SDK `Goal` trait.
pub trait Goal<C> {
    fn flags(&self) -> GoalFlags;
    fn can_use(&mut self, context: &mut C) -> bool;
    fn can_continue_to_use(&mut self, context: &mut C) -> bool { self.can_use(context) }
    fn start(&mut self, _: &mut C) {}
    fn stop(&mut self, _: &mut C) {}
    fn tick(&mut self, _: &mut C) {}
    fn requires_update_every_tick(&self) -> bool { false }
    fn is_interruptable(&self) -> bool { true }
}

struct Entry<C> { priority: i32, goal: Box<dyn Goal<C>>, running: bool }
pub struct GoalSelector<C> { entries: Vec<Entry<C>>, disabled: GoalFlags }
impl<C> Default for GoalSelector<C> {
    fn default() -> Self { Self { entries: Vec::new(), disabled: GoalFlags::NONE } }
}
impl<C> GoalSelector<C> {
    pub fn new() -> Self { Self::default() }
    pub fn add_goal(&mut self, priority: i32, goal: impl Goal<C> + 'static) {
        self.entries.push(Entry { priority, goal: Box::new(goal), running: false });
    }
    pub fn set_disabled_flags(&mut self, flags: GoalFlags) { self.disabled = flags; }
    pub fn is_running(&self, index: usize) -> Option<bool> { self.entries.get(index).map(|g| g.running) }
    /// Full selector update: cleanup, registration-order admission, then all running ticks.
    pub fn tick(&mut self, context: &mut C) {
        for e in &mut self.entries {
            if e.running && (e.goal.flags().intersects(self.disabled) || !e.goal.can_continue_to_use(context)) {
                e.running = false;
                e.goal.stop(context);
            }
        }
        for i in 0..self.entries.len() {
            if self.entries[i].running { continue; }
            let flags = self.entries[i].goal.flags();
            if flags.intersects(self.disabled) { continue; }
            let priority = self.entries[i].priority;
            let conflict = self.entries.iter().enumerate().filter_map(|(j,e)|
                (e.running && flags.intersects(e.goal.flags())).then_some(j)).collect::<Vec<_>>();
            if conflict.iter().any(|&j| priority >= self.entries[j].priority || !self.entries[j].goal.is_interruptable()) { continue; }
            if !self.entries[i].goal.can_use(context) { continue; }
            for j in conflict {
                self.entries[j].running = false;
                self.entries[j].goal.stop(context);
            }
            self.entries[i].running = true;
            self.entries[i].goal.start(context);
        }
        self.tick_running(context, true);
    }
    /// Between full updates, only every-tick goals run unless `all` is true.
    pub fn tick_running(&mut self, context: &mut C, all: bool) {
        for e in &mut self.entries {
            if e.running && (all || e.goal.requires_update_every_tick()) { e.goal.tick(context); }
        }
    }
    pub fn stop_all(&mut self, context: &mut C) {
        for e in &mut self.entries {
            if e.running { e.running = false; e.goal.stop(context); }
        }
    }
}
