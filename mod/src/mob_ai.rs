//! SDK-backed mob goals. Register custom goals from the consumer's `EntityPart`.
//!
//! The SDK attaches a fresh goal to each mob during `register_goals`, and its
//! selector arbitrates it alongside vanilla goals. The separate
//! `pure::goal::GoalSelector` is a game-free model, not an engine hook.
pub use mod_api::{EntityPart, Goal, GoalContext, GoalFlags, GoalRegistrar, GoalSpec, MobFilter, MobRef};
use crate::pure::mob_ai::{FollowDistance, TameState};
use crate::attachments::{self, AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder};
use mod_api::{AttachmentHolder, Compound, EntityRef, Host, PlayerRef, ServerHost, Tag};
use std::sync::Mutex;

fn encode_tame(state: &TameState) -> Result<Compound, AttachmentError> {
    let mut tag = Compound::new();
    if let Some(owner) = state.owner {
        tag.insert("owner".into(), Tag::LongArray(vec![(owner >> 64) as i64, owner as i64]));
    }
    tag.insert("sit".into(), Tag::Byte(i8::from(state.ordered_to_sit)));
    Ok(tag)
}

fn decode_tame(tag: &Compound) -> Result<TameState, AttachmentError> {
    let owner = match tag.get(&"owner".into()) {
        None => None,
        Some(Tag::LongArray(v)) if v.len() == 2 => Some(((v[0] as u64 as u128) << 64) | v[1] as u64 as u128),
        _ => return Err(AttachmentError::Decode),
    };
    let ordered_to_sit = match tag.get(&"sit".into()) {
        None | Some(Tag::Byte(0)) => false,
        Some(Tag::Byte(1)) => true,
        _ => return Err(AttachmentError::Decode),
    };
    Ok(TameState { owner, ordered_to_sit })
}

static TAME: AttachmentType<TameState> = attachments::saved(
    "horizon_core_api", "tame", TameState::default,
    AttachmentCodec { encode: encode_tame, decode: decode_tame }, false, Audience::ServerOnly,
);

fn tame_state(host: &dyn Host, entity: EntityRef) -> Result<Option<TameState>, AttachmentError> {
    host.attachment_query(TAME.namespace, TAME.name).query(&TAME)?
        .get(AttachmentHolder::Entity(entity))
        .map_err(|err| match err {
            mod_api::AttachmentRowError::Value(error) => error,
            _ => AttachmentError::Decode,
        })
}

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
    /// Starts server-side pathfinding, not straight-line movement. `true` only
    /// means a path started: vanilla goals or another mod may replace it next
    /// tick. Stale mobs, clients, dragons, non-finite inputs and coordinates
    /// too large for safe block arithmetic are refused.
    pub fn move_to(self, host: &mut dyn mod_api::ServerHost, x: f64, y: f64, z: f64, speed: f64) -> bool { self.0.move_to(host, [x,y,z], speed) }
    pub fn stop(self, host: &mut dyn mod_api::ServerHost) -> bool { self.0.stop(host) }
    /// None means the mob or navigation is unavailable, not that it is done.
    pub fn is_done(self, host: &dyn mod_api::Host) -> Option<bool> { self.0.is_done(host) }
    /// Current entity coordinates, or `None` if the mob is unavailable or stale.
    /// This reads the entity position; it does not establish navigation availability.
    pub fn position(self, host: &dyn mod_api::Host) -> Option<[f64; 3]> {
        self.0.entity().position(host)
    }
    /// Euclidean distance to the supplied coordinates, or `None` if unavailable.
    /// Non-finite coordinates produce a non-finite distance.
    pub fn distance_to(self, host: &dyn mod_api::Host, x: f64, y: f64, z: f64) -> Option<f64> {
        let [px, py, pz] = self.position(host)?;
        Some((px - x).hypot(py - y).hypot(pz - z))
    }
    /// Coordinate check, not a path check: `is_done` also means no path.
    /// Returns `None` if position is unavailable; non-finite values and negative
    /// tolerances cannot establish arrival.
    pub fn arrived_at(self, host: &dyn mod_api::Host, x: f64, y: f64, z: f64, tolerance: f64) -> Option<bool> {
        self.distance_to(host, x, y, z).map(|d| d.is_finite() && tolerance.is_finite() && tolerance >= 0.0 && d <= tolerance)
    }
}

/// Outcome of a [`MoveTask`] update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveStatus {
    Arrived,
    Moving,
    Unavailable,
    Failed,
}

/// Repeated server-side pathfinding requests with coordinate-based arrival.
///
/// Call `update` as often as desired, usually once per server tick. Requests
/// are at least 20 available `update` calls apart; unavailable calls do not
/// advance the interval. Three consecutive rejected requests produce `Failed`;
/// success resets that streak. `attempts` counts all requests, including rejects.
/// `Failed` is terminal unless the mob subsequently reaches the target or
/// `cancel` resets the task. Arrival is also terminal until `cancel`.
///
/// A successful request only starts pathfinding, not guaranteed movement.
/// Mob goals or other mods may replace or interrupt the path. `is_done` does
/// not imply arrival. Stale mobs, clients and dragons have no usable navigation.
/// Invalid/non-finite arguments and coordinates too large for safe block
/// arithmetic are rejected by the SDK. Explicit paths are not checked for
/// passability and are not recalculated when blocks change.
pub struct MoveTask {
    mob: MobRef,
    target: [f64; 3],
    speed: f64,
    tolerance: f64,
    attempts: u32,
    failures: u8,
    remaining: u8,
    arrived: bool,
    last_request: Option<bool>,
}
impl MoveTask {
    pub fn new(mob: MobRef, target: [f64; 3], speed: f64, tolerance: f64) -> Self {
        Self { mob, target, speed, tolerance, attempts: 0, failures: 0, remaining: 0, arrived: false, last_request: None }
    }
    /// Updates the task. `Unavailable` makes no request and preserves counters.
    /// `Arrived` is based on coordinates, even after a previous `Failed`.
    pub fn update(&mut self, host: &mut dyn ServerHost) -> MoveStatus {
        self.last_request = None;
        let nav = Navigation(self.mob);
        let [x, y, z] = self.target;
        let Some(arrived) = nav.arrived_at(host, x, y, z, self.tolerance) else { return MoveStatus::Unavailable };
        if nav.is_done(host).is_none() { return MoveStatus::Unavailable; }
        if self.arrived || arrived {
            self.arrived = true;
            return MoveStatus::Arrived;
        }
        if self.failures >= 3 { return MoveStatus::Failed; }
        if self.remaining > 0 {
            self.remaining -= 1;
            return MoveStatus::Moving;
        }
        self.attempts = self.attempts.saturating_add(1);
        self.remaining = 19;
        let accepted = nav.move_to(host, x, y, z, self.speed);
        self.last_request = Some(accepted);
        if accepted {
            self.failures = 0;
        } else {
            self.failures += 1;
        }
        if self.failures >= 3 { MoveStatus::Failed } else { MoveStatus::Moving }
    }
    /// Total requests issued since construction or cancellation.
    pub fn attempts(&self) -> u32 { self.attempts }
    /// Request result from the last update, or None when no request was made.
    /// A false result does not expose the engine's reason for refusal.
    pub fn last_request(&self) -> Option<bool> { self.last_request }
    /// Stops navigation and resets this task, even if stopping fails.
    /// A subsequent update starts a new sequence.
    pub fn cancel(&mut self, host: &mut dyn ServerHost) -> bool {
        self.attempts = 0;
        self.failures = 0;
        self.remaining = 0;
        self.arrived = false;
        self.last_request = None;
        Navigation(self.mob).stop(host)
    }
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
    pub fn owner(self, host: &dyn mod_api::Host) -> Option<u128> { self.get_owner_uuid(host).ok().flatten() }
    pub fn is_owned_by(self, host: &dyn mod_api::Host, player: u128) -> bool { self.owner(host) == Some(player) }
    /// Sets the tame bit only; does not assign owner or run taming side effects.
    pub fn set_tamed(self, host: &mut dyn mod_api::ServerHost, value: bool) -> bool { self.0.set_tamed(host, value) }

    /// Library-owned persistent owner. Sets the SDK tame bit where supported,
    /// but vanilla's own owner and taming side effects remain unchanged.
    pub fn tame(self, host: &mut dyn ServerHost, player: PlayerRef) -> Result<(), AttachmentError> {
        let holder = Holder::Entity(self.0.id());
        let mut state = TAME.get(host, holder)?;
        state.tame(player.uuid());
        TAME.set(host, holder, state)?;
        if self.0.is_tamed(host).is_some() {
            self.0.set_tamed(host, true);
        }
        Ok(())
    }
    pub fn is_tame(self, host: &dyn Host) -> Result<bool, AttachmentError> {
        Ok(tame_state(host, self.0.entity())?.is_some_and(|s| s.owner.is_some())
            || self.0.is_tamed(host).unwrap_or(false))
    }
    pub fn get_owner_uuid(self, host: &dyn Host) -> Result<Option<u128>, AttachmentError> {
        Ok(tame_state(host, self.0.entity())?.and_then(|s| s.owner).or_else(|| self.0.owner(host)))
    }
    pub fn get_owner(self, host: &dyn Host, level: mod_api::LevelRef) -> Result<Option<PlayerRef>, AttachmentError> {
        Ok(self.get_owner_uuid(host)?.and_then(|id| host.player(id))
            .filter(|player| player.entity().level(host) == Some(level)))
    }
    pub fn set_order_to_sit(self, host: &mut dyn ServerHost, sit: bool) -> Result<(), AttachmentError> {
        let holder = Holder::Entity(self.0.id());
        let mut state = TAME.get(host, holder)?;
        state.ordered_to_sit = sit;
        TAME.set(host, holder, state)
    }
    pub fn is_order_to_sit(self, host: &dyn Host) -> Result<bool, AttachmentError> {
        Ok(tame_state(host, self.0.entity())?.is_some_and(|s| s.ordered_to_sit))
    }
}

/// Follows a library or vanilla owner while this goal holds MOVE and LOOK.
/// Register a fresh instance for each mob with `GoalRegistrar::add_goal`.
pub struct FollowOwnerGoal {
    speed: f64,
    distance: FollowDistance,
}
impl FollowOwnerGoal {
    pub fn new(speed: f64, start_dist: f64, stop_dist: f64) -> Option<Self> {
        if !speed.is_finite() || speed < 0.0 { return None; }
        Some(Self { speed, distance: FollowDistance::new(start_dist, stop_dist)? })
    }
    fn owner(&self, cx: &GoalContext<'_>) -> Option<(PlayerRef, [f64; 3], f64)> {
        let host = cx.host();
        let entity = cx.mob().entity();
        let animal = TamableAnimal(host.living(entity)?);
        if animal.is_order_to_sit(host).ok()? { return None; }
        let owner = animal.get_owner(host, entity.level(host)?).ok()??;
        let pos = owner.entity().position(host)?;
        let own = entity.position(host)?;
        let d = (0..3).map(|i| (pos[i] - own[i]).powi(2)).sum();
        Some((owner, pos, d))
    }
}
impl Goal for FollowOwnerGoal {
    fn flags(&self) -> GoalFlags { GoalFlags::MOVE.union(GoalFlags::LOOK) }
    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        self.owner(cx).is_some_and(|(_, _, d)| self.distance.should_start(d))
    }
    fn can_continue(&mut self, cx: &mut GoalContext<'_>) -> bool {
        self.owner(cx).is_some_and(|(_, _, d)| self.distance.should_continue(d))
    }
    fn tick(&mut self, cx: &mut GoalContext<'_>) {
        if let Some((owner, pos, distance)) = self.owner(cx) {
            cx.look_at(pos);
            cx.move_to(pos, self.speed);
            if self.distance.should_teleport(distance) {
                let entity = cx.mob().entity();
                if let Some(level) = entity.level(cx.host()) {
                    let mut pending = TELEPORTS.lock().unwrap_or_else(|e| e.into_inner());
                    if !pending.iter().any(|(_, mob, _)| *mob == entity) {
                        pending.push((level, entity, owner.uuid()));
                    }
                }
            }
        }
    }
    fn stop(&mut self, cx: &mut GoalContext<'_>) { cx.stop_navigation(); }
}

/// Reserves MOVE and JUMP and stops navigation while the companion is ordered to sit.
pub struct SitWhenOrderedToGoal;
impl Goal for SitWhenOrderedToGoal {
    fn flags(&self) -> GoalFlags { GoalFlags::MOVE.union(GoalFlags::JUMP) }
    fn can_use(&mut self, cx: &mut GoalContext<'_>) -> bool {
        cx.host().living(cx.mob().entity()).is_some_and(|living| {
            TamableAnimal(living).is_order_to_sit(cx.host()).unwrap_or(false)
        })
    }
    fn start(&mut self, cx: &mut GoalContext<'_>) { cx.stop_navigation(); }
}

static TELEPORTS: Mutex<Vec<(mod_api::LevelRef, EntityRef, u128)>> = Mutex::new(Vec::new());
pub(crate) fn clear_follow_teleports() {
    TELEPORTS.lock().unwrap_or_else(|e| e.into_inner()).clear();
}
pub(crate) fn process_follow_teleports(host: &mut dyn ServerHost, level: mod_api::LevelRef) {
    let pending = {
        let mut all = TELEPORTS.lock().unwrap_or_else(|e| e.into_inner());
        let (selected, rest): (Vec<_>, Vec<_>) = all.drain(..).partition(|(at, _, _)| *at == level);
        *all = rest;
        selected
    };
    for (_, entity, uuid) in pending {
        if host.entity(entity.id()) != Some(entity) { continue; }
        let Some(living) = host.living(entity) else { continue };
        let animal = TamableAnimal(living);
        if animal.get_owner_uuid(host).ok().flatten() != Some(uuid)
            || animal.is_order_to_sit(host).unwrap_or(true) { continue; }
        let Some(owner) = host.player(uuid) else { continue };
        if entity.level(host) != Some(level) || owner.entity().level(host) != Some(level) { continue; }
        let (Some(pos), Some(own)) = (owner.entity().position(host), entity.position(host)) else { continue };
        if (0..3).map(|i| (pos[i] - own[i]).powi(2)).sum::<f64>() <= 144.0 { continue; }
        // The SDK validates collision and ground, unlike a raw entity teleport.
        for (x, z) in [(2.0, 2.0), (-2.0, 2.0), (2.0, -2.0), (-2.0, -2.0)] {
            if living.random_teleport(host, [pos[0] + x, pos[1] + 1.0, pos[2] + z], None) { break; }
        }
    }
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
