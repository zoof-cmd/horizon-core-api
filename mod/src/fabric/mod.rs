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
pub struct ColorProviderRegistry;
impl ColorProviderRegistry {
    pub const ITEM: ItemColorRegistry = ItemColorRegistry;
    pub fn register_item_source(id: &str, evaluator: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::ItemTintSourceEvent<'_>) + Send + Sync + 'static) -> bool {
        crate::item_models::register_tint(id, evaluator)
    }
}
pub struct ItemColorRegistry;
impl ItemColorRegistry {
    /// Register a named model tint source; the model JSON must refer to it.
    pub fn register(&self, id: &str, evaluator: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::ItemTintSourceEvent<'_>) + Send + Sync + 'static) -> bool {
        crate::item_models::register_tint(id, evaluator)
    }
}
pub struct ItemProperties;
impl ItemProperties {
    /// Register a numeric `range_dispatch` property, not a legacy per-item predicate.
    pub fn register(id: &str, evaluator: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::ItemModelRangePropertyEvent<'_>) + Send + Sync + 'static) -> bool {
        crate::item_models::register_range(id, evaluator)
    }
    pub fn register_range(id: &str, evaluator: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::ItemModelRangePropertyEvent<'_>) + Send + Sync + 'static) -> bool {
        crate::item_models::register_range(id, evaluator)
    }
    pub fn register_select(id: &str, evaluator: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::ItemModelSelectPropertyEvent<'_>) + Send + Sync + 'static) -> bool {
        crate::item_models::register_select(id, evaluator)
    }
}
pub struct ItemTooltipCallback;
impl ItemTooltipCallback {
    pub const EVENT: &'static Event<crate::client::ItemTooltipEventCallback> = &crate::client::ITEM_TOOLTIP;
}
pub struct HudRenderCallback;
impl HudRenderCallback {
    pub const EVENT: &'static Event<crate::hud::HudCallback> = &crate::hud::HUD_RENDER;
}
pub struct HudLayerRegistrationCallback;
impl HudLayerRegistrationCallback {
    pub const EVENT: &'static Event<crate::client::RegisterGuiLayersEventCallback> = &crate::client::REGISTER_GUI_LAYERS;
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
