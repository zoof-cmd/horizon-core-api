//! Game-independent GeckoLib-style animation descriptions.

/// One stage in an animation sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnimationStage {
    Play(String),
    Loop(String),
    Wait(u32),
    Hold(String),
}

/// Ordered animation stages. A loop or a hold does not advance on its own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawAnimation {
    stages: Vec<AnimationStage>,
}

impl RawAnimation {
    pub fn begin() -> Self { Self::default() }
    pub fn then_play(mut self, name: impl Into<String>) -> Self {
        self.stages.push(AnimationStage::Play(name.into())); self
    }
    pub fn then_loop(mut self, name: impl Into<String>) -> Self {
        self.stages.push(AnimationStage::Loop(name.into())); self
    }
    pub fn then_wait(mut self, ticks: u32) -> Self {
        self.stages.push(AnimationStage::Wait(ticks)); self
    }
    pub fn then_play_and_hold(mut self, name: impl Into<String>) -> Self {
        self.stages.push(AnimationStage::Hold(name.into())); self
    }
    pub fn stages(&self) -> &[AnimationStage] { &self.stages }
}

/// Conventional clip names; the animation asset must define the chosen name.
pub struct DefaultAnimations;
impl DefaultAnimations {
    pub const IDLE: &'static str = "animation.model.idle";
    pub const WALK: &'static str = "animation.model.walk";
    pub const RUN: &'static str = "animation.model.run";
    pub const ATTACK: &'static str = "animation.model.attack";
    pub const DEATH: &'static str = "animation.model.death";
}
