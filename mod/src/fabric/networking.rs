//! `fabric-networking-api-v1`: connection events.

use super::Event;
use mod_api::ServerHost;
use std::sync::Arc;

/// A join or disconnect listener: the server, the player's UUID and name.
pub type ConnectionCallback = dyn Fn(&mut dyn ServerHost, u128, &str) + Send + Sync;

impl Event<ConnectionCallback> {
    /// Adds a listener.
    pub fn register(&self, listener: impl Fn(&mut dyn ServerHost, u128, &str) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }

    pub(crate) fn invoke(&self, host: &mut dyn ServerHost, player: u128, name: &str) {
        for listener in self.listeners() {
            listener(&mut *host, player, name);
        }
    }
}

static JOIN: Event<ConnectionCallback> = Event::new();
static DISCONNECT: Event<ConnectionCallback> = Event::new();

/// Fabric's `ServerPlayConnectionEvents`.
pub struct ServerPlayConnectionEvents;

impl ServerPlayConnectionEvents {
    /// A player logged in (Horizon's `player_logged_in`).
    pub const JOIN: &'static Event<ConnectionCallback> = &JOIN;
    /// A player logged out (Horizon's `player_logged_out`).
    pub const DISCONNECT: &'static Event<ConnectionCallback> = &DISCONNECT;
}
