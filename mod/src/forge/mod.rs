//! The NeoForge layer: NeoForge's names over the shared core.
//!
//! ```ignore
//! use horizon_core_api::forge::{NeoForge, event::tick::ServerTickEvent};
//! NeoForge::EVENT_BUS.add_listener::<ServerTickEvent::Post>(|e| { /* e.host */ });
//! ```

pub mod event;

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

/// SDK's typed data-map contract and its server-side read helpers.
pub use mod_api::{DataMap, DataMapEntry, DataMapError, DataMapType, data_map_entries, data_map_value};
pub use mod_api::{BiomeModifier, BiomeModifierError, BiomeModifierOperation, BiomeModifierSpawner};

pub fn register_biome_modifier(registrar: &mut dyn mod_api::Registrar, id: &str, modifier: BiomeModifier) -> Result<(), BiomeModifierError> {
    registrar.declare_biome_modifier(id, modifier)
}

/// Entity attribute registration via the consumer's own SDK registrar.
pub struct EntityAttributeCreationEvent;
impl EntityAttributeCreationEvent {
    pub fn put(registrar: &mut dyn mod_api::Registrar, id: &str, template: &str, attributes: Vec<(String, f64)>) -> Result<(), mod_api::EntityAttributeError> {
        registrar.declare_entity_attributes(id, template, attributes)
    }
}
pub struct EntityAttributeModificationEvent;
impl EntityAttributeModificationEvent {
    pub fn add(registrar: &mut dyn mod_api::Registrar, id: &str, attributes: Vec<(String, Option<f64>)>) -> Result<(), mod_api::EntityAttributeError> {
        registrar.modify_entity_attributes(id, attributes)
    }
}
