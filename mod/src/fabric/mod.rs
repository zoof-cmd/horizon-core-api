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

/// Fabric-shaped registration callbacks; register listeners before the SDK client phase.
pub struct EntityRendererRegistry;
impl EntityRendererRegistry {
    pub const EVENT: &'static Event<crate::client::EntityRenderersCallback> = &crate::client::ENTITY_RENDERERS;
}
pub struct EntityModelLayerRegistry;
impl EntityModelLayerRegistry {
    pub const EVENT: &'static Event<crate::client::LayerDefinitionsCallback> = &crate::client::LAYER_DEFINITIONS;
}
pub struct LivingEntityFeatureRendererRegistrationCallback;
impl LivingEntityFeatureRendererRegistrationCallback {
    pub const EVENT: &'static Event<crate::client::EntityLayersCallback> = &crate::client::ENTITY_LAYERS;
}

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
