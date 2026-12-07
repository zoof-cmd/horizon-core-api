//! Cancellable callbacks in registration order. The first `Cancel` stops later callbacks.
//! Block/item callbacks run on both logical sides; attack is server-only. A block click
//! cancelled with `Pass` can still fall through to item use; choose `Fail` to deny it.
use crate::pure::event::Event;
use mod_api::*;
use std::sync::Arc;

pub type RightClickItemEventCallback = dyn Fn(&mut HostSide, &mut RightClickItemEvent<'_>) -> Flow + Send + Sync;
pub static RIGHT_CLICK_ITEM: Event<RightClickItemEventCallback> = Event::new();
impl Event<RightClickItemEventCallback> {
    pub fn register(&self, callback: impl Fn(&mut HostSide, &mut RightClickItemEvent<'_>) -> Flow + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

pub type RightClickBlockEventCallback = dyn Fn(&mut HostSide, &mut RightClickBlockEvent<'_>) -> Flow + Send + Sync;
pub static RIGHT_CLICK_BLOCK: Event<RightClickBlockEventCallback> = Event::new();
impl Event<RightClickBlockEventCallback> {
    pub fn register(&self, callback: impl Fn(&mut HostSide, &mut RightClickBlockEvent<'_>) -> Flow + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

pub type AttackEntityEventCallback = dyn Fn(&mut dyn ServerHost, &mut AttackEntityEvent<'_>) -> Flow + Send + Sync;
pub static ATTACK_ENTITY: Event<AttackEntityEventCallback> = Event::new();
impl Event<AttackEntityEventCallback> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mut AttackEntityEvent<'_>) -> Flow + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
