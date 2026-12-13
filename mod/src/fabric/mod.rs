//! The Fabric API layer: Fabric's names over the shared core.
//!
//! ```ignore
//! use horizon_core_api::fabric::ServerTickEvents;
//! ServerTickEvents::END_SERVER_TICK.register(|server| { /* every tick */ });
//! ```

mod lifecycle;
pub mod transfer;
pub use crate::energy::{TransactionalEnergy as EnergyStorage, EnergyStorageUtil};
pub use transfer::{InventoryStorage, ItemStorage, ItemVariant, Storage, StorageUtil, Transaction};
mod networking;

pub use crate::pure::event::Event;
pub use crate::registry::{Registry, BuiltInRegistries};
pub use crate::mob_ai::{Goal, GoalContext, GoalFlags, GoalRegistrar, GoalSpec, VanillaGoals};
pub use lifecycle::{ClientTickEvents, ServerLifecycleEvents, ServerTickEvents};
pub use networking::{ServerPlayConnectionEvents, ServerPlayNetworking, ClientPlayNetworking, PayloadTypeRegistry};
pub mod config;
pub use config::{AutoConfig, MidnightConfig};

pub struct FabricBrewingRecipeRegistryBuilder;
impl FabricBrewingRecipeRegistryBuilder {
    pub const BUILD: &'static Event<crate::brewing::Build> = &crate::brewing::BUILD;
}

pub struct CommandRegistrationCallback;
impl CommandRegistrationCallback {
    pub const EVENT: &'static Event<crate::commands::Registration> = &crate::commands::REGISTRATION;
}
pub struct ServerMessageEvents;
impl ServerMessageEvents {
    pub const ALLOW_CHAT_MESSAGE: &'static Event<crate::messages::AllowServerChat> = &crate::messages::ALLOW_SERVER;
    pub const CHAT_MESSAGE: &'static Event<crate::messages::ServerChat> = &crate::messages::SERVER;
}
pub struct ClientSendMessageEvents;
impl ClientSendMessageEvents {
    pub const ALLOW_CHAT: &'static Event<crate::messages::AllowClientChat> = &crate::messages::ALLOW_SEND;
    pub const CHAT: &'static Event<crate::messages::ClientChat> = &crate::messages::SEND;
}
pub struct ClientReceiveMessageEvents;
impl ClientReceiveMessageEvents {
    pub const ALLOW_CHAT: &'static Event<crate::messages::AllowClientReceive> = &crate::messages::ALLOW_RECEIVE;
    pub const CHAT: &'static Event<crate::messages::ClientReceive> = &crate::messages::RECEIVE;
    pub const ALLOW_GAME: &'static Event<crate::messages::AllowClientReceive> = &crate::messages::ALLOW_GAME;
    pub const MODIFY_GAME: &'static Event<crate::messages::ModifyClientGame> = &crate::messages::MODIFY_GAME;
    pub const GAME: &'static Event<crate::messages::ClientReceive> = &crate::messages::GAME;
}

static AFTER_RESPAWN: Event<networking::ConnectionCallback> = Event::new();
pub struct ServerPlayerEvents;
impl ServerPlayerEvents {
    pub const COPY_FROM: &'static Event<crate::entity_events::CopyPlayer> = &crate::entity_events::COPY_FROM;
    /// Death respawns only; the old player is not provided by this hook.
    pub const AFTER_RESPAWN: &'static Event<networking::ConnectionCallback> = &AFTER_RESPAWN;
}

/// Incoming damage and server death phases.
pub struct ServerLivingEntityEvents;
impl ServerLivingEntityEvents {
    pub const ALLOW_DAMAGE: &'static Event<AllowDamage> = &ALLOW_DAMAGE;
    pub const ALLOW_DEATH: &'static Event<crate::entity_events::AllowDeath> = &crate::entity_events::ALLOW_DEATH;
    pub const AFTER_DEATH: &'static Event<crate::entity_events::AfterDeath> = &crate::entity_events::AFTER_DEATH;
}
pub struct ServerEntityEvents;
impl ServerEntityEvents {
    pub const EQUIPMENT_CHANGE: &'static Event<crate::entity_events::EquipmentChange> = &crate::entity_events::EQUIPMENT_CHANGE;
    pub const ENTITY_LOAD: &'static Event<crate::entity_events::EntityLifecycle> = &crate::entity_events::ENTITY_LOAD;
    pub const ENTITY_UNLOAD: &'static Event<crate::entity_events::EntityLifecycle> = &crate::entity_events::ENTITY_UNLOAD;
}
pub struct EntityTrackingEvents;
impl EntityTrackingEvents {
    pub const START_TRACKING: &'static Event<crate::entity_events::Tracking> = &crate::entity_events::START_TRACKING;
    pub const STOP_TRACKING: &'static Event<crate::entity_events::Tracking> = &crate::entity_events::STOP_TRACKING;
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

/// The SDK has no Java renderer-provider context; this marker carries no services.
pub struct BlockEntityRendererFactoryContext;
pub struct BlockEntityRendererFactories;
impl BlockEntityRendererFactories {
    /// Call during the consumer's own `Hooks::register`; the factory is lazy.
    pub fn register<R: crate::block_render::BlockEntityRenderer>(
        registrar: &mut dyn mod_api::Registrar,
        kind: &mod_api::BlockEntityTypeKey,
        factory: impl Fn(&BlockEntityRendererFactoryContext) -> R + Send + Sync + 'static,
    ) -> Result<(), mod_api::BlockEntityPartError> {
        crate::block_render::BlockEntityRenderers::new(registrar)
            .register(kind, move || factory(&BlockEntityRendererFactoryContext))
    }
}

/// Fabric-shaped registration callbacks; register listeners before the SDK client phase.
pub struct EntityRendererRegistry;
impl EntityRendererRegistry {
    pub const EVENT: &'static Event<crate::client::EntityRenderersCallback> = &crate::client::ENTITY_RENDERERS;

    /// Queue a renderer factory for the client registration phase.
    /// Horizon does not expose Java's renderer-provider context.
    pub fn register(
        entity_type: impl Into<String>,
        factory: impl Fn() -> std::sync::Arc<dyn mod_api::EntityRenderer> + Send + Sync + 'static,
    ) {
        let entity_type = entity_type.into();
        Self::EVENT.register(move |_, event| event.renderers.register(entity_type.clone(), factory()));
    }
}
pub struct EntityModelLayerRegistry;
impl EntityModelLayerRegistry {
    pub const EVENT: &'static Event<crate::client::LayerDefinitionsCallback> = &crate::client::LAYER_DEFINITIONS;

    /// Queue a model-layer provider for the client registration phase.
    pub fn register_model_layer(
        layer: impl Into<String>,
        provider: impl Fn() -> mod_api::LayerDefinition + Send + Sync + 'static,
    ) {
        let layer = layer.into();
        Self::EVENT.register(move |_, event| event.layers.push((layer.clone(), provider())));
    }
}
pub struct LivingEntityFeatureRendererRegistrationCallback;
impl LivingEntityFeatureRendererRegistrationCallback {
    pub const EVENT: &'static Event<crate::client::EntityLayersCallback> = &crate::client::ENTITY_LAYERS;
}

pub use crate::menu::ExtendedScreenHandlerType;
pub use crate::menu::HandledScreens;
pub use crate::transfer::{SimpleInventory, InventoryStorage as LocalInventoryStorage};

/// Screen lifecycle observations. Filter by the SDK's screen identity in each callback.
pub struct ScreenEvents;
impl ScreenEvents {
    pub const AFTER_INIT: &'static Event<crate::screens::AfterInit> = &crate::screens::AFTER_INIT;
    pub const REMOVE: &'static Event<crate::screens::Remove> = &crate::screens::REMOVE;
    pub const AFTER_RENDER: &'static Event<crate::client::ScreenRenderPostEventCallback> = &crate::client::SCREEN_RENDER_POST;
}

/// Global pre-input observations; return `Flow::Cancel` to block the screen action.
pub struct ScreenKeyboardEvents;
impl ScreenKeyboardEvents {
    pub const ALLOW_KEY_PRESS: &'static Event<crate::screen_input::KeyPressedCallback> = &crate::screen_input::KEY_PRESSED;
    pub const ALLOW_KEY_RELEASE: &'static Event<crate::screen_input::KeyReleasedCallback> = &crate::screen_input::KEY_RELEASED;
    pub const ALLOW_CHAR_TYPED: &'static Event<crate::screen_input::CharTypedCallback> = &crate::screen_input::CHAR_TYPED;
}
pub struct ScreenMouseEvents;
impl ScreenMouseEvents {
    pub const ALLOW_MOUSE_CLICK: &'static Event<crate::screen_input::MousePressedCallback> = &crate::screen_input::MOUSE_PRESSED;
    pub const ALLOW_MOUSE_RELEASE: &'static Event<crate::screen_input::MouseReleasedCallback> = &crate::screen_input::MOUSE_RELEASED;
    pub const ALLOW_MOUSE_SCROLL: &'static Event<crate::screen_input::MouseScrolledCallback> = &crate::screen_input::MOUSE_SCROLLED;
    pub const ALLOW_MOUSE_DRAG: &'static Event<crate::screen_input::MouseDraggedCallback> = &crate::screen_input::MOUSE_DRAGGED;
    pub const AFTER_MOUSE_CLICK: &'static Event<crate::screen_input::MousePressedPostCallback> = &crate::screen_input::MOUSE_PRESSED_POST;
    pub const AFTER_MOUSE_RELEASE: &'static Event<crate::screen_input::MouseReleasedPostCallback> = &crate::screen_input::MOUSE_RELEASED_POST;
    pub const AFTER_MOUSE_SCROLL: &'static Event<crate::screen_input::MouseScrolledPostCallback> = &crate::screen_input::MOUSE_SCROLLED_POST;
    pub const AFTER_MOUSE_DRAG: &'static Event<crate::screen_input::MouseDraggedPostCallback> = &crate::screen_input::MOUSE_DRAGGED_POST;
}

pub struct WorldRenderEvents;
impl WorldRenderEvents {
    pub const LAST: &'static Event<crate::world_render::RenderCallback> = &crate::world_render::LAST;
    pub const BLOCK_OUTLINE: &'static Event<crate::world_render::BlockOutlineCallback> = &crate::world_render::BLOCK_OUTLINE;
}
pub struct ParticleFactoryRegistry;
impl ParticleFactoryRegistry {
    pub const EVENT: &'static Event<crate::particles::RegisterCallback> = &crate::particles::REGISTER;
    pub fn register(providers: &mut dyn mod_api::ParticleProviders, name: String, provider: std::sync::Arc<dyn mod_api::ParticleProvider>) {
        crate::client_fx::ParticleFactoryRegistry::register(providers, name, provider);
    }
}
pub struct ColorProviderRegistry;
impl ColorProviderRegistry {
    pub const BLOCK: &'static Event<crate::colors::RegisterBlockCallback> = &crate::colors::REGISTER_BLOCK;
    pub const ITEM: ItemColorRegistry = ItemColorRegistry;
    pub fn register_item_source(id: &str, evaluator: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::ItemTintSourceEvent<'_>) + Send + Sync + 'static) -> bool {
        Self::ITEM.register(id, evaluator)
    }
}
pub struct ClientLifecycleEvents;
impl ClientLifecycleEvents {
    pub const CLIENT_STARTED: &'static Event<crate::client_lifecycle::StartedCallback> = &crate::client_lifecycle::STARTED;
}
pub struct ClientPlayConnectionEvents;
impl ClientPlayConnectionEvents {
    pub const JOIN: &'static Event<crate::client_lifecycle::JoinCallback> = &crate::client_lifecycle::JOIN;
    pub const DISCONNECT: &'static Event<crate::client_lifecycle::DisconnectCallback> = &crate::client_lifecycle::DISCONNECT;
}

/// Register using the consuming mod's own registrar, not the library's registrar.
pub struct KeyBindingHelper;
impl KeyBindingHelper {
    pub fn register_key_binding(registrar: &mut dyn mod_api::Registrar, owner: &str, mapping: mod_api::KeyRegistration) -> crate::key_mapping::KeyMapping {
        crate::key_mapping::KeyMapping::register(registrar, owner, mapping)
    }
}

pub use crate::loader::FabricLoader;
pub use crate::pure::setup::{ModInitializer, ClientModInitializer, DedicatedServerModInitializer};
pub use crate::item_render::BuiltinItemRendererRegistry;
pub use crate::interaction::{UseBlockCallback, UseItemCallback, AttackEntityCallback};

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
pub use crate::hud::VanillaGuiLayers as VanillaHudElements;

/// Register SDK HUD layers before the client registration phase.
pub struct HudElementRegistry;
impl HudElementRegistry {
    /// Hide the layer at its original location. The SDK keeps its ordering slot.
    pub fn remove_element(id: &str) { crate::hud::remove_element(id); }
    /// Draw at the original layer's pre phase, then cancel that layer.
    pub fn replace_element(id: &str, element: impl Fn(&dyn mod_api::ClientHost, &mut dyn mod_api::DrawContext) + Send + Sync + 'static) {
        crate::hud::replace_element(id, element);
    }
    fn attach(
        id: impl Into<String>, placement: mod_api::GuiLayerPlacement,
        element: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::GuiLayerDrawEvent<'_>) + Send + Sync + 'static,
    ) {
        let id = id.into();
        let callback = std::sync::Arc::new(element);
        crate::client::REGISTER_GUI_LAYERS.register(move |_, event| {
            if event.layers.iter().any(|layer| layer.id == id) { return; }
            event.layers.push(mod_api::GuiLayer { id: id.clone(), placement: placement.clone() });
            let id = id.clone();
            let callback = callback.clone();
            crate::client::GUI_LAYER_DRAW.register(move |host, event| {
                if event.layer == id { callback(host, event); }
            });
        });
    }
    pub fn attach_element_before(target: &str, id: impl Into<String>, element: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::GuiLayerDrawEvent<'_>) + Send + Sync + 'static) {
        Self::attach(id, mod_api::GuiLayerPlacement::Below(target.to_owned()), element);
    }
    pub fn attach_element_after(target: &str, id: impl Into<String>, element: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::GuiLayerDrawEvent<'_>) + Send + Sync + 'static) {
        Self::attach(id, mod_api::GuiLayerPlacement::Above(target.to_owned()), element);
    }
    pub fn add_first(id: impl Into<String>, element: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::GuiLayerDrawEvent<'_>) + Send + Sync + 'static) {
        Self::attach(id, mod_api::GuiLayerPlacement::BelowAll, element);
    }
    pub fn add_last(id: impl Into<String>, element: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::GuiLayerDrawEvent<'_>) + Send + Sync + 'static) {
        Self::attach(id, mod_api::GuiLayerPlacement::AboveAll, element);
    }
}
pub use crate::fluids::{FluidRenderHandler, FluidRenderHandlerRegistry};
pub use crate::fluids::{FluidVariant, FluidConstants, SingleFluidStorage};
pub use crate::resources::{ResourceManagerHelper, IdentifiableResourceReloadListener, SERVER_DATA, CLIENT_RESOURCES};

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
pub use crate::attachments::{AttachmentRegistry, AttachmentBuilder, AttachmentType};
/// SDK datapack registries use declarative schemas, not arbitrary Java codecs.
pub struct DynamicRegistries;
impl DynamicRegistries {
    pub fn register(registrar: &mut dyn mod_api::Registrar, path: &str, fields: Vec<mod_api::DatapackField>) -> Result<(), mod_api::DatapackRegistrationError> {
        registrar.declare_datapack_registry(path, mod_api::DatapackRegistrySync::ServerOnly, fields)
    }
    pub fn register_synced(registrar: &mut dyn mod_api::Registrar, path: &str, fields: Vec<mod_api::DatapackField>) -> Result<(), mod_api::DatapackRegistrationError> {
        registrar.declare_datapack_registry(path, mod_api::DatapackRegistrySync::Required, fields)
    }
}
pub use crate::sound::SoundEvent;
pub use crate::particles::FabricParticleTypes;
pub use crate::villagers::PointOfInterestHelper;
pub struct DataComponentRegistry;
impl DataComponentRegistry {
    pub const EVENT: &'static Event<crate::components::RegisterComponentTypes> = &crate::components::COMPONENT_TYPES;
}

/// Fabric-style per-tab callback; Horizon supports appending entries only.
pub struct ItemGroupEvents;
pub use crate::pure::item_group::FabricItemGroup;
pub struct ItemGroupEntries<'a>(&'a mut Vec<mod_api::ItemStack>);
impl ItemGroupEntries<'_> {
    pub fn add(&mut self, key: mod_api::ItemKey) {
        self.0.extend(mod_api::ItemStack::new(key, 1));
    }
}
pub struct ModifyEntriesEvent { tab: String }
impl ItemGroupEvents {
    pub fn modify_entries_event(tab: impl Into<String>) -> ModifyEntriesEvent {
        ModifyEntriesEvent { tab: tab.into() }
    }
}
impl ModifyEntriesEvent {
    pub fn register_entries(self, fill: impl Fn(&mut ItemGroupEntries<'_>) + Send + Sync + 'static) {
        self.register(move |_, event| fill(&mut ItemGroupEntries(&mut event.items)));
    }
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
    pub fn add_spawn(
        registrar: &mut dyn mod_api::Registrar, id: &str, biomes: Vec<String>,
        spawners: Vec<mod_api::BiomeModifierSpawner>,
    ) -> Result<(), mod_api::BiomeModifierError> {
        crate::spawning::add_spawn(registrar, id, biomes, spawners)
    }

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

/// Fabric-shaped alias for the SDK's limited general-entity declaration builder.
pub use crate::entity_types::EntityType as FabricEntityTypeBuilder;
pub use crate::saved::{SavedData as PersistentState, DataStorage as PersistentStateManager, Factory, LevelData};
pub use crate::rules::{GameRules as GameRuleRegistry, Category, GameRuleFactory, LevelRules};

type AllowDamage = dyn Fn(&mod_api::LivingIncomingDamageEvent<'_>) -> bool + Send + Sync;
pub(crate) static ALLOW_DAMAGE: crate::pure::event::Event<AllowDamage> = crate::pure::event::Event::new();
impl crate::pure::event::Event<AllowDamage> {
    pub fn register(&self, f: impl Fn(&mod_api::LivingIncomingDamageEvent<'_>) -> bool + Send + Sync + 'static) {
        self.register_arc(std::sync::Arc::new(f));
    }
}
