//! `fabric-networking-api-v1`: connection events.

use super::Event;
use mod_api::ServerHost;
use std::sync::Arc;

/// Fabric-shaped sends over the SDK's negotiated play payload tokens.
pub struct ServerPlayNetworking;
impl ServerPlayNetworking {
    /// Register the payload and its server receiver together during mod registration.
    pub fn register_global_receiver<T: mod_api::PayloadCodec + 'static>(
        registrar: &mut mod_api::PayloadRegistrar<'_>,
        id: mod_api::PayloadId,
        handler: impl Fn(T, &mut dyn mod_api::IPayloadContext) -> Result<(), String> + Send + Sync + 'static,
    ) -> mod_api::ToServer<T> {
        registrar.play_to_server_typed(id, handler)
    }
    pub fn send<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ServerHost, player: mod_api::PlayerRef, token: &mod_api::ToClient<T>, value: &T) -> Result<mod_api::PayloadAccepted, mod_api::PayloadSendError> {
        token.send(host, player, value)
    }
}
pub struct ClientPlayNetworking;
impl ClientPlayNetworking {
    /// Register the payload and its client receiver together during mod registration.
    pub fn register_global_receiver<T: mod_api::PayloadCodec + 'static>(
        registrar: &mut mod_api::PayloadRegistrar<'_>,
        id: mod_api::PayloadId,
        handler: impl Fn(T, &mut dyn mod_api::IPayloadContext) -> Result<(), String> + Send + Sync + 'static,
    ) -> mod_api::ToClient<T> {
        registrar.play_to_client_typed(id, handler)
    }
    pub fn send<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ClientHost, token: &mod_api::ToServer<T>, value: &T) -> Result<mod_api::PayloadAccepted, mod_api::PayloadSendError> {
        token.send(host, value)
    }
}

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
