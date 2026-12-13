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
