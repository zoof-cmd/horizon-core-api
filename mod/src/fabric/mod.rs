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

/// Fabric-style per-tab callback; Horizon supports appending entries only.
pub struct ItemGroupEvents;
pub struct ModifyEntriesEvent { tab: String }
impl ItemGroupEvents {
    pub fn modify_entries_event(tab: impl Into<String>) -> ModifyEntriesEvent {
        ModifyEntriesEvent { tab: tab.into() }
    }
}
impl ModifyEntriesEvent {
    pub fn register(self, listener: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::BuildCreativeModeTabContentsEvent<'_>) + Send + Sync + 'static) {
        crate::client::CREATIVE_TAB_CONTENTS.register(move |host, event| {
            if event.tab == self.tab { listener(host, event); }
        });
    }
}

pub struct LootTableEvents;
impl LootTableEvents {
    pub const REPLACE: &'static Event<crate::loot::Replace> = &crate::loot::REPLACE;
    pub const MODIFY: &'static Event<crate::loot::Modify> = &crate::loot::MODIFY;
}

/// Register an entity's default attributes from the consumer's own registration hook.
pub struct FabricDefaultAttributeRegistry;
impl FabricDefaultAttributeRegistry {
    pub fn register(registrar: &mut dyn mod_api::Registrar, id: &str, template: &str, attributes: Vec<(String, f64)>) -> Result<(), mod_api::EntityAttributeError> {
        registrar.declare_entity_attributes(id, template, attributes)
    }
}

/// Declare a data-driven biome modification during the consumer's registration.
pub struct BiomeModifications;
impl BiomeModifications {
    pub fn register(registrar: &mut dyn mod_api::Registrar, id: &str, modifier: mod_api::BiomeModifier) -> Result<(), mod_api::BiomeModifierError> {
        registrar.declare_biome_modifier(id, modifier)
    }
}

pub struct FuelRegistry;
impl FuelRegistry {
    pub fn add(item: impl Into<String>, ticks: u32) { crate::fuel::register(item, ticks); }
}

pub struct CompostingChanceRegistry;
impl CompostingChanceRegistry {
    pub fn add(item: impl Into<String>, chance: f32) -> Result<(), &'static str> {
        crate::fuel::register_compost(item, chance)
    }
}

pub struct FlammableBlockRegistry;
impl FlammableBlockRegistry {
    pub fn add(registrar: &mut dyn mod_api::Registrar, id: &str, ignite: i32, burn: i32) {
        crate::flammable::add(registrar, id, ignite, burn);
    }
}

pub struct StrippableBlockRegistry;
impl StrippableBlockRegistry {
    pub fn register(registrar: &mut dyn mod_api::Registrar, source: &str, destination: impl Into<String>) {
        crate::strippable::add(registrar, source, destination);
    }
}

pub struct TillableBlockRegistry;
impl TillableBlockRegistry {
    pub fn register(
        registrar: &mut dyn mod_api::Registrar,
        source: &str,
        destination: impl Into<String>,
        predicate: impl Fn(&dyn mod_api::Host, &mod_api::ToolModifiedStateEvent<'_>) -> bool + Send + Sync + 'static,
    ) {
        crate::tillable::add(registrar, source, destination, predicate);
    }
}
