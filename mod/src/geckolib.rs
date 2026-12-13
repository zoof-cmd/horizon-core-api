//! Per-animatable playback controller over Horizon baked bone animation clips.
use mod_api::{KeyframeAnimation, ModelPart};
pub use crate::pure::geckolib::*;

impl<K: Eq> AnimationController<K> {
    /// Apply after resetting the model pose; `age` is the interpolated entity age in ticks.
    pub fn apply<'a>(&self, root: &mut ModelPart, age: f32, resolve: impl FnOnce(&K) -> Option<&'a KeyframeAnimation>) {
        if let (Some(clip), Some(tick)) = (self.selected().and_then(resolve), self.start_tick()) {
            let mut clock = mod_api::AnimationState::new();
            clock.start(tick);
            clip.apply(root, &clock, age);
        }
    }
}
