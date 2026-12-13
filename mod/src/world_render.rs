//! World-stage geometry callbacks, called while the view is extracted.
use crate::pure::event::Event;
use mod_api::{ClientHost, RenderLevelStageEvent};
use std::sync::Arc;

pub type RenderCallback = dyn Fn(&dyn ClientHost, &mut RenderLevelStageEvent<'_>) + Send + Sync;
pub static STAGE: Event<RenderCallback> = Event::new();
pub static LAST: Event<RenderCallback> = Event::new();
pub type BlockOutlineCallback = dyn Fn(&dyn ClientHost, &mut mod_api::BlockHighlightEvent) -> mod_api::Flow + Send + Sync;
pub static BLOCK_OUTLINE: Event<BlockOutlineCallback> = Event::new();
impl Event<BlockOutlineCallback> {
    pub fn register(&self, callback: impl Fn(&dyn ClientHost, &mut mod_api::BlockHighlightEvent) -> mod_api::Flow + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
pub struct RenderLevelStageArgs<'a> {
    pub host: &'a dyn ClientHost,
    pub stage: mod_api::RenderLevelStage,
    pub view: &'a mod_api::WorldRenderView,
    pub draw: &'a mut dyn mod_api::WorldDrawContext,
}
pub struct RenderLevelStageEventBus;
impl crate::forge::BusEvent for RenderLevelStageEventBus {
    type Args<'a> = RenderLevelStageArgs<'a>;
}
impl Event<RenderCallback> {
    pub fn register(&self, callback: impl Fn(&dyn ClientHost, &mut RenderLevelStageEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
