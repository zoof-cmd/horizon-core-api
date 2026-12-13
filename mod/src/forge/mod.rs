//! The NeoForge layer: NeoForge's names over the shared core.
//!
//! ```ignore
//! use horizon_core_api::forge::{NeoForge, event::tick::ServerTickEvent};
//! NeoForge::EVENT_BUS.add_listener::<ServerTickEvent::Post>(|e| { /* e.host */ });
//! ```

pub mod event;
pub use crate::pure::setup::{MOD_BUS, FMLCommonSetupEvent, FMLClientSetupEvent,
    FMLDedicatedServerSetupEvent, FMLLoadCompleteEvent};

pub use crate::pure::bus::{BusEvent, EventBus, EventPriority};
pub use crate::loader::{FMLEnvironment, FMLPaths, ModList};

static EVENT_BUS: EventBus = EventBus::new();

/// NeoForge's `NeoForge` class: the game event bus.
pub struct NeoForge;

impl NeoForge {
    /// `NeoForge.EVENT_BUS`.
    pub const EVENT_BUS: &'static EventBus = &EVENT_BUS;
}

/// NeoForge-shaped typed NBT component descriptor.
pub use crate::components::DataComponentType;
