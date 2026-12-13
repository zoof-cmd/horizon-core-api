//! Game-independent GeckoLib-style animation descriptions.
use std::borrow::Cow;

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
