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

/// Entity-use callbacks return `None` to pass, or an SDK result to handle the interaction.
pub type UseEntityCallbackFn = dyn Fn(&mut HostSide, &mut EntityInteractEvent<'_>) -> Option<InteractionResult> + Send + Sync;
pub static USE_ENTITY: Event<UseEntityCallbackFn> = Event::new();
impl Event<UseEntityCallbackFn> {
    pub fn register(&self, callback: impl Fn(&mut HostSide, &mut EntityInteractEvent<'_>) -> Option<InteractionResult> + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

/// Server-side start of a block attack; the SDK does not expose Fabric's client phase here.
pub type AttackBlockCallbackFn = dyn Fn(&mut dyn ServerHost, &mut LeftClickBlockEvent) -> Flow + Send + Sync;
pub static ATTACK_BLOCK: Event<AttackBlockCallbackFn> = Event::new();
impl Event<AttackBlockCallbackFn> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mut LeftClickBlockEvent) -> Flow + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

/// Server-side pre-destruction callback. `false` prevents the break.
pub type BeforeBlockBreakCallback = dyn Fn(&mut dyn ServerHost, &mut BreakBlockEvent<'_>) -> bool + Send + Sync;
pub static BEFORE_BLOCK_BREAK: Event<BeforeBlockBreakCallback> = Event::new();
impl Event<BeforeBlockBreakCallback> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mut BreakBlockEvent<'_>) -> bool + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

/// Placeholder notification signature; the pinned SDK has no corresponding post/cancel phase.
pub type BlockBreakNotification = dyn Fn(&mut dyn ServerHost, [i32; 3]) + Send + Sync;
pub static AFTER_BLOCK_BREAK: Event<BlockBreakNotification> = Event::new();
pub static CANCELED_BLOCK_BREAK: Event<BlockBreakNotification> = Event::new();
impl Event<BlockBreakNotification> {
    /// Registers a listener, but it will not be invoked until the SDK exposes the required phase.
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, [i32; 3]) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
