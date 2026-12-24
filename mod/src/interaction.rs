//! Cancellable callbacks in registration order. The first `Cancel` stops later callbacks.
//! Block/item callbacks run on both logical sides; attack is server-only. A block click
//! cancelled with `Pass` can still fall through to item use; choose `Fail` to deny it.
use crate::pure::event::Event;
use mod_api::*;
use std::sync::Arc;

// Register on the existing lists so mixed registrations preserve order.
macro_rules! use_callback {
    ($name:ident, $list:ident, $event:ident) => {
        pub struct $name;
        impl $name {
            pub const EVENT: Self = Self;
            pub fn register(&self, f: impl Fn(&mut HostSide, &mut $event<'_>) -> InteractionResult + Send + Sync + 'static) {
                $list.register(move |host, event| {
                    let result = f(host, event);
                    if result == InteractionResult::Pass { return Flow::Continue; }
                    *event.cancellation_result = result;
                    Flow::Cancel
                });
            }
        }
    };
}
use_callback!(UseBlockCallback, RIGHT_CLICK_BLOCK, RightClickBlockEvent);
use_callback!(UseItemCallback, RIGHT_CLICK_ITEM, RightClickItemEvent);

pub struct AttackEntityCallback;
impl AttackEntityCallback {
    pub const EVENT: Self = Self;
    pub fn register(&self, f: impl Fn(&mut dyn ServerHost, &mut AttackEntityEvent<'_>) -> InteractionResult + Send + Sync + 'static) {
        ATTACK_ENTITY.register(move |host, event| {
            if f(host, event) == InteractionResult::Pass { Flow::Continue } else { Flow::Cancel }
        });
    }
}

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

    /// Register a callback with the SDK's clicker, when available. No
    /// nearby-player guess is made.
    pub fn register_with_player(&self, callback: impl Fn(&mut HostSide, Option<PlayerRef>, &mut EntityInteractEvent<'_>) -> Option<InteractionResult> + Send + Sync + 'static) {
        self.register(move |host, event| {
            let actor = match host {
                HostSide::Client(client) => client.local_player(),
                HostSide::Server(server) => server.acting_player(),
            };
            callback(host, actor, event)
        });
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
