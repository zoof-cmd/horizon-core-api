//! The NeoForge layer: NeoForge's names over the shared core.
//!
//! ```ignore
//! use horizon_core_api::forge::{NeoForge, event::tick::ServerTickEvent};
//! NeoForge::EVENT_BUS.add_listener::<ServerTickEvent::Post>(|e| { /* e.host */ });
//! ```

pub mod event;
mod channel;
pub use channel::{NetworkRegistry,SimpleChannel,MessageBuilder,PlayerTarget};
pub use mod_api::{IPayloadContext, RegisterPayloadHandlersEvent};

/// NeoForge-shaped distributors; return values describe local queueing only.
pub struct PacketDistributor;
impl PacketDistributor {
    pub fn send_to_player<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ServerHost, player: mod_api::PlayerRef, token: &mod_api::ToClient<T>, value: &T) -> Result<mod_api::PayloadAccepted, mod_api::PayloadSendError> {
        token.send(host, player, value)
    }
    pub fn send_to_server<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ClientHost, token: &mod_api::ToServer<T>, value: &T) -> Result<mod_api::PayloadAccepted, mod_api::PayloadSendError> {
        token.send(host, value)
    }
    pub fn send_to_all_players<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ServerHost, token: &mod_api::ToClient<T>, value: &T) -> Result<Vec<(mod_api::PlayerRef, Result<mod_api::PayloadAccepted, mod_api::PayloadSendError>)>, mod_api::PayloadSendError> {
        token.send_to_all(host, value)
    }
    pub fn send_to_players_tracking_entity<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ServerHost, entity: mod_api::EntityRef, token: &mod_api::ToClient<T>, value: &T) -> Result<Vec<(mod_api::PlayerRef, Result<mod_api::PayloadAccepted, mod_api::PayloadSendError>)>, mod_api::PayloadSendError> {
        token.send_tracking_entity(host, entity, value)
    }
    pub fn send_to_players_near<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef, center: [f64; 3], radius: f64, exclude: Option<mod_api::PlayerRef>, token: &mod_api::ToClient<T>, value: &T) -> Result<Vec<(mod_api::PlayerRef, Result<mod_api::PayloadAccepted, mod_api::PayloadSendError>)>, mod_api::PayloadSendError> {
        token.send_near(host, level, center, radius, exclude, value)
    }
}

pub use crate::pure::bus::{BusEvent, EventBus, EventPriority};

static EVENT_BUS: EventBus = EventBus::new();

/// NeoForge's `NeoForge` class: the game event bus.
pub struct NeoForge;

impl NeoForge {
    /// `NeoForge.EVENT_BUS`.
    pub const EVENT_BUS: &'static EventBus = &EVENT_BUS;
}

/// NeoForge-shaped typed NBT component descriptor.
pub use crate::components::DataComponentType;
