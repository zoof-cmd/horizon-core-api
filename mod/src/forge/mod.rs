//! The NeoForge layer: NeoForge's names over the shared core.
//!
//! ```ignore
//! use horizon_core_api::forge::{NeoForge, event::tick::ServerTickEvent};
//! NeoForge::EVENT_BUS.add_listener::<ServerTickEvent::Post>(|e| { /* e.host */ });
//! ```
#[allow(non_snake_case)]
pub mod BiomeModifiers {
    use crate::worldgen::{BiomeSelector, PlacedFeature, ResourceKey};

    pub struct AddFeaturesBiomeModifier(pub mod_api::BiomeModifier);
    impl AddFeaturesBiomeModifier {
        pub fn new(selector: BiomeSelector, step: &str, keys: &[ResourceKey<PlacedFeature>])
            -> Result<Self, mod_api::BiomeModifierError> {
            let modifier = mod_api::BiomeModifier {
                biomes: selector.into_ids(),
                operation: mod_api::BiomeModifierOperation::AddFeatures {
                    features: keys.iter().map(|k| k.location().into()).collect(),
                    step: step.into(),
                },
            };
            modifier.check()?;
            Ok(Self(modifier))
        }
        pub fn json(&self) -> String { self.0.json() }
    }
}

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
