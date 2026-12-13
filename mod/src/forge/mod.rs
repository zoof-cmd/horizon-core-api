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
pub use crate::menu::{IMenuTypeExtension, MenuProvider, SimpleMenuProvider};
pub use crate::menu::{AbstractContainerMenu, Slot, DataSlot, ContainerData};
pub use crate::menu::MenuScreens;
pub use crate::transfer::{SimpleContainer, ItemStackHandler};
pub mod client;
pub mod input;
pub mod viewport;
pub mod render;
mod channel;
pub use channel::{NetworkRegistry,SimpleChannel,MessageBuilder,PlayerTarget};
pub use mod_api::{IPayloadContext, RegisterPayloadHandlersEvent};

/// NeoForge-shaped distributors; return values describe local queueing only.
pub struct PacketDistributor;
impl PacketDistributor {
    pub fn send_to_player<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ServerHost, player: mod_api::PlayerRef, token: &mod_api::ToClient<T>, value: &T) -> Result<mod_api::PayloadAccepted, mod_api::PayloadSendError> {
        token.send(host, player, value)
    }
    pub fn send_to_server<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ClientHost, token: &mod_api::ToServer<T>, value: &T) -> Result<mod_api::PayloadAccepted, mod_api::PayloadSendError> {
        token.send(host, value)
    }
    pub fn send_to_all_players<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ServerHost, token: &mod_api::ToClient<T>, value: &T) -> Result<Vec<(mod_api::PlayerRef, Result<mod_api::PayloadAccepted, mod_api::PayloadSendError>)>, mod_api::PayloadSendError> {
        token.send_to_all(host, value)
    }
    pub fn send_to_players_tracking_entity<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ServerHost, entity: mod_api::EntityRef, token: &mod_api::ToClient<T>, value: &T) -> Result<Vec<(mod_api::PlayerRef, Result<mod_api::PayloadAccepted, mod_api::PayloadSendError>)>, mod_api::PayloadSendError> {
        token.send_tracking_entity(host, entity, value)
    }
    pub fn send_to_players_near<T: mod_api::PayloadCodec>(host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef, center: [f64; 3], radius: f64, exclude: Option<mod_api::PlayerRef>, token: &mod_api::ToClient<T>, value: &T) -> Result<Vec<(mod_api::PlayerRef, Result<mod_api::PayloadAccepted, mod_api::PayloadSendError>)>, mod_api::PayloadSendError> {
        token.send_near(host, level, center, radius, exclude, value)
    }
}

pub use crate::hud::{RegisterGuiLayersEvent, RenderGuiLayerEvent, VanillaGuiLayers};
pub use crate::tooltips::{ItemTooltipEvent, RenderTooltipEvent};
pub use crate::rules::{GameRules, Category, BooleanValue, IntegerValue, LevelRules};
pub use crate::saved::{SavedData, DataStorage, Factory, LevelData};
pub use crate::fluids::{FluidType, Properties as FluidProperties, IClientFluidTypeExtensions};
pub use crate::fluids::{FluidTank, FluidStack, IFluidHandler};
pub use crate::fluids::FluidInteractionRegistry;
pub use crate::mob_ai::{Goal, GoalContext, GoalFlags, GoalRegistrar, GoalSpec, VanillaGoals};
pub mod transfer;
pub use crate::energy::{IEnergyStorage, EnergyStorage};
pub use transfer::{Capabilities, IItemHandler, ItemHandlerHelper, LevelCapabilities};

pub use crate::pure::bus::{BusEvent, EventBus, EventPriority};
pub use crate::pure::deferred_register::DeferredRegister;
pub use crate::registry::{DeferredHolder, RegistryObject, Registries, RegisterEvent};
pub use crate::registry as registries;

impl DeferredRegister<mod_api::Item> {
    /// Apply during the declaring consumer mod's own `Hooks::items` callback.
    pub fn apply_items(&self, event: &mut mod_api::ItemsEvent<'_>) {
        event.items.extend(self.declarations());
    }
}

impl DeferredRegister<mod_api::Block> {
    /// Apply during the declaring consumer mod's own `Hooks::blocks` callback.
    pub fn apply_blocks(&self, event: &mut mod_api::BlocksEvent<'_>) {
        event.blocks.extend(self.declarations());
    }
}

pub use crate::pure::setup::{MOD_BUS, FMLCommonSetupEvent, FMLClientSetupEvent,
    FMLDedicatedServerSetupEvent, FMLLoadCompleteEvent};

pub use crate::loader::{FMLEnvironment, FMLPaths, ModList};

static EVENT_BUS: EventBus = EventBus::new();

/// NeoForge's `NeoForge` class: the game event bus.
pub struct NeoForge;

impl NeoForge {
    /// `NeoForge.EVENT_BUS`.
    pub const EVENT_BUS: &'static EventBus = &EVENT_BUS;
}

/// Alias for the library-wide mod bus used by setup and client registration events.
pub struct ModBus;
impl ModBus {
    pub const EVENT_BUS: &'static EventBus = &MOD_BUS;
}

/// NeoForge-shaped typed NBT component descriptor.
pub use crate::components::DataComponentType;
pub use crate::config::{ForgeConfigSpec, ModConfig, ModConfigEvent, ModConfigSpec};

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

pub use crate::sound::SoundEvent;


pub struct RegisterSpawnPlacementsEvent;
impl RegisterSpawnPlacementsEvent {
    pub fn register(
        registrar: &mut dyn mod_api::Registrar, id: &str, rule: mod_api::SpawnPlacementRule,
    ) -> Result<(), mod_api::SpawnPlacementError> {
        crate::spawning::register_placement(registrar, id, rule)
    }
}
pub use crate::villagers::PoiType as PoiTypes;
