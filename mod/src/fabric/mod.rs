//! The Fabric API layer: Fabric's names over the shared core.
//!
//! ```ignore
//! use horizon_core_api::fabric::ServerTickEvents;
//! ServerTickEvents::END_SERVER_TICK.register(|server| { /* every tick */ });
//! ```

mod lifecycle;
mod networking;

pub use crate::pure::event::Event;
pub use lifecycle::{ClientTickEvents, ServerLifecycleEvents, ServerTickEvents};
pub use networking::ServerPlayConnectionEvents;
pub mod config;
pub use config::{AutoConfig, MidnightConfig};

pub struct CommandRegistrationCallback;
impl CommandRegistrationCallback {
    pub const EVENT: &'static Event<crate::commands::Registration> = &crate::commands::REGISTRATION;
}
pub struct ServerMessageEvents;
impl ServerMessageEvents {
    pub const ALLOW_CHAT_MESSAGE: &'static Event<crate::messages::AllowServerChat> = &crate::messages::ALLOW_SERVER;
    pub const CHAT_MESSAGE: &'static Event<crate::messages::ServerChat> = &crate::messages::SERVER;
}
pub struct ClientSendMessageEvents;
impl ClientSendMessageEvents {
    pub const ALLOW_CHAT: &'static Event<crate::messages::AllowClientChat> = &crate::messages::ALLOW_SEND;
    pub const CHAT: &'static Event<crate::messages::ClientChat> = &crate::messages::SEND;
}
pub struct ClientReceiveMessageEvents;
impl ClientReceiveMessageEvents {
    pub const ALLOW_CHAT: &'static Event<crate::messages::AllowClientReceive> = &crate::messages::ALLOW_RECEIVE;
    pub const CHAT: &'static Event<crate::messages::ClientReceive> = &crate::messages::RECEIVE;
}

static AFTER_RESPAWN: Event<networking::ConnectionCallback> = Event::new();
pub struct ServerPlayerEvents;
impl ServerPlayerEvents {
    pub const COPY_FROM: &'static Event<crate::entity_events::CopyPlayer> = &crate::entity_events::COPY_FROM;
    /// Death respawns only; the old player is not provided by this hook.
    pub const AFTER_RESPAWN: &'static Event<networking::ConnectionCallback> = &AFTER_RESPAWN;
}

/// Server death phases; the pinned SDK excludes the ender dragon.
pub struct ServerLivingEntityEvents;
impl ServerLivingEntityEvents {
    pub const ALLOW_DEATH: &'static Event<crate::entity_events::AllowDeath> = &crate::entity_events::ALLOW_DEATH;
    pub const AFTER_DEATH: &'static Event<crate::entity_events::AfterDeath> = &crate::entity_events::AFTER_DEATH;
}
pub struct ServerEntityEvents;
impl ServerEntityEvents {
    pub const ENTITY_LOAD: &'static Event<crate::entity_events::EntityLifecycle> = &crate::entity_events::ENTITY_LOAD;
    pub const ENTITY_UNLOAD: &'static Event<crate::entity_events::EntityLifecycle> = &crate::entity_events::ENTITY_UNLOAD;
}
pub struct ServerWorldEvents;
impl ServerWorldEvents {
    pub const LOAD: &'static Event<crate::entity_events::WorldLifecycle> = &crate::entity_events::WORLD_LOAD;
    pub const UNLOAD: &'static Event<crate::entity_events::WorldLifecycle> = &crate::entity_events::WORLD_UNLOAD;
}
pub struct EntitySleepEvents;
impl EntitySleepEvents {
    pub const ALLOW_SLEEPING: &'static Event<crate::entity_events::AllowSleeping> = &crate::entity_events::ALLOW_SLEEPING;
    pub const STOP_SLEEPING: &'static Event<crate::entity_events::StopSleeping> = &crate::entity_events::STOP_SLEEPING;
}

/// Fabric-shaped registration callbacks; register listeners before the SDK client phase.
pub struct EntityRendererRegistry;
impl EntityRendererRegistry {
    pub const EVENT: &'static Event<crate::client::EntityRenderersCallback> = &crate::client::ENTITY_RENDERERS;

    /// Queue a renderer factory for the client registration phase.
    /// Horizon does not expose Java's renderer-provider context.
    pub fn register(
        entity_type: impl Into<String>,
        factory: impl Fn() -> std::sync::Arc<dyn mod_api::EntityRenderer> + Send + Sync + 'static,
    ) {
        let entity_type = entity_type.into();
        Self::EVENT.register(move |_, event| event.renderers.register(entity_type.clone(), factory()));
    }
}
pub struct EntityModelLayerRegistry;
impl EntityModelLayerRegistry {
    pub const EVENT: &'static Event<crate::client::LayerDefinitionsCallback> = &crate::client::LAYER_DEFINITIONS;

    /// Queue a model-layer provider for the client registration phase.
    pub fn register_model_layer(
        layer: impl Into<String>,
        provider: impl Fn() -> mod_api::LayerDefinition + Send + Sync + 'static,
    ) {
        let layer = layer.into();
        Self::EVENT.register(move |_, event| event.layers.push((layer.clone(), provider())));
    }
}
pub struct LivingEntityFeatureRendererRegistrationCallback;
impl LivingEntityFeatureRendererRegistrationCallback {
    pub const EVENT: &'static Event<crate::client::EntityLayersCallback> = &crate::client::ENTITY_LAYERS;
}

pub use crate::menu::ExtendedScreenHandlerType;
pub use crate::menu::HandledScreens;
pub use crate::transfer::{SimpleInventory, InventoryStorage};

/// Fabric-shaped interaction callbacks. See `interaction` for SDK timing and return values.
pub struct UseEntityCallback;
impl UseEntityCallback {
    pub const EVENT: &'static Event<crate::interaction::UseEntityCallbackFn> = &crate::interaction::USE_ENTITY;
}
pub struct AttackBlockCallback;
impl AttackBlockCallback {
    pub const EVENT: &'static Event<crate::interaction::AttackBlockCallbackFn> = &crate::interaction::ATTACK_BLOCK;
}
pub struct PlayerBlockBreakEvents;
impl PlayerBlockBreakEvents {
    pub const BEFORE: &'static Event<crate::interaction::BeforeBlockBreakCallback> = &crate::interaction::BEFORE_BLOCK_BREAK;
    /// Stub: the SDK does not expose a confirmed successful player break phase.
    pub const AFTER: &'static Event<crate::interaction::BlockBreakNotification> = &crate::interaction::AFTER_BLOCK_BREAK;
    /// Stub: the SDK does not expose Fabric's cancelled-break phase.
    pub const CANCELED: &'static Event<crate::interaction::BlockBreakNotification> = &crate::interaction::CANCELED_BLOCK_BREAK;
}

/// Fabric-shaped component descriptor and registration callback.
pub use crate::components::DataComponentType;
pub struct DataComponentRegistry;
impl DataComponentRegistry {
    pub const EVENT: &'static Event<crate::components::RegisterComponentTypes> = &crate::components::COMPONENT_TYPES;
}
