//! The NeoForge layer: NeoForge's names over the shared core.
//!
//! ```ignore
//! use horizon_core_api::forge::{NeoForge, event::tick::ServerTickEvent};
//! NeoForge::EVENT_BUS.add_listener::<ServerTickEvent::Post>(|e| { /* e.host */ });
//! ```

pub mod event;
pub use crate::menu::{IMenuTypeExtension, MenuProvider, SimpleMenuProvider};
pub use crate::menu::{AbstractContainerMenu, Slot, DataSlot, ContainerData};
pub use crate::menu::MenuScreens;
pub use crate::transfer::{SimpleContainer, ItemStackHandler};

pub use crate::pure::bus::{BusEvent, EventBus, EventPriority};

static EVENT_BUS: EventBus = EventBus::new();
static MOD_EVENT_BUS: EventBus = EventBus::new();

/// NeoForge's `NeoForge` class: the game event bus.
pub struct NeoForge;

impl NeoForge {
    /// `NeoForge.EVENT_BUS`.
    pub const EVENT_BUS: &'static EventBus = &EVENT_BUS;
}

/// Library-wide client mod bus. Register listeners before the corresponding client phase.
pub struct ModBus;
impl ModBus {
    pub const EVENT_BUS: &'static EventBus = &MOD_EVENT_BUS;
}

/// NeoForge-shaped typed NBT component descriptor.
pub use crate::components::DataComponentType;
pub use crate::config::{ForgeConfigSpec, ModConfig, ModConfigEvent, ModConfigSpec};
