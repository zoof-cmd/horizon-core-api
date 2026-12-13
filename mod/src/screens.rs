//! Screen lifecycle callbacks over Horizon's observed screen phases.
use crate::pure::event::Event;
use mod_api::{ClientHost, ScreenClosingEvent, ScreenInitPostEvent};
use std::sync::Arc;

pub type AfterInit = dyn Fn(&dyn ClientHost, &mut ScreenInitPostEvent<'_>) + Send + Sync;
pub static AFTER_INIT: Event<AfterInit> = Event::new();
impl Event<AfterInit> {
    pub fn register(&self, callback: impl Fn(&dyn ClientHost, &mut ScreenInitPostEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

pub type Remove = dyn Fn(&dyn ClientHost, &mut ScreenClosingEvent<'_>) + Send + Sync;
pub static REMOVE: Event<Remove> = Event::new();
impl Event<Remove> {
    pub fn register(&self, callback: impl Fn(&dyn ClientHost, &mut ScreenClosingEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
