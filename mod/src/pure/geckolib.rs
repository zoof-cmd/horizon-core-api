//! Game-independent GeckoLib-style animation descriptions.
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Instant, Duration};
use super::bedrock::animation::{EventCursor, KeyframeEvent, KeyframeEventKind, LoopMode};
use super::bedrock::{animation::{Animation, AnimationFile, Bone}, molang::MolangContext};

/// One stage in an animation sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnimationStage {
    Play(Cow<'static, str>),
    Loop(Cow<'static, str>),
    Wait(u32),
    Hold(Cow<'static, str>),
}

/// Ordered animation stages. A loop or a hold does not advance on its own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawAnimation {
    stages: Cow<'static, [AnimationStage]>,
}

impl RawAnimation {
    pub fn begin() -> Self { Self::default() }
    pub fn then_play(mut self, name: impl Into<String>) -> Self {
        self.stages.to_mut().push(AnimationStage::Play(Cow::Owned(name.into()))); self
    }
    pub fn then_loop(mut self, name: impl Into<String>) -> Self {
        self.stages.to_mut().push(AnimationStage::Loop(Cow::Owned(name.into()))); self
    }
    pub fn then_wait(mut self, ticks: u32) -> Self {
        self.stages.to_mut().push(AnimationStage::Wait(ticks)); self
    }
    pub fn then_play_and_hold(mut self, name: impl Into<String>) -> Self {
        self.stages.to_mut().push(AnimationStage::Hold(Cow::Owned(name.into()))); self
    }
    pub fn stages(&self) -> &[AnimationStage] { &self.stages }
}

/// GeckoLib's recommended animation names and playback modes.
pub struct DefaultAnimations;
macro_rules! defaults {
    ($mode:ident, $($key:ident = $name:literal),+ $(,)?) => {$(
        pub const $key: RawAnimation = RawAnimation {
            stages: Cow::Borrowed(&[AnimationStage::$mode(Cow::Borrowed($name))]),
        };
    )+};
}
impl DefaultAnimations {
    defaults!(Loop, IDLE = "misc.idle", IDLE_FLYING = "misc.idle.flying", LIVING = "misc.living",
        WALK = "move.walk", RUN = "move.run", SWIM = "move.swim", DRIVE = "move.drive",
        FLY = "move.fly", CRAWL = "move.crawl", SNEAK = "move.sneak");
    defaults!(Hold, SIT = "misc.sit", DIVE = "move.dive");
    defaults!(Play, ITEM_ON_USE = "item.use", SPAWN = "misc.spawn", DIE = "misc.die",
        INTERACT = "misc.interact", DEPLOY = "misc.deploy", REST = "misc.rest", JUMP = "move.jump",
        ATTACK_CAST = "attack.cast", ATTACK_SWING = "attack.swing", ATTACK_THROW = "attack.throw",
        ATTACK_PUNCH = "attack.punch", ATTACK_BITE = "attack.bite", ATTACK_SLAM = "attack.slam",
        ATTACK_STOMP = "attack.stomp", ATTACK_STRIKE = "attack.strike",
        ATTACK_FLYING_ATTACK = "attack.flying_attack", ATTACK_SHOOT = "attack.shoot",
        ATTACK_BLOCK = "attack.block", ATTACK_CHARGE = "attack.charge",
        ATTACK_CHARGE_END = "attack.charge_end", ATTACK_POWERUP = "attack.powerup");
    pub const ATTACK: RawAnimation = Self::ATTACK_SWING;
    pub const DEATH: RawAnimation = Self::DIE;
}

/// Current clip and local position, measured in game ticks.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackFrame {
    pub name: String,
    pub time_ticks: f32,
}

/// A sequence clock, independent of render frame rate.
pub struct Playback {
    animation: RawAnimation,
    stage: usize,
    time: f32,
    speed: f32,
}

impl Default for Playback {
    fn default() -> Self {
        Self { animation: RawAnimation::begin(), stage: 0, time: 0.0, speed: 1.0 }
    }
}
impl Playback {
    /// Re-selecting the same sequence leaves its clock untouched.
    pub fn set_animation(&mut self, animation: RawAnimation) {
        if self.animation != animation {
            self.animation = animation;
            self.stage = 0;
            self.time = 0.0;
        }
    }
    pub fn set_speed(&mut self, speed: f32) -> Result<(), &'static str> {
        if !speed.is_finite() || speed < 0.0 { return Err("speed must be finite and non-negative"); }
        self.speed = speed;
        Ok(())
    }
    /// Advances by nonnegative real ticks. Clip lengths are supplied in ticks;
    /// unknown or invalid lengths leave the clock on that stage.
    pub fn advance(&mut self, delta: f32, length: impl Fn(&str) -> Option<f32>) -> Option<PlaybackFrame> {
        self.advance_observed(delta, length, |_, _, _| {})
    }
    // Visit even clips passed entirely between two render samples.
    fn advance_observed(&mut self, delta: f32, length: impl Fn(&str) -> Option<f32>,
        mut visit: impl FnMut(&str, f32, bool)) -> Option<PlaybackFrame> {
        if !delta.is_finite() || delta < 0.0 { return None; }
        let mut remaining = delta * self.speed;
        if !remaining.is_finite() { return None; }
        loop {
            let stage = self.animation.stages.get(self.stage)?;
            let (name, duration, looping, holding) = match stage {
                AnimationStage::Wait(ticks) => (None, *ticks as f32, false, false),
                AnimationStage::Play(name) | AnimationStage::Loop(name) | AnimationStage::Hold(name) => {
                    let duration = length(name)?;
                    if !duration.is_finite() || duration < 0.0 { return None; }
                    (Some(name.as_ref()), duration, matches!(stage, AnimationStage::Loop(_)), matches!(stage, AnimationStage::Hold(_)))
                }
            };
            if looping {
                let time = (f64::from(self.time) + f64::from(remaining)).min(f64::from(duration)) as f32;
                self.time = if duration > 0.0 && time >= duration { 0.0 } else { time };
                if let Some(name) = name { visit(name, time, duration > 0. && time >= duration); }
                return name.map(|name| PlaybackFrame { name: name.into(), time_ticks: time });
            }
            if holding {
                self.time = (self.time + remaining).min(duration);
                if let Some(name) = name { visit(name, self.time, false); }
                return name.map(|name| PlaybackFrame { name: name.into(), time_ticks: self.time });
            }
            let left = (duration - self.time).max(0.0);
            if remaining < left {
                self.time += remaining;
                if let Some(name) = name { visit(name, self.time, false); }
                return name.map(|name| PlaybackFrame { name: name.into(), time_ticks: self.time });
            }
            if let Some(name) = name { visit(name, duration, true); }
            remaining -= left;
            self.stage += 1;
            self.time = 0.0;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayState { Continue, Stop }

/// Model-space transform at the feet of a rendered entity, in draw order.
pub struct LivingTransform {
    pub yaw_degrees: f32,
    pub scale: [f32; 3],
    pub translation: [f32; 3],
}
impl LivingTransform {
    /// The living tuple is (body rotation, entity scale, age scale).
    pub fn new(yaw: f32, living: Option<(f32, f32, f32)>) -> Self {
        let (body, size, age) = living.unwrap_or((yaw, 1., 1.));
        let scale = size * age;
        Self { yaw_degrees: 180. - body, scale: [-scale, -scale, scale], translation: [0., -1.501, 0.] }
    }
}

/// Input to a controller predicate. Age includes the partial tick.
#[derive(Clone)]
pub struct AnimationState {
    pub entity_id: u32,
    pub age: f32,
    pub is_moving: bool,
    pub partial_tick: f32,
    request: Option<RawAnimation>,
}
impl AnimationState {
    pub fn new(entity_id: u32, age: f32, is_moving: bool) -> Self {
        Self { entity_id, age, is_moving, partial_tick: age.fract(), request: None }
    }
    pub fn is_moving(&self) -> bool { self.is_moving }
    pub fn set_animation(&mut self, animation: RawAnimation) { self.request = Some(animation); }
    pub fn set_and_continue(&mut self, animation: RawAnimation) -> PlayState {
        self.set_animation(animation);
        PlayState::Continue
    }
}

/// Relative offsets in file coordinates (rotation in degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BonePose {
    pub rotation: [f32; 3],
    pub position: [f32; 3],
    pub scale: [f32; 3],
}
impl Default for BonePose {
    fn default() -> Self { Self { rotation: [0.; 3], position: [0.; 3], scale: [1.; 3] } }
}
impl BonePose {
    pub fn sample(bone: &Bone, t: f32, ctx: &mut dyn MolangContext) -> Self {
        let mut pose = Self::default();
        if let Some(c) = &bone.rotation { pose.rotation = c.sample_with(t, ctx); }
        if let Some(c) = &bone.position { pose.position = c.sample_with(t, ctx); }
        if let Some(c) = &bone.scale { pose.scale = c.sample_with(t, ctx); }
        pose
    }
    fn blend(self, to: Self, weight: f32) -> Self {
        let mix = |a: [f32; 3], b: [f32; 3]| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * weight);
        Self { rotation: mix(self.rotation, to.rotation), position: mix(self.position, to.position),
            scale: mix(self.scale, to.scale) }
    }
}
pub type Pose = BTreeMap<String, BonePose>;

struct ClipContext<'a>(f32, &'a mut dyn MolangContext);
impl MolangContext for ClipContext<'_> {
    fn query(&self, name: &str) -> f64 {
        if name == "query.anim_time" { self.0.into() } else { self.1.query(name) }
    }
    fn variable(&self, name: &str) -> f64 { self.1.variable(name) }
    fn set_variable(&mut self, name: &str, value: f64) { self.1.set_variable(name, value); }
    fn random(&mut self) -> f64 { self.1.random() }
}
fn resolve<'a>(file: &'a AnimationFile, name: &str) -> Option<&'a Animation> {
    file.animations.iter().find(|(key, _)| key == name).map(|(_, clip)| clip)
}

type Predicate = Box<dyn FnMut(&mut AnimationState) -> PlayState + Send>;
type Handler = Box<dyn FnMut(u32, &KeyframeEvent) + Send>;
#[derive(Default)]
struct Handlers {
    cursor: EventCursor,
    sound: Option<Handler>,
    particle: Option<Handler>,
    instruction: Option<Handler>,
}
impl Handlers {
    fn visit(&mut self, id: u32, clip: &Animation, ticks: f32, end: bool) {
        // Playback already cuts the interval at each stage/loop boundary.
        let time = if end { clip.animation_length } else { ticks / 20. };
        for event in self.cursor.advance(clip, time, LoopMode::Once) {
            let handler = match event.kind {
                KeyframeEventKind::Sound { .. } => &mut self.sound,
                KeyframeEventKind::Particle { .. } => &mut self.particle,
                KeyframeEventKind::Instruction(_) => &mut self.instruction,
            };
            if let Some(handler) = handler { handler(id, &event); }
        }
        if end { self.cursor.reset(); }
    }
}
/// Keep one controller per entity. K is only needed for the legacy SDK clip path.
pub struct AnimationController<K = ()> {
    native: Option<(K, i32)>,
    pub name: String,
    predicate: Predicate,
    playback: Playback,
    last_age: Option<f32>,
    pub transition_length: u32,
    transition_left: f32,
    source: Pose,
    pose: Pose,
    frame: Option<PlaybackFrame>,
    triggers: BTreeMap<String, RawAnimation>,
    triggered: bool,
    handlers: Handlers,
}
impl<K> Default for AnimationController<K> {
    fn default() -> Self {
        Self { native: None, name: String::new(), predicate: Box::new(|_| PlayState::Continue),
            playback: Playback::default(), last_age: None, transition_length: 0, transition_left: 0.,
            source: Pose::new(), pose: Pose::new(), frame: None,
            triggers: BTreeMap::new(), triggered: false, handlers: Handlers::default() }
    }
}
impl<K: Eq> AnimationController<K> {
    pub fn play(&mut self, key: K, tick: i32) {
        if self.selected() != Some(&key) { self.native = Some((key, tick)); }
    }
    pub fn selected(&self) -> Option<&K> { self.native.as_ref().map(|(key, _)| key) }
    pub fn start_tick(&self) -> Option<i32> { self.native.as_ref().map(|(_, tick)| *tick) }
    pub fn stop(&mut self) {
        self.triggered = false;
        self.native = None;
        self.set_animation(RawAnimation::begin());
    }
    pub fn set_animation_speed(&mut self, speed: f32) -> Result<(), &'static str> {
        self.playback.set_speed(speed)
    }
    pub fn set_animation(&mut self, animation: RawAnimation) {
        if self.playback.animation == animation { return; }
        self.playback.set_animation(animation);
        self.handlers.cursor.reset();
        self.frame = None;
        self.last_age = None;
        self.transition_left = self.transition_length as f32;
        if self.transition_length > 0 { self.source.clone_from(&self.pose); }
    }
    pub fn frame(&self) -> Option<&PlaybackFrame> { self.frame.as_ref() }
}
impl AnimationController {
    pub fn set_sound_keyframe_handler(&mut self, handler: impl FnMut(u32, &KeyframeEvent) + Send + 'static) {
        self.handlers.sound = Some(Box::new(handler));
    }
    pub fn set_particle_keyframe_handler(&mut self, handler: impl FnMut(u32, &KeyframeEvent) + Send + 'static) {
        self.handlers.particle = Some(Box::new(handler));
    }
    pub fn set_custom_instruction_keyframe_handler(&mut self, handler: impl FnMut(u32, &KeyframeEvent) + Send + 'static) {
        self.handlers.instruction = Some(Box::new(handler));
    }
    pub fn triggerable_anim(mut self, name: impl Into<String>, animation: RawAnimation) -> Self {
        self.triggers.insert(name.into(), animation);
        self
    }
    pub fn trigger_anim(&mut self, controller: &str, name: &str) -> bool {
        if self.name != controller { return false; }
        let Some(animation) = self.triggers.get(name).cloned() else { return false; };
        self.stop();
        self.set_animation(animation);
        self.triggered = true;
        true
    }
    pub fn new(name: impl Into<String>, transition_length: u32,
        predicate: impl FnMut(&mut AnimationState) -> PlayState + Send + 'static) -> Self {
        Self { name: name.into(), transition_length, predicate: Box::new(predicate), ..Self::default() }
    }
    /// Blend from the last displayed pose to the first frame, then start the new clock.
    pub fn update(&mut self, mut state: AnimationState, file: &AnimationFile, ctx: &mut dyn MolangContext) -> &Pose {
        if !state.age.is_finite() { return &self.pose; }
        if !self.triggered {
            if (self.predicate)(&mut state) == PlayState::Stop { self.stop(); }
            else if let Some(animation) = state.request.take() { self.set_animation(animation); }
        }
        let delta = self.last_age.replace(state.age).map_or(0., |last| (state.age - last).max(0.));
        // Extra render passes at the end of a loop must not consume the next start event.
        if self.frame.is_some() && self.transition_left == 0. && (delta == 0. || self.playback.speed == 0.) {
            return &self.pose;
        }
        let blend = delta.min(self.transition_left);
        self.transition_left -= blend;
        self.frame = self.playback.advance_observed(delta - blend,
            |name| Some(resolve(file, name)?.animation_length * 20.),
            |name, time, end| {
                if self.transition_left == 0. {
                    if let Some(clip) = resolve(file, name) {
                        self.handlers.visit(state.entity_id, clip, time, end);
                    }
                }
            });
        if self.triggered && self.frame.is_none() &&
            !matches!(self.playback.animation.stages().get(self.playback.stage), Some(AnimationStage::Wait(_))) {
            self.stop();
            return self.update(state, file, ctx);
        }
        self.pose.clear();
        if let Some(frame) = &self.frame {
            if let Some(clip) = resolve(file, &frame.name) {
                let t = frame.time_ticks / 20.;
                let mut local = ClipContext(t, ctx);
                for (name, bone) in &clip.bones {
                    self.pose.insert(name.clone(), BonePose::sample(bone, t, &mut local));
                }
            }
        }
        if self.transition_left > 0. && self.transition_length > 0 {
            let weight = 1. - self.transition_left / self.transition_length as f32;
            for name in self.source.keys() { self.pose.entry(name.clone()).or_default(); }
            for (name, pose) in &mut self.pose {
                *pose = self.source.get(name).copied().unwrap_or_default().blend(*pose, weight);
            }
        } else { self.source.clear(); }
        &self.pose
    }
}

#[derive(Default)]
pub struct AnimatableManager {
    controllers: Vec<AnimationController>,
}
impl AnimatableManager {
    pub fn add(&mut self, controller: AnimationController) {
        if let Some(existing) = self.controller(&controller.name) { *existing = controller; }
        else { self.controllers.push(controller); }
    }
    pub fn controller(&mut self, name: &str) -> Option<&mut AnimationController> {
        self.controllers.iter_mut().find(|c| c.name == name)
    }
    pub fn trigger_anim(&mut self, controller: &str, name: &str) -> bool {
        self.controller(controller).is_some_and(|c| c.trigger_anim(controller, name))
    }
    pub fn update(&mut self, state: AnimationState, file: &AnimationFile, ctx: &mut dyn MolangContext,
        mut apply: impl FnMut(&Pose)) {
        for controller in &mut self.controllers { apply(controller.update(state.clone(), file, ctx)); }
    }
}

struct Instance {
    seen: Instant,
    age: Option<f32>,
    manager: Arc<OnceLock<Arc<Mutex<AnimatableManager>>>>,
}
#[derive(Default)]
struct Instances<K> {
    entries: BTreeMap<K, Instance>,
    next_sweep: Option<Instant>,
}
/// One cache per animatable type and client world. Explicitly clear on world changes.
#[derive(Default)]
pub struct AnimatableInstanceCache<K = u32>(Mutex<Instances<K>>);
impl<K: Ord> AnimatableInstanceCache<K> {
    pub fn clear(&self) { self.0.lock().unwrap_or_else(|e| e.into_inner()).entries.clear(); }
    pub fn remove(&self, id: K) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).entries.remove(&id);
    }
    pub fn get_manager_for_id(&self, id: K, age: Option<f32>, register: impl FnOnce(&mut AnimatableManager))
        -> Arc<Mutex<AnimatableManager>> {
        let mut cache = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        let fresh = |entry: &Instance| now.duration_since(entry.seen) < Duration::from_secs(30);
        if cache.next_sweep.is_none_or(|deadline| now >= deadline) {
            cache.entries.retain(|_, entry| fresh(entry));
            cache.next_sweep = Some(now + Duration::from_secs(1));
        }
        let entry = cache.entries.entry(id).or_insert_with(|| Instance {
            seen: now, age, manager: Arc::default(),
        });
        if !fresh(entry) || age.zip(entry.age).is_some_and(|(new, old)| new + 1. < old) {
            entry.manager = Arc::default();
            entry.age = None;
        }
        entry.age = age.or(entry.age);
        entry.seen = now;
        let slot = entry.manager.clone();
        drop(cache);
        // Registration is consumer code: do not hold the world-wide lock while it runs.
        slot.get_or_init(|| {
            let mut manager = AnimatableManager::default();
            register(&mut manager);
            Arc::new(Mutex::new(manager))
        }).clone()
    }
}
pub trait GeoEntity {
    fn register_controllers(&self, manager: &mut AnimatableManager);
    fn get_animatable_instance_cache(&self) -> &AnimatableInstanceCache;
    fn manager(&self, id: u32, age: Option<f32>) -> Arc<Mutex<AnimatableManager>> {
        self.get_animatable_instance_cache().get_manager_for_id(id, age, |m| self.register_controllers(m))
    }
    fn trigger_anim(&self, id: u32, controller: &str, name: &str) -> bool {
        self.manager(id, None).lock().unwrap_or_else(|e| e.into_inner()).trigger_anim(controller, name)
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub struct BlockInstance {
    pub dimension: String,
    pub pos: [i32; 3],
}
impl BlockInstance {
    pub fn new(dimension: impl Into<String>, pos: [i32; 3]) -> Self {
        Self { dimension: dimension.into(), pos }
    }
}
pub type BlockInstanceCache = AnimatableInstanceCache<BlockInstance>;
pub trait GeoBlockEntity: Sync {
    fn register_controllers(&self, manager: &mut AnimatableManager);
    fn get_animatable_instance_cache(&self) -> &BlockInstanceCache;
    fn manager(&self, at: BlockInstance, age: Option<f32>) -> Arc<Mutex<AnimatableManager>> {
        self.get_animatable_instance_cache().get_manager_for_id(at, age, |m| self.register_controllers(m))
    }
    fn trigger_anim(&self, at: BlockInstance, controller: &str, name: &str) -> bool {
        self.manager(at, None).lock().unwrap_or_else(|e| e.into_inner()).trigger_anim(controller, name)
    }
}

/// Positive Y rotation in degrees; baked models face north.
pub fn facing_rotation(facing: &str) -> f32 {
    match facing { "east" => -90., "south" => 180., "west" => 90., _ => 0. }
}

pub struct BlockTriggerMessage<'a> {
    pub at: BlockInstance,
    pub controller: &'a str,
    pub name: &'a str,
}
impl<'a> BlockTriggerMessage<'a> {
    fn valid(&self) -> bool {
        !self.at.dimension.is_empty() && self.at.dimension.len() <= 256 && !self.at.dimension.contains('\0')
            && TriggerMessage { entity_id: 0, controller: self.controller, name: self.name }.valid()
    }
    pub fn encode(&self) -> Option<String> {
        let [x,y,z] = self.at.pos;
        self.valid().then(|| format!("{}\0{x}\0{y}\0{z}\0{}\0{}", self.at.dimension, self.controller, self.name))
    }
    pub fn decode(wire: &'a str) -> Option<Self> {
        let mut fields = wire.split('\0');
        let dim = fields.next()?;
        let pos = [fields.next()?.parse().ok()?, fields.next()?.parse().ok()?, fields.next()?.parse().ok()?];
        let msg = Self { at: BlockInstance::new(dim, pos), controller: fields.next()?, name: fields.next()? };
        (fields.next().is_none() && msg.valid()).then_some(msg)
    }
}

/// Wire representation inside a typed play-to-client String payload.
pub struct TriggerMessage<'a> {
    pub entity_id: u32,
    pub controller: &'a str,
    pub name: &'a str,
}
impl<'a> TriggerMessage<'a> {
    pub fn encode(&self) -> Option<String> {
        self.valid().then(|| format!("{}\0{}\0{}", self.entity_id, self.controller, self.name))
    }
    pub fn decode(value: &'a str) -> Option<Self> {
        let (id, rest) = value.split_once('\0')?;
        let (controller, name) = rest.split_once('\0')?;
        let msg = Self { entity_id: id.parse().ok()?, controller, name };
        msg.valid().then_some(msg)
    }
    fn valid(&self) -> bool {
        !self.name.is_empty() && [self.name, self.controller].iter().all(|s| s.len() <= 256 && !s.contains('\0'))
    }
}
