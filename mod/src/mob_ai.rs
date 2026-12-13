//! SDK-backed mob goals. Register custom goals from the consumer's `EntityPart`.
//!
//! The SDK attaches a fresh goal to each mob during `register_goals`, and its
//! selector arbitrates it alongside vanilla goals. The separate
//! `pure::goal::GoalSelector` is a game-free model, not an engine hook.
pub use mod_api::{EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar, GoalSpec, MobFilter, MobRef};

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
