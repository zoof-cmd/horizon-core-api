//! Game-independent GeckoLib-style animation descriptions.
use std::borrow::Cow;
use std::collections::BTreeMap;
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
                return name.map(|name| PlaybackFrame { name: name.into(), time_ticks: time });
            }
            if holding {
                self.time = (self.time + remaining).min(duration);
                return name.map(|name| PlaybackFrame { name: name.into(), time_ticks: self.time });
            }
            let left = (duration - self.time).max(0.0);
            if remaining < left {
                self.time += remaining;
                return name.map(|name| PlaybackFrame { name: name.into(), time_ticks: self.time });
            }
            remaining -= left;
            self.stage += 1;
            self.time = 0.0;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayState { Continue, Stop }

/// Input to a controller predicate. Age includes the partial tick.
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
}
impl<K> Default for AnimationController<K> {
    fn default() -> Self {
        Self { native: None, name: String::new(), predicate: Box::new(|_| PlayState::Continue),
            playback: Playback::default(), last_age: None, transition_length: 0, transition_left: 0.,
            source: Pose::new(), pose: Pose::new(), frame: None,
            triggers: BTreeMap::new(), triggered: false }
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
        self.frame = None;
        self.last_age = None;
        self.transition_left = self.transition_length as f32;
        if self.transition_length > 0 { self.source.clone_from(&self.pose); }
    }
    pub fn frame(&self) -> Option<&PlaybackFrame> { self.frame.as_ref() }
}
impl AnimationController {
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
        let blend = delta.min(self.transition_left);
        self.transition_left -= blend;
        self.frame = self.playback.advance(delta - blend, |name| Some(resolve(file, name)?.animation_length * 20.));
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
