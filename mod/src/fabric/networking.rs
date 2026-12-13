//! `fabric-networking-api-v1`: connection events.

use super::Event;
use crate::pure::payload::{Direction, Endpoint, PayloadType};
use mod_api::ServerHost;
use mod_api::{IPayloadContext, PayloadId, ToClient, ToServer};
use std::sync::Arc;
type Handler = Box<dyn Fn(Vec<u8>, &mut dyn IPayloadContext) -> Result<(), String> + Send + Sync>;
type C2S = ToServer<Vec<u8>>;
type S2C = ToClient<Vec<u8>>;

/// One coordinator per mod registration. Install after collecting both directions.
#[derive(Default)]
pub struct PayloadTypeRegistry {
    server: Direction<C2S, Handler>,
    client: Direction<S2C, Handler>,
}
impl PayloadTypeRegistry {
    pub fn play_c2s(&mut self) -> &mut Direction<C2S, Handler> {
        &mut self.server
    }
    pub fn play_s2c(&mut self) -> &mut Direction<S2C, Handler> {
        &mut self.client
    }
    pub fn install(&mut self, r: &mut dyn mod_api::Registrar, version: &str) -> Result<(), String> {
        self.server.validate()?;
        self.client.validate()?;
        let server = self.server.close()?;
        let mut client = self.client.close()?;
        crate::network::register(r, version, |p| {
            for (id, (slot, h)) in server {
                let key = PayloadId(id.into());
                let token = if let Some((other, g)) = client.remove(id) {
                    let (s, c) = p.play_bidirectional_typed(key, h, g);
                    other.set(c).map_err(|_| "duplicate installation")?;
                    s
                } else {
                    p.play_to_server_typed(key, h)
                };
                slot.set(token).map_err(|_| "duplicate installation")?;
            }
            for (id, (slot, h)) in client {
                slot.set(p.play_to_client_typed(PayloadId(id.into()), h))
                    .map_err(|_| "duplicate installation")?;
            }
            Ok(())
        })
    }
}
macro_rules! receiver {
    ($direction:ident) => {
        pub fn register_global_receiver<T:'static>(
            registry:&mut PayloadTypeRegistry, ty:PayloadType<T>,
            handler:impl Fn(T,&mut dyn IPayloadContext)->Result<(),String> + Send + Sync + 'static
        )->Result<(),String> {
            registry.$direction.receive(ty,|codec|Box::new(crate::network::receiver(codec,handler)))
        }
    };
}

/// Fabric-shaped sends over the SDK's negotiated play payload tokens.
pub struct ServerPlayNetworking;
impl ServerPlayNetworking {
    receiver!(server);
    pub fn send_frame<T>(
        host: &mut dyn ServerHost,
        player: mod_api::PlayerRef,
        endpoint: &Endpoint<T, S2C>,
        value: &T,
    ) -> Result<mod_api::PayloadAccepted, String> {
        let bytes = endpoint
            .codec
            .encode_frame(value)
            .map_err(|e| format!("{e:?}"))?;
        endpoint
            .token()?
            .send(host, player, &bytes)
            .map_err(|e| format!("{e:?}"))
    }
    /// Register the payload and its server receiver together during mod registration.
    pub fn register_typed_receiver<T: mod_api::PayloadCodec + 'static>(
        registrar: &mut mod_api::PayloadRegistrar<'_>,
        id: mod_api::PayloadId,
        handler: impl Fn(T, &mut dyn mod_api::IPayloadContext) -> Result<(), String>
            + Send
            + Sync
            + 'static,
    ) -> mod_api::ToServer<T> {
        registrar.play_to_server_typed(id, handler)
    }
    pub fn send<T: mod_api::PayloadCodec>(
        host: &mut dyn mod_api::ServerHost,
        player: mod_api::PlayerRef,
        token: &mod_api::ToClient<T>,
        value: &T,
    ) -> Result<mod_api::PayloadAccepted, mod_api::PayloadSendError> {
        token.send(host, player, value)
    }
}
pub struct ClientPlayNetworking;
impl ClientPlayNetworking {
    receiver!(client);
    pub fn send_frame<T>(
        host: &mut dyn mod_api::ClientHost,
        endpoint: &Endpoint<T, C2S>,
        value: &T,
    ) -> Result<mod_api::PayloadAccepted, String> {
        let bytes = endpoint
            .codec
            .encode_frame(value)
            .map_err(|e| format!("{e:?}"))?;
        endpoint
            .token()?
            .send(host, &bytes)
            .map_err(|e| format!("{e:?}"))
    }
    /// Register the payload and its client receiver together during mod registration.
    pub fn register_typed_receiver<T: mod_api::PayloadCodec + 'static>(
        registrar: &mut mod_api::PayloadRegistrar<'_>,
        id: mod_api::PayloadId,
        handler: impl Fn(T, &mut dyn mod_api::IPayloadContext) -> Result<(), String>
            + Send
            + Sync
            + 'static,
    ) -> mod_api::ToClient<T> {
        registrar.play_to_client_typed(id, handler)
    }
    pub fn send<T: mod_api::PayloadCodec>(
        host: &mut dyn mod_api::ClientHost,
        token: &mod_api::ToServer<T>,
        value: &T,
    ) -> Result<mod_api::PayloadAccepted, mod_api::PayloadSendError> {
        token.send(host, value)
    }
}

/// A join or disconnect listener: the server, the player's UUID and name.
pub type ConnectionCallback = dyn Fn(&mut dyn ServerHost, u128, &str) + Send + Sync;

impl Event<ConnectionCallback> {
    /// Adds a listener.
    pub fn register(
        &self,
        listener: impl Fn(&mut dyn ServerHost, u128, &str) + Send + Sync + 'static,
    ) {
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
