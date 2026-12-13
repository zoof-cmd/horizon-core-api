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

pub struct RegisterSpawnPlacementsEvent;
impl RegisterSpawnPlacementsEvent {
    pub fn register(
        registrar: &mut dyn mod_api::Registrar, id: &str, rule: mod_api::SpawnPlacementRule,
    ) -> Result<(), mod_api::SpawnPlacementError> {
        crate::spawning::register_placement(registrar, id, rule)
    }
}
