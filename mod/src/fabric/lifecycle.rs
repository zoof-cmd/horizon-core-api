//! `fabric-lifecycle-events-v1`: server and client ticks.

use super::Event;
use mod_api::{ClientHost, ServerHost};
use std::sync::Arc;

/// A server tick listener: Fabric's `ServerTickEvents.StartTick` / `EndTick`.
pub type ServerTickCallback = dyn Fn(&mut dyn ServerHost) + Send + Sync;
/// A client tick listener: Fabric's `ClientTickEvents.StartTick` / `EndTick`.
pub type ClientTickCallback = dyn Fn(&mut dyn ClientHost) + Send + Sync;

impl Event<ServerTickCallback> {
    /// Adds a listener.
    pub fn register(&self, listener: impl Fn(&mut dyn ServerHost) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }

    pub(crate) fn invoke(&self, host: &mut dyn ServerHost) {
        for listener in self.listeners() {
            listener(&mut *host);
        }
    }
}

impl Event<ClientTickCallback> {
    /// Adds a listener.
    pub fn register(&self, listener: impl Fn(&mut dyn ClientHost) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }

    pub(crate) fn invoke(&self, host: &mut dyn ClientHost) {
        for listener in self.listeners() {
            listener(&mut *host);
        }
    }
}

static START_SERVER_TICK: Event<ServerTickCallback> = Event::new();
static END_SERVER_TICK: Event<ServerTickCallback> = Event::new();
static START_CLIENT_TICK: Event<ClientTickCallback> = Event::new();
static END_CLIENT_TICK: Event<ClientTickCallback> = Event::new();

/// Fabric's `ServerTickEvents`.
pub struct ServerTickEvents;

impl ServerTickEvents {
    /// Before the server ticks any level (Horizon's `server_tick`, `ServerTickStart`).
    pub const START_SERVER_TICK: &'static Event<ServerTickCallback> = &START_SERVER_TICK;
    /// After the server ticked every level (Horizon's `server_tick`, `ServerTickEnd`).
    pub const END_SERVER_TICK: &'static Event<ServerTickCallback> = &END_SERVER_TICK;
}

/// Fabric's `ClientTickEvents`.
pub struct ClientTickEvents;

impl ClientTickEvents {
    /// At the start of the client tick (Horizon's `client_tick_pre`).
    pub const START_CLIENT_TICK: &'static Event<ClientTickCallback> = &START_CLIENT_TICK;
    /// At the end of the client tick (Horizon's `client_tick_post`).
    pub const END_CLIENT_TICK: &'static Event<ClientTickCallback> = &END_CLIENT_TICK;
}
