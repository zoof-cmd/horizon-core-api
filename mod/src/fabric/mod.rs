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

/// Screen lifecycle observations. Filter by the SDK's screen identity in each callback.
pub struct ScreenEvents;
impl ScreenEvents {
    pub const AFTER_INIT: &'static Event<crate::screens::AfterInit> = &crate::screens::AFTER_INIT;
    pub const REMOVE: &'static Event<crate::screens::Remove> = &crate::screens::REMOVE;
    pub const AFTER_RENDER: &'static Event<crate::client::ScreenRenderPostEventCallback> = &crate::client::SCREEN_RENDER_POST;
}

/// Register using the consuming mod's own registrar, not the library's registrar.
pub struct KeyBindingHelper;
impl KeyBindingHelper {
    pub fn register_key_binding(registrar: &mut dyn mod_api::Registrar, owner: &str, mapping: mod_api::KeyRegistration) -> crate::key_mapping::KeyMapping {
        crate::key_mapping::KeyMapping::register(registrar, owner, mapping)
    }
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
