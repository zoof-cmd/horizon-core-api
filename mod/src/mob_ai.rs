//! SDK-backed mob goals. Register custom goals from the consumer's `EntityPart`.
//!
//! The SDK attaches a fresh goal to each mob during `register_goals`, and its
//! selector arbitrates it alongside vanilla goals. The separate
//! `pure::goal::GoalSelector` is a game-free model, not an engine hook.
pub use mod_api::{EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar, GoalSpec, MobFilter, MobRef};

/// Navigation and controls on an existing, available server mob.
#[derive(Clone, Copy, Debug)]
pub struct PathfinderMob(pub MobRef);
impl PathfinderMob {
    pub fn get_navigation(self) -> Navigation { Navigation(self.0) }
    pub fn get_move_control(self) -> MoveControl { MoveControl(self.0) }
    pub fn get_look_control(self) -> LookControl { LookControl(self.0) }
    pub fn get_jump_control(self) -> JumpControl { JumpControl(self.0) }
    pub fn get_target(self, host: &dyn mod_api::Host) -> Option<mod_api::LivingRef> { self.0.target(host) }
    pub fn set_target(self, host: &mut dyn mod_api::ServerHost, target: Option<mod_api::LivingRef>) -> bool { self.0.set_target(host, target) }
}
#[derive(Clone, Copy, Debug)]
pub struct Navigation(pub MobRef);
impl Navigation {
    pub fn move_to(self, host: &mut dyn mod_api::ServerHost, x: f64, y: f64, z: f64, speed: f64) -> bool { self.0.move_to(host, [x,y,z], speed) }
    pub fn stop(self, host: &mut dyn mod_api::ServerHost) -> bool { self.0.stop(host) }
    /// None means the mob or navigation is unavailable, not that it is done.
    pub fn is_done(self, host: &dyn mod_api::Host) -> Option<bool> { self.0.is_done(host) }
}
#[derive(Clone, Copy, Debug)]
pub struct MoveControl(pub MobRef);
impl MoveControl {
    pub fn set_wanted_position(self, host: &mut dyn mod_api::ServerHost, at: [f64; 3], speed: f64) -> Result<bool, mod_api::WantedPositionError> {
        self.0.set_wanted_position(host, at, speed)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct LookControl(pub MobRef);
impl LookControl {
    pub fn set_look_at(self, host: &mut dyn mod_api::ServerHost, at: [f64; 3]) -> bool { self.0.look_at(host, at) }
}
#[derive(Clone, Copy, Debug)]
pub struct JumpControl(pub MobRef);
impl JumpControl {
    pub fn jump(self, host: &mut dyn mod_api::ServerHost) -> bool { self.0.jump(host) }
}

/// Narrow view of the SDK's taming state. This does not implement `tame(player)`.
#[derive(Clone, Copy, Debug)]
pub struct TamableAnimal(pub mod_api::LivingRef);
impl TamableAnimal {
    pub fn is_tamed(self, host: &dyn mod_api::Host) -> Option<bool> { self.0.is_tamed(host) }
    /// None includes wild, non-tamable and stale entities.
    pub fn owner(self, host: &dyn mod_api::Host) -> Option<u128> { self.0.owner(host) }
    pub fn is_owned_by(self, host: &dyn mod_api::Host, player: u128) -> bool { self.owner(host) == Some(player) }
    /// Sets the tame bit only; does not assign owner or run taming side effects.
    pub fn set_tamed(self, host: &mut dyn mod_api::ServerHost, value: bool) -> bool { self.0.set_tamed(host, value) }
}
/// Factory for vanilla goal descriptors accepted by `MobRef::add_goal`.
pub struct VanillaGoals;
impl VanillaGoals {
    pub fn float() -> GoalSpec { GoalSpec::Float }
    pub fn melee_attack(speed: f64, follow_unseen: bool) -> GoalSpec {
        GoalSpec::MeleeAttack { speed, follow_unseen }
    }
    pub fn water_avoiding_random_stroll(speed: f64, interval: i32, probability: f32) -> GoalSpec {
        GoalSpec::Stroll { speed, interval, water_avoiding: Some(probability), swim: false, flying: false }
    }
    pub fn look_at_player(range: f32, probability: f32, only_horizontal: bool) -> GoalSpec {
        GoalSpec::LookAtPlayer { range, probability, only_horizontal, mobs: false, only: None }
    }
    pub fn random_look_around() -> GoalSpec { GoalSpec::RandomLookAround }
    pub fn nearest_attackable_target(prey: MobFilter, interval: i32, must_see: bool, must_reach: bool) -> GoalSpec {
        GoalSpec::NearestTarget { prey, must_see, must_reach, interval }
    }
    pub fn hurt_by_target(alert: bool) -> GoalSpec { GoalSpec::HurtByTarget { alert } }
    pub fn tempt(speed: f64, items: Vec<String>, can_scare: bool) -> GoalSpec {
        GoalSpec::Tempt { speed, items, can_scare }
    }
    pub fn breed(speed: f64) -> GoalSpec { GoalSpec::Breed { speed } }
}
