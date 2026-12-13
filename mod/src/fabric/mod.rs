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
pub use crate::saved::{SavedData as PersistentState, DataStorage as PersistentStateManager, Factory, LevelData};
pub use crate::rules::{GameRules as GameRuleRegistry, Category, GameRuleFactory, LevelRules};

type AllowDamage = dyn Fn(&mod_api::LivingIncomingDamageEvent<'_>) -> bool + Send + Sync;
pub(crate) static ALLOW_DAMAGE: crate::pure::event::Event<AllowDamage> = crate::pure::event::Event::new();
pub struct ServerLivingEntityEvents;
impl ServerLivingEntityEvents {
    pub const ALLOW_DAMAGE: &'static crate::pure::event::Event<AllowDamage> = &ALLOW_DAMAGE;
}
impl crate::pure::event::Event<AllowDamage> {
    pub fn register(&self, f: impl Fn(&mod_api::LivingIncomingDamageEvent<'_>) -> bool + Send + Sync + 'static) {
        self.register_arc(std::sync::Arc::new(f));
    }
}
