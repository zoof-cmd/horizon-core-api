//! Per-animatable playback controller over Horizon baked bone animation clips.
use mod_api::{AnimationState, KeyframeAnimation, ModelPart};
pub use crate::pure::geckolib::{AnimationStage, DefaultAnimations, Playback, PlaybackFrame, RawAnimation};

/// Keep one controller per animated instance (not one per entity type).
pub struct AnimationController<K> {
    selected: Option<K>,
    clock: AnimationState,
}
impl<K: Eq> Default for AnimationController<K> {
    fn default() -> Self { Self { selected: None, clock: AnimationState::new() } }
}
impl<K: Eq> AnimationController<K> {
    /// Selecting the same clip on successive render frames preserves playback time.
    pub fn play(&mut self, key: K, tick: i32) {
        if self.selected.as_ref() != Some(&key) {
            self.clock.start(tick);
            self.selected = Some(key);
        }
    }
    pub fn stop(&mut self) { self.selected = None; self.clock.stop(); }
    pub fn selected(&self) -> Option<&K> { self.selected.as_ref() }
    /// Apply after resetting the model pose; `age` is the interpolated entity age in ticks.
    pub fn apply<'a>(&self, root: &mut ModelPart, age: f32, resolve: impl FnOnce(&K) -> Option<&'a KeyframeAnimation>) {
        if let Some(clip) = self.selected.as_ref().and_then(resolve) { clip.apply(root, &self.clock, age); }
    }
}
