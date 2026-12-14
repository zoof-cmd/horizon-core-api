# Port trial: MineColonies (with Structurize, BlockUI, Domum Ornamentum)

Upstream revisions: MineColonies `d31c34dce1a7d7397db862f407ac0ac6681cc99d` (`version/main`, Minecraft 1.20.1 Forge), Structurize `3721f2fd77661c9e68f35c1aae6c8eea0b4a8fcb` (`version/main`), BlockUI `542ff0d43615a638d87410fce00b6c29c2313509` (`release/1.20.1`), and Domum Ornamentum `82729d6c9dc0499b256b36b4506d0d9ef20e8aec` (tag `v1.20.1-1.0.304-snapshot`). The inventory contains 2,633 Java classes in 437 packages: MineColonies 2,100 in 321, Structurize 223 in 40, BlockUI 84 in 15, and Domum Ornamentum 226 in 61. Game-free logic comes from colonies-rs `c9ef835` (GPL-3.0-or-later). The upstream licence is GPL-3.0; the ports are in `examples/ports/{blockui,domum_ornamentum,structurize,minecolonies}`.

This document and port are machine-generated, not endorsed or supported by ldtteam, and are not proposed upstream. MineColonies asks that its own development remain human-authored (upstream `AGENTS.md`).

## Architecture decisions

* Four Horizon mods mirror the Java mods and their `mods.toml` dependencies: Structurize depends on BlockUI and Domum Ornamentum; MineColonies depends on Structurize, BlockUI and Domum Ornamentum. IDs and namespaces remain 1:1. Structurize declares BlockUI client-only in Java; here it is required on both sides because its native code dependency must be present at build time.
* A native `.hmod` is a flat Cargo project (`horizon-mod-package` `manifest.rs::source_file`). The colonies-rs crates become local crates under each mod's `src/`, joined by path dependencies (Horizon `how-to/native-mods/01-the-mods-crate.md`, “Local crates”). Data embedded with `include_str!` must be `.rs` or `.toml` under `src/`. Registry dependencies require a `Cargo.lock` produced by `horizon-launcher native-lock`; `fastnbt` and `roxmltree` are not in Horizon's lock and become mod-owned pins.
* Convert data to 26.3 at port time, not runtime. colonies-rs `mc-upgrade` targets 26.1, so its output must be checked against 26.3, including loot condition fields.
* Two launcher rules shape the crate layout (`launcher/src/native_mods/crates.rs`, 83fb8bb). A local crate may not name a sibling with a leading `../`, because `validate_sibling_path` treats such a path as a dependency on another mod and refuses it; sibling local crates are therefore wired as `path = "./../<crate>"`, which `local_path` resolves inside the same mod. A package may not repeat the mod's own name, so the root packages of `blockui` and `domum_ornamentum` are named `blockui-mod` and `domum-ornamentum-mod`; the mod ids and namespaces are unchanged.
* Citizens and raiders use content-template living types (`wandering_trader`, `villager`, `zombie`) with mod IDs, `EntityPart` goals, mod-owned pathfinding passed through `move_to_path`, and a code `EntityRenderer` for humanoid models and skins. Fork gaps follow below.

## Inventory by functional group

| ID | Group | Classes | What it does | Java/MC/Forge APIs | api-index.md entries | Status | Gap owner | colonies-rs | Main gap or limitation |
|---|---|---:|---|---|---|---|---|---|---|
| BUI1 | BlockUI: XML loading, panes and layout | 60 | Loads XML, builds pane trees and lays out UI elements. | `ResourceLocation`, `PoseStack`, `MutableComponent`, `RenderSystem`, `Mth`, `Component`, `Minecraft`, `Tesselator` | `screens::Screen / screens::ButtonBuilder / screens::EditBox` | partial | Library? | `blockui::parsers`, `blockui::elements`, `blockui::layout`, `blockui` | Screen shell only; widgets need explicit routing; check SDK. |
| BUI2 | BlockUI: rendering, textures, cursor, input and hooks | 15 | Manages textures, cursor, input and screen hooks. | `ResourceLocation`, `AbstractTexture`, `Minecraft`, `ResourceManager`, `PoseStack`, `RenderSystem`, `MissingTextureAtlasSprite`, `TextureManager` | `fabric::ScreenKeyboardEvents / fabric::ScreenMouseEvents` | partial | Library? | — | Input events are global, not screen-instance scoped; check SDK. |
| BUI3 | BlockUI: mod, container and items | 9 | Initializes BlockUI and connects containers to UI. | `Component`, `ItemStack`, `BlockState`, `Minecraft`, `BlockEntity`, `Block`, `ForgeRegistries`, `ResourceLocation` | `forge::event::screen::ScreenEvent::{Opening,Render}` | partial | Library? | `blockui::elements` | Cannot redirect opening to another screen; check SDK. |
| DO1 | DO: blocks, types, materials and components | 68 | Defines decorative blocks, materials, components and registries. | `ResourceLocation`, `Block`, `BlockState`, `ItemStack`, `BlockPos`, `NonNullList`, `MapColor`, `BlockGetter` | `forge::DeferredRegister` | partial | Library? | `domum-ornamentum::blocks`, `domum-ornamentum::texture` | Registration needs owner phases and content admission; check SDK. |
| DO2 | DO: material BlockEntities | 5 | Stores decorative block materials and state. | `BlockPos`, `BlockEntity`, `BlockState`, `Block`, `BlockEntityType`, `CompoundTag`, `Tag`, `Connection` | `block_entity::BlockEntity` | partial | Fork | `domum-ornamentum::texture` | No separate load/save or custom update packet; fork-plan #19. |
| DO3 | DO: items | 22 | Implements decorative items and tools. | `Component`, `ResourceLocation`, `ItemStack`, `CompoundTag`, `TooltipFlag`, `Level`, `Block`, `BlockItem` | `items::{Item,Properties}` | partial | Fork | `domum-ornamentum::blocks` | Incomplete item hooks; fork-plan #20. |
| DO4 | DO: recipes and architect's cutter | 8 | Defines recipes, cutter menu and screen. | `ResourceLocation`, `RecipeSerializer`, `ForgeRegistries`, `DeferredRegister`, `RegistryObject`, `BlockItem`, `ItemStack`, `CompoundTag` | `recipes::{register_crafting,register_type,recipes_of_type}` | partial | Fork | `domum-ornamentum::cutter` | No general menu clicks; fork-plan #18. |
| DO5 | DO: client models, colors and rendering | 17 | Builds models and assigns material colors and textures. | `Minecraft`, `BlockState`, `ItemStack`, `ResourceLocation`, `RenderType`, `BakedQuad`, `Block`, `Dist` | `fabric::ColorProviderRegistry::BLOCK / forge::RegisterColorHandlersEvent::BlockTintSources` | partial | Library? | `domum-ornamentum::texture` | Block tints use layers rather than Java callbacks; check SDK. |
| DO6 | DO: networking | 3 | Transfers Domum Ornamentum data between client and server. | `FriendlyByteBuf`, `LogicalSide`, `NetworkEvent`, `ServerPlayer`, `ResourceLocation`, `ModList`, `NetworkRegistry`, `PacketDistributor` | `forge::NetworkRegistry / SimpleChannel` | partial | Library? | — | Channel requires exact version and bidirectional declaration; check SDK. |
| DO7 | DO: datagen | 86 | Generates game data and resources. | `ExistingFileHelper`, `PackOutput`, `HolderLookup`, `BlockTagsProvider`, `DataGenerator`, `BlockStateProvider`, `BlockTags`, `ItemModelBuilder` | — | not needed | — | — | Replace datagen with prepared data. |
| DO8 | DO: JEI | 4 | Integrates recipes and cutter with JEI. | `ItemStack`, `Minecraft`, `Rect2i`, `ResourceLocation`, `PoseStack`, `Font`, `GuiGraphics`, `Component` | — | not needed | — | — | Integration omitted. |
| DO9 | DO: entry point, events and utilities | 13 | Registers the mod, events and shared utilities. | `Block`, `BlockPos`, `ItemStack`, `BlockEntity`, `ResourceLocation`, `Mod`, `StringRepresentable`, `Entity` | `forge::DeferredRegister` | partial | Library? | — | Registration needs owner phases and content admission; check SDK. |
| ST1 | Structurize: blueprints and storage | 19 | Reads, saves and organizes blueprints and packs. | `BlockPos`, `CompoundTag`, `BlockState`, `Level`, `Blocks`, `ModList`, `TickEvent`, `SubscribeEvent` | `world::Level::{play_sound,get_entities,send_particles,set_block}` | partial | Library? | `structurize-blueprint`, `structurize-packs` | Entity traversal and set_block flags are limited; check SDK. |
| ST2 | Structurize: placement and handlers | 34 | Traverses blueprints and applies block placement handlers. | `BlockPos`, `ItemStack`, `BlockState`, `Level`, `ServerLevel`, `Component`, `BlockEntity`, `Player` | `world::Level::{play_sound,get_entities,send_particles,set_block}` | partial | Fork | `structurize-placement::placer`, `structurize-placement::handlers` | Incomplete block placement flags; fork-plan #6. |
| ST3 | Structurize: substitution blocks and BlockEntities | 14 | Implements blueprint substitution blocks and their BlockEntities. | `BlockPos`, `CompoundTag`, `Block`, `BlockState`, `ClientboundBlockEntityDataPacket`, `Tuple`, `ItemStack`, `Level` | `block_entity::BlockEntity` | partial | Fork | `structurize-placement::handlers`, `structurize-blueprint::transform` | No separate load/save or custom update packet; fork-plan #19. |
| ST4 | Structurize: items and tools | 12 | Provides selection, copying and placement tools. | `ItemStack`, `Player`, `InteractionResult`, `Component`, `Level`, `Item`, `BlockPos`, `BlockState` | `items::{Item,Properties}` | partial | Fork | `structurize-packs::scan` | Incomplete item hooks; fork-plan #20. |
| ST5 | Structurize: client windows | 13 | Implements blueprint management and settings windows. | `Component`, `Minecraft`, `BlockPos`, `ItemStack`, `ResourceLocation`, `ChatFormatting`, `BlockState`, `Tuple` | `screens::Screen / screens::ButtonBuilder / screens::EditBox` | partial | Library? | — | Screen shell only; widgets need explicit routing; check SDK. |
| ST6 | Structurize: previews, fake level and rendering | 37 | Renders building previews and a client world view. | `BlockPos`, `Minecraft`, `BlockState`, `RenderLevelStageEvent`, `PoseStack`, `FluidState`, `Vec3`, `CrashReportCategory` | `render_primitives::{PoseStack,LevelRenderer,ItemRenderer,BlockRenderDispatcher}` | partial | Library? | — | Model rendering has limited draw context; check SDK. |
| ST7 | Structurize: networking | 29 | Transfers blueprints, settings and operations. | `FriendlyByteBuf`, `LogicalSide`, `NetworkEvent`, `BlockPos`, `ItemStack`, `ServerPlayer`, `Mirror`, `Rotation` | `forge::NetworkRegistry / SimpleChannel` | partial | Library? | — | Channel requires exact version and bidirectional declaration; check SDK. |
| ST8 | Structurize: commands | 9 | Registers server structure commands. | `CommandSourceStack`, `LiteralArgumentBuilder`, `CommandSyntaxException`, `CommandContext`, `BlockPos`, `StringArgumentType`, `BlockPosArgument`, `Component` | `fabric::CommandRegistrationCallback / forge::RegisterCommandsEvent` | partial | Fork | — | Command tree limitations; fork-plan #15. |
| ST9 | Structurize: configuration | 4 | Stores and loads Structurize settings. | `ConfigValue`, `ForgeConfigSpec`, `BooleanValue`, `DoubleValue`, `IntValue`, `FMLEnvironment`, `TickTask`, `Builder` | `forge::ModConfig::register` | partial | Fork | — | STARTUP loads with COMMON; fork-plan #21. |
| ST10 | Structurize: events, proxy, entry point, utilities, tags and datagen | 52 | Initializes mod, events, registries and shared utilities. | `BlockPos`, `CompoundTag`, `ItemStack`, `BlockEntity`, `BlockState`, `Player`, `Vec3`, `SubscribeEvent` | `forge::DeferredRegister` | partial | Library? | `minecolonies-colony::storage`, `structurize-placement::rules`, `structurize-placement::world`, `structurize-placement::placer` | Registration needs owner phases and content admission; check SDK. |
| MC1 | MC: entry point and registration | 47 | Registers content, sounds, enchantments and loot modifiers. | DeferredRegister, RegistryObject, NewRegistryEvent, SoundEvent, Enchantment, LootModifier | `forge::DeferredRegister`; `registry::Registries / fabric::Registry`; `fabric::SoundEvent / forge::SoundEvent`; `fabric::LootTableEvents::{REPLACE,MODIFY} / forge::event::LootTableLoadEvent` | partial | Fork | minecolonies-colony::buildings (registry data) | Sound registries and runtime loot modifiers require forks #3 and #17. |
| MC2 | MC: hut and decorative blocks | 94 | Defines huts and decorative block states, shapes and colony interactions. | Block, BlockState, EntityBlock, VoxelShape, BlockPlaceContext, Level, Player | `world::Level::{play_sound,get_entities,send_particles,set_block}` | partial | Library? | structurize-blueprint::transform; minecolonies-colony::buildings | No entry for complete block behavior; check SDK. |
| MC3 | MC: BlockEntities | 25 | Implements huts, racks, barrels and warehouses, inventories and synchronization. | BlockEntity, BlockEntityType, CompoundTag, ClientboundBlockEntityDataPacket, ItemStackHandler, ForgeCapabilities, MenuProvider | `block_entity::BlockEntity`; `transfer::simulate_insert / transfer::move_exact` | partial | Fork | minecolonies-colony::storage | Separate load/save, update packets and capability providers require forks #19 and #13. |
| MC4 | MC: items | 62 | Implements colony items, tools, food, armor and player actions. | Item, BlockItem, ArmorItem, ItemStack, UseOnContext, Level, Player, FoodProperties | `items::{Item,Properties}`; `world::ItemStackExt::{has,hurt_and_break}`; `fabric::BuiltinItemRendererRegistry / IClientItemExtensions::get_custom_renderer` | partial | Fork | minecolonies-colony::citizen::needs (nutrition) | Some item callbacks and arbitrary stack durability require forks #20 and #6. |
| MC5 | MC: inventory and containers | 20 | Implements citizen and building inventories, server containers and crafting screens. | IItemHandler, ItemStack, AbstractContainerMenu, SlotItemHandler, ClickType, AbstractContainerScreen, GuiGraphics | `forge::AbstractContainerMenu`; `forge::MenuScreens / fabric::HandledScreens`; `transfer::simulate_insert / transfer::move_exact` | partial | Fork | minecolonies-colony::storage (storage model) | General cancellable clicks and capabilities require forks #18 and #13. |
| MC6 | MC: colony core, managers, permissions and events | 111 | Manages colony state, citizens, managers, permissions, events and persistence. | Level, LevelChunk, CompoundTag, FriendlyByteBuf, ServerPlayer, INBTSerializable, ICapabilityProvider | `forge::SavedData / fabric::PersistentState`; `network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}`; `transfer::simulate_insert / transfer::move_exact` | partial | Fork | minecolonies-colony::colony; minecolonies-colony::permissions; minecolonies-colony::chronicle | Capability providers require fork #13; some managers are represented by signals. |
| MC7 | MC: buildings, modules, extensions and views | 248 | Implements buildings, extensions, worker and storage modules, settings and client views. | BlockPos, Level, ItemStack, CompoundTag, FriendlyByteBuf, ICapabilityProvider, BOWindow | `world::Level::{play_sound,get_entities,send_particles,set_block}`; `network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}`; `transfer::simulate_insert / transfer::move_exact`; `screens::Screen / screens::ButtonBuilder / screens::EditBox` | partial | Fork | minecolonies-colony::buildings; minecolonies-colony::storage; minecolonies-colony::jobs | Capability providers require fork #13; screen shell does not replace BlockUI. |
| MC8 | MC: jobs and guard types | 72 | Implements professions, tasks, guard types and associated AI. | ResourceLocation, BlockPos, CompoundTag, ItemStack, AttributeModifier, FriendlyByteBuf, DamageSource | `mob_ai::{Goal,GoalRegistrar,VanillaGoals}`; `network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}` | partial | Fork | minecolonies-colony::jobs | Jobs depend on custom living mobs; factory and category require fork #12. |
| MC9 | MC: request system | 137 | Implements resource requests, resolvers, execution chains, tokens and serialization. | ItemStack, CompoundTag, FriendlyByteBuf, ResourceLocation, Component, TypeToken | `network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}`; `network::ItemStackCodecs / ByteBufCodecs::COMPOUND_TAG` | partial | Library | minecolonies-colony::requests | Ported model uses numeric tokens and JSON; network codecs need adaptation. |
| MC10 | MC: work orders | 18 | Distributes construction, upgrade and demolition orders to builders. | BlockPos, Level, CompoundTag, FriendlyByteBuf, AABB, Component | `world::Level::{play_sound,get_entities,send_particles,set_block}`; `progress::CriteriaTriggers / progress::PlayerProgress`; `network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}` | partial | Library | minecolonies-colony::workorders; minecolonies-colony::resources | Needs game adapters for order events and bounded network frames. |
| MC11 | MC: citizen interactions | 19 | Implements dialogs, notifications, recruitment and interaction responses. | Player, Level, Component, CompoundTag, ResourceLocation, BOWindow | `fabric::UseEntityCallback / forge::PlayerInteractEvent::EntityInteract`; `screens::Screen / screens::ButtonBuilder / screens::EditBox`; `forge::NetworkRegistry / SimpleChannel` | partial | Fork | minecolonies-quests::manager (quest dialogs) | Server entity-interact does not guarantee Java cancellation; client UI needs separate porting. |
| MC12 | MC: raid events | 15 | Plans and executes horde and ship raids and manages raiders. | EntityType, LivingEntity, Entity, BlockPos, Path, CompoundTag, Component | `entity_types::EntityType::builder / fabric::FabricEntityTypeBuilder`; `worldgen::StructureTemplateManager::place_in_world`; `mob_ai::{PathfinderMob,Navigation,MoveControl,LookControl,JumpControl}` | partial | Fork | minecolonies-colony::raids | Custom mob factory missing: fork #12; structure placement lacks entities and processors. |
| MC13 | MC: crafting and crafter recipes | 38 | Implements crafter recipes, ingredients, storage and matching. | Recipe, RecipeManager, RecipeSerializer, Ingredient, IIngredientSerializer, ItemStack, ForgeRegistries | `recipes::{register_crafting,register_type,recipes_of_type}`; `network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}` | partial | Fork | minecolonies-data::recipes; minecolonies-colony::requests | General RecipeManager and machine recipe selection missing: fork #20; loot-table hints not ported. |
| MC14 | MC: research | 39 | Implements research trees, effects, costs, requirements and progress. | ResourceLocation, CompoundTag, ItemStack, ForgeRegistries, FriendlyByteBuf, Player | `resource_key::ResourceKey`; `network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}` | partial | Library | minecolonies-research::global; minecolonies-research::local | Tree is ported; registry, inventory and network integration remain platform work. |
| MC15 | MC: quests | 53 | Implements quest templates and instances, conditions, objectives, dialogs and rewards. | Player, ItemStack, Block, CompoundTag, ResourceLocation, Component, ForgeRegistries | `world::Player::{get_inventory,add_item,drop,give_experience_points}`; `fabric::PlayerBlockBreakEvents::{AFTER,CANCELED}`; `screens::Screen / screens::ButtonBuilder / screens::EditBox` | partial | Fork | minecolonies-quests::template; minecolonies-quests::manager | Confirmed block-break event missing; needs fork; platform connects quest events. |
| MC16 | MC: citizen entity and handlers | 39 | Implements citizens and visitors, combat handlers, happiness, skills and sync. | Entity, LivingEntity, EntityDataAccessor, CompoundTag, IItemHandler, MenuProvider, DamageSource | `entity_types::EntityType::builder / fabric::FabricEntityTypeBuilder`; `entity_data::SynchedEntityData / entity_nbt::AdditionalSaveData`; `mob_ai::{Goal,GoalRegistrar,VanillaGoals}` | partial | Fork | minecolonies-colony::citizen; minecolonies-data::visitors | Arbitrary living mob factory and MobCategory need fork #12; rendering depends on entity registration path, see living entities below. |
| MC17 | MC: AI state machines and jobs | 131 | Implements citizen state machines and building, mining, farming and combat AI. | BlockPos, ItemStack, BlockState, Level, LivingEntity, InteractionHand, Component | `mob_ai::{Goal,GoalRegistrar,VanillaGoals}`; `mob_ai::{PathfinderMob,Navigation,MoveControl,LookControl,JumpControl}`; `world::Level::{play_sound,get_entities,send_particles,set_block}` | partial | Fork | structurize-placement::colony; minecolonies-colony::colony | Custom living mobs need fork #12; mob AI may overwrite navigation commands. |
| MC18 | MC: pathfinding | 46 | Implements path jobs, navigation, obstacle handling and unsticking. | BlockPos, Mob, GroundPathNavigation, MoveControl, Path, Node, BlockState, VoxelShape | `mob_ai::{PathfinderMob,Navigation,MoveControl,LookControl,JumpControl}` | partial | Fork | — | Mob AI may replace controls; arbitrary living mobs need fork #12. |
| MC19 | MC: raid and camp mobs | 99 | Implements variants, combat, attributes and persistence for raiders. | EntityType, MobSpawnType, Level, Attributes, CompoundTag, ICapabilitySerializable, Enemy | `entity_types::EntityType::builder / fabric::FabricEntityTypeBuilder`; `fabric::FabricDefaultAttributeRegistry / forge::EntityAttributeCreationEvent / forge::EntityAttributeModificationEvent`; `transfer::simulate_insert / transfer::move_exact` | partial | Fork | — | Arbitrary living mob factory and MobCategory (#12) and capability providers (#13) missing. |
| MC20 | MC: other entities | 12 | Implements seat, minecart, cavalry horse and projectiles with data and behavior. | Entity, EntityType, Horse, Arrow, Projectile, SynchedEntityData, NetworkHooks, DamageSource | `entity_types::EntityType::builder / fabric::FabricEntityTypeBuilder`; `projectiles::ProjectileBehavior`; `entity_data::SynchedEntityData / entity_nbt::AdditionalSaveData` | partial | Fork | — | Arbitrary living mob factory and MobCategory missing (#12); adapt projectiles and synchronization. |
| MC21 | MC: BlockUI client windows | 99 | Implements colony, building and citizen lists, settings and commands. | Screen, Minecraft, Component, ItemStack, BOWindow, Button, ScrollingList, Network | `screens::Screen / screens::ButtonBuilder / screens::EditBox`; `gui::GuiGraphics`; `forge::NetworkRegistry / SimpleChannel` | partial | Library | blockui::layout | BlockUI ports XML and layout, not game windows; input and state need adaptation. |
| MC22 | MC: client entity models | 106 | Implements geometry and poses for citizen professions and raiders. | HumanoidModel, ModelPart, PartPose, LayerDefinition, MeshDefinition, VertexConsumer, PoseStack | `fabric::EntityRendererRegistry / EntityModelLayerRegistry / LivingEntityFeatureRendererRegistrationCallback`; `render_primitives::{MultiBufferSource,VertexConsumer,RenderType}` | partial | Fork | — | Arbitrary entity registration needs fork #12; renderer path differs by type, see below; vertex materials are incomplete. |
| MC23 | MC: client entity and BE rendering, highlights and particles | 57 | Renders creatures, block entities, items, world highlights and particles. | EntityRendererProvider, BlockEntityRenderer, MobRenderer, RenderLayer, PoseStack, VertexConsumer, ParticleProvider, RenderType | `forge::event::client::EntityRenderersEvent`; `fabric::BlockEntityRendererFactories / forge::EntityRenderersEvent::RegisterRenderers::register_block_entity_renderer`; `fabric::WorldRenderEvents::LAST`; `fabric::ParticleFactoryRegistry / forge::RegisterParticleProvidersEvent` | partial | Fork | — | General entity rendering needs #21564; arbitrary materials and render contexts are limited. |
| MC24 | MC: networking | 132 | Synchronizes colonies, buildings and requests and receives player actions. | FriendlyByteBuf, NetworkEvent, LogicalSide, CompoundTag, ItemStack, ServerPlayer, BlockPos | `forge::NetworkRegistry / SimpleChannel`; `network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}`; `fabric::ServerPlayNetworking::send / ClientPlayNetworking::send / forge::PacketDistributor` | partial | Library | — | Typed directions and 4096-byte frame limit require large message redesign. |
| MC25 | MC: commands | 62 | Implements colony, citizen and permission commands with custom arguments. | CommandSourceStack, CommandContext, LiteralArgumentBuilder, ArgumentType, IntegerArgumentType, Component, ServerPlayer | `fabric::CommandRegistrationCallback / forge::RegisterCommandsEvent` | partial | Fork | — | Flat commands; literals after arguments and node checks require fork #15. |
| MC26 | MC: configuration | 5 | Defines client, common and server settings and defaults. | ForgeConfigSpec, ModConfig, ModLoadingContext, Predicate | `forge::ModConfig::register` | partial | Fork | — | STARTUP loads with COMMON; early SERVER config and settings screen need fork #21. |
| MC27 | MC: Forge events and capabilities | 14 | Handles game events and client registration; stores world and chunk colony bindings. | SubscribeEvent, TickEvent, BlockEvent, PlayerInteractEvent, EntityJoinLevelEvent, Capability, ICapabilitySerializable, LevelChunk | `forge::EventBus::register(object)`; `fabric::ServerEntityEvents::{ENTITY_LOAD,ENTITY_UNLOAD} / forge::EntityJoinLevelEvent,EntityLeaveLevelEvent`; `transfer::simulate_insert / transfer::move_exact` | partial | Fork | — | No subscriber auto-scan; capability providers require fork #13. |
| MC28 | MC: MineColonies event bus | 27 | Implements the colony, building and citizen event bus and a separate Forge recipe update event. | Player, Entity, DamageSource, CompoundTag, BlockPos, net.minecraftforge.eventbus.api.Event | `forge::EventBus::post (cancellation)` | not needed | — | — | pure in-mod event bus; ported as Rust code |
| MC29 | MC: advancements and criterion triggers | 45 | Defines criteria for buildings, population, citizen actions and UI. | CriterionTrigger, CriterionTriggerInstance, AbstractCriterionTriggerInstance, CriteriaTriggers, PlayerAdvancements, ServerPlayer, ContextAwarePredicate | `progress::CriteriaTriggers / progress::PlayerProgress` | partial | Library | — | Mod triggers can be invoked by ID; arbitrary criterion grants are unsupported. |
| MC30 | MC: data listeners | 10 | Reloads JSON names, diseases, recipes, visitors, quests and research. | SimpleJsonResourceReloadListener, ResourceManager, ResourceLocation, ItemStack, FriendlyByteBuf, BuiltInRegistries | `resources::SERVER_RELOAD_LISTENERS` (see `docs/java-porting.md`, “SimplePreparableReloadListener”) | partial | — | minecolonies-data::names; minecolonies-data::recipes; minecolonies-data::colony; minecolonies-data::visitors; minecolonies-quests::template; minecolonies-research::global | game-verified for packaged data at join and /reload only |
| MC31 | MC: placement handlers and structures | 25 | Implements special handlers for huts, fields, racks and colony structures. | IPlacementHandler, IPlacementContext, Level, BlockPos, BlockState, BlockEntity, CompoundTag, ItemStack | `world::Level::{play_sound,get_entities,send_particles,set_block}`; `block_entity::BlockEntity`; `worldgen::StructureTemplateManager::place_in_world` | partial | Fork | structurize-placement::handlers | BE rotation and special handler integration incomplete; BE load/save and update packet require #19. |
| MC32 | MC: datagen | 49 | Generates recipes, loot, tags, advancements, research and resources. | DataProvider, PackOutput, FinishedRecipe, LootTable, ForgeRegistries, ExistingFileHelper | — | not needed | — | — | Game generator APIs are unnecessary; use prepared resources or a separate generator. |
| MC33 | MC: integrations | 49 | Integrates JEI, JourneyMap and other mod compatibility for recipes, blocks and blueprints. | IModPlugin, IRecipeCategory, RecipeType, IGuiHelper, ItemStack, Level, BlockState | — | not needed | — | minecolonies-data::blueprint_paths | Integration omitted; blueprint path conversion separately partially ported. |
| MC34 | MC: debugging | 7 | Provides debug commands, citizen screen and AI/path history messages. | CommandSourceStack, LiteralArgumentBuilder, FriendlyByteBuf, NetworkEvent, Player, Component, FMLEnvironment | `fabric::CommandRegistrationCallback / forge::RegisterCommandsEvent`; `forge::NetworkRegistry / SimpleChannel`; `screens::Screen / screens::ButtonBuilder / screens::EditBox` | partial | Library | — | Commands, screen and network protocol need SDK adaptation. |
| MC35 | MC: utilities and constants | 88 | Provides position, item, inventory, world, entity, message and blueprint utilities. | BlockPos, Level, ItemStack, BlockState, CompoundTag, BlockEntity, IItemHandler, ServerPlayer | `world::Level::{play_sound,get_entities,send_particles,set_block}`; `world::Player::{get_inventory,add_item,drop,give_experience_points}`; `transfer::simulate_insert / transfer::move_exact` | partial | Fork | minecolonies-colony::citizen::skills; structurize-placement::rules; minecolonies-data::names | Inventory snapshots and world writes are limited; capability provider lookup requires fork #13. |

## Living entities on SDK 83fb8bb

Source inspection only; no new entity type has been game-tested here. Paths are relative to the Horizon SDK checkout.

1. **Partial — types and spawning.** `crates/horizon-mod-vocab/src/parts/entity_types.rs::declare_general_entity` registers only nonliving `Misc`; `crates/horizon-mod-package/src/content.rs::LIVING_TEMPLATES` provides living mod IDs based on six templates. `crates/horizon-mod-vocab/src/host/levels.rs::level_spawn_mob` spawns registered mobs but accepts no initial NBT; `host/entities.rs::summon` accepts a compound under its contract. **TODO(Fork):** arbitrary living category, factory and insertion at `crates/horizon-mod-vocab/src/parts/entity_types.rs::declare_general_entity`, `crates/horizon-client/src/game/entities/general.rs::general_type_catalog`, `crates/horizon-client/src/game/mobs/creatures/mod.rs::create_mob_reason` and `insert_spawned_mob`, `crates/horizon-client/src/game/modding/native_level_spawning.rs::level_spawn_mob`, and `native_entities.rs::summon`.
2. **Partial — ticks, goals and navigation.** `crates/horizon-mod-vocab/src/parts/entities.rs::EntityPart::register_goals` and `entity/goals.rs::GoalContext::move_to_path` support mod goals and paths; paths may be truncated or replaced, and goal state is not automatically saved. Villagers use a brain rather than only goal selectors. **TODO(Fork):** full brain and controller replacement at `crates/horizon-client/src/mobs.rs` and `crates/horizon-client/src/game/mobs/creatures/mod.rs`.
3. **Partial — inventory, equipment and persistence.** `crates/horizon-mod-vocab/src/host/living.rs::living_equipment` and `living_set_equipment` expose equipment; `entity/entity_capability.rs::ENTITY_ITEMS` is equipment, not a citizen backpack. `host/mod_state.rs::attachments` supports persistent mod data without automatic client sync. **TODO(Fork):** native mob inventory and pickup in `crates/horizon-mod-vocab/src/entity/entity_capability.rs` and `crates/horizon-client/src/game/mobs/creatures/mod.rs`; Java-style NBT callbacks in `crates/horizon-client/src/game/world/persist.rs`. Attachments and mod logic are an alternative.
4. **Partial — interaction, menus, damage and death.** `crates/horizon-mod-vocab/src/hooks/entity_interact.rs` runs independently on each side; `host/players.rs::player_open_mod_menu` opens registered menus. `host/entities.rs::entity_hurt` and `hooks/living_damage_pre.rs`, `living_damage_post.rs`, `living_death.rs` and `living_death_post.rs` cover ordinary living mobs, not arbitrary Java overrides. **TODO(Fork):** custom override dispatch in `crates/horizon-client/src/game/mobs/creatures/mod.rs::interact_mob` and the server mob damage/death paths.
5. **Partial — sleeping and sitting.** `crates/horizon-mod-vocab/src/host/living.rs::living_start_sleeping` supports players, villagers and wandering traders; template applicability remains untested in-game. `host/entities.rs::entity_start_riding` creates a passenger relationship, not an arbitrary sitting pose. **TODO(Fork):** other mobs' sleep in `crates/horizon-client/src/game/modding/native_living_flags.rs::Game::living_start_sleeping` and related stop/read/sync paths; sitting pose setter and synchronization in `crates/horizon-mod-vocab/src/host/entities.rs` and client rendering.
6. **Partial — client rendering.** `crates/horizon-mod-vocab/src/hooks/register_entity_renderers.rs` registers a code renderer for content-template living mod IDs; `crates/horizon-client/src/game/modding/native_entity_renderers.rs::EntityRendererTable::resolve` resolves those mob types. The renderer replaces vanilla model and layers and must draw its own humanoid, skin and equipment. Declarative model/skin fields are missing; #21564 concerns the general/native entity route, not proof that content-template mobs fail. **TODO(Fork):** general entity route in `crates/horizon-client/src/game/modding/native_entity_renderers.rs::EntityRendererTable::resolve` and render pass; declarative models in `crates/horizon-mod-package/src/content/entity_type.rs::EntityType`, `crates/horizon-mod-package/src/content.rs`, `crates/horizon-client/src/mod_content/entity_sounds.rs::mod_entity_row`, and `crates/horizon-client/src/mobs/render.rs`.
7. **Available, limited — vanilla living templates.** `crates/horizon-mod-package/src/content.rs::LIVING_TEMPLATES` provides villager, wandering trader, zombie, cat, parrot and wolf templates with mod IDs; `crates/horizon-mod-vocab/src/parts/entities.rs::EntityPart::register_goals` attaches goals. This is not arbitrary subclass, brain, factory or category replacement. **TODO(Fork):** arbitrary factories and brain control at the registration and mob creation/tick paths in items 1–2 above.

## Resources

Main and generated counts below are separate file counts, not unique paths: identify collisions and upstream precedence before merging.

* **MineColonies:** main assets include 95 blockstates, 218 block and 180 item models, 4,195 textures, 94 GUI XML files and 68 sounds; generated assets add 69 item models, 3,481 textures and 2 language files. Its 9,996 blueprint-tree files include 9,515 `.blueprint` files (25,231,401 bytes). Main data include 326 structures, 38 quests, 29 visitors and 38 processor lists; generated data include 217 advancements, 146 loot tables, 158 recipes, 161 crafter recipes and 327 research files, plus tags and other data. Other namespaces include `minecraft`, `forge` and `structurize`.
* **Structurize:** 10 blockstates, 7 block and 14 item models, 287 textures, 12 GUI XML files, one 1,154-byte blueprint, 6 recipes and main/generated tags.
* **BlockUI:** 6 GUI files (5 XML, 1 XSD), 8 GUI textures, 1 language file and 1 block-entity-type tag; no generated tree in the inventory.
* **Domum Ornamentum:** main assets have 3 blockstates, 205 block and 16 item models and 57 textures; generated assets add 97 blockstates, 225 block and 103 item models and 1 language file. Generated data include 56 advancements, 56 loot tables, 138 recipes, 27 block tags and 2 item tags, plus 15 vanilla block tags.

For 26.3, migrate singular datapack and tag directories, item stack components, applicable recipes, loot functions, advancement predicates and structure NBT; add `assets/<ns>/items/` definitions for registered items and check worldgen, models and references. Do not globally replace loot `condition` fields. Forge conditions, serializers, global loot modifiers and tag semantics require explicit treatment.

`mc-upgrade` covers selected datapack paths, vanilla recipes, block/item tags, loot, advancements, processor lists, structure NBT and blueprints, but targets the **26.1** registry, not 26.3. Review foreign/unconvertible reports, DataVersion and 26.3 output. It copies mod-specific quest, research and other schemas without conversion; quest item NBT, assets, GUI XML, Forge integration and item definitions need separate work. Its conditional real-data tests are not evidence of 26.3 game loading.

In 26.3 the loot reader in `crates/horizon-world/src/loot.rs` selects a condition or a function by its `type` discriminator (`condition()` around 1819-1918, pools and modifiers around 1930-1935 and 2524-2637) and reads the outer keys `condition` and `modifier`; an unknown or missing `type` evaluates false, and the old outer `conditions`/`functions` keys are not read at all, so such a restriction is silently dropped rather than emptying the table. `mc-upgrade` writes the 26.1 spelling (`conditions`, `functions`, `function`), so a 26.3 post-pass must rename the outer keys and move each node's `condition`/`function` value into `type` for every loot table, including the mod's own.

A native `.hmod` has a flat root with its manifest, Cargo files and allowed source, plus `assets/<ns>/...` and `data/<ns>/...`; source under `src/` is restricted to `.rs` and `.toml`. Content path segments use `[a-z0-9_.-]`; binary and XML content are allowed within valid paths, without implying loader support. Root `blueprints/` must move under `data/<ns>/` and its loader must change. Content limits are **65,536 files, 16 MiB per file and 512 MiB unpacked total**; source has separate limits (65,536 files, 64 MiB unpacked, one registry file at 64 MiB). Verify vanilla/Forge and cross-mod namespace ownership and override policy rather than claiming `minecraft` or assuming those paths are accepted. Use server reload listeners for server data and client asset listeners for assets.

## Registry size from resources

### Registration: implemented declarations and Java differences

The `src/registry.rs` of each port declares blocks and items through `mod_api::Hooks`.
Structurize declares 4 blocks, 4 generated block items and 5 separate items;
Domum Ornamentum 100 blocks and 100 generated block items; MineColonies
86 blocks, 85 generated block items and 145 separate items. These are declarations,
not proof that the Java content, its assets, or the namespace was admitted in-game.
They do not cover every ID in the resource inventory below, nor block entity types.

| Area | Current approximation and remaining difference |
|---|---|
| Classes and states | Vanilla templates replace Java classes. Doors and banners use their matching vanilla types; construction tape uses a fence plus its own facing; barrel, grave, rack, postbox and stash use a barrel plus any custom state. The barrel has extra vanilla states and behavior. State defaults, ordering, placement, connections, and unrendered Java values still need comparison. |
| Domum Ornamentum | Stair, slab, wall, fence, door and trapdoor templates already follow the base class; 16 floating carpets use carpet rather than stone. Constructor strength and sound, relevant no-occlusion, push reaction, light and the white-paper collision override are declared for all 25 inventoried block classes. Floating support, material-dependent behavior, spawn and conductor predicates are not implemented; states, shapes and defaults still require further verification. |
| Block properties | Substitution blocks carry Java instabreak, oak-plank resistance and sound, and no-occlusion; MineColonies huts, crops, gates, farmland, tape and selected decorations have constructor values. Other constructors, shapes and special behavior have not all been audited. `forceSolidOff` is not exposed by `crates/horizon-mod-vocab/src/content/content_declarations.rs::BlockProperties` or `crates/horizon-gameplay/src/api_values/content_declarations.rs::TryIntoEngine::try_into_engine`. |
| Rack resistance | Java uses infinity; `crates/horizon-mod-package/src/content.rs::check_block` rejects non-finite resistance. The barrel template's finite value remains. |
| Items | Food nutrition and saturation, explicit initializer durability and scroll limits, several constructor durability and stack limits, uncommon tool rarity and no-repair component removals are declared. Food consumption, other stack limits, armor attributes and item-specific behavior need further Java comparison. Standing/wall banners cannot yet be paired: `crates/horizon-mod-package/src/content.rs::check_block` only accepts `wall_block` for signs. |
| Block entities and assets | Declarations do not implement colony containers, inventories, models, drops or Java callbacks; registering a vanilla template does not port these. |

| ID group | Transferred | Still outstanding |
|---|---|---|
| `structurize:block*` | Strength, sound and occlusion | Solid-off, shapes, substitution behavior and block entity |
| `structurize:caliper`, `scepter*`, `shapetool` | Stack limits; uncommon and no-repair for scan/tag tools | Tool actions and full item-constructor audit |
| `domum_ornamentum:*` blocks | Class-based strength/sound; light, push and collision overrides where identified | Custom material behavior, state/shape/default verification and block entities |
| `minecolonies:blockhut*`, postbox, stash | Base hardness, sound, occlusion | Infinite resistance, inventories, placement and custom logic |
| `minecolonies:gate_*`, crops, farmland, tape and decorations | Constructor values and selected collision overrides | Crop age 0–6 vs wheat 0–7, gate behavior, predicates and block-specific actions |
| `minecolonies:*` items | Listed food, durability, rarity, stack and repair component changes | Remaining item and block-item audit, armor and item actions |
| `*:blockentity` | No declarations yet | Entity type registration and behavior |

The Java registrations are not fully literal, so the block and item ids were cross-checked against resource file names (`inv/registry-check.md`): blockstates and `block.<ns>.*` translation keys for blocks, item models and `item.<ns>.*` keys for items. These are the sizes the port has to reach; a resource file is evidence of a name, not proof of registration.

| Mod | Blocks | Items | Block entity types |
|---|---:|---:|---:|
| minecolonies | 95 | 248 | 14 |
| structurize | 10 | 14 | 1 |
| domum_ornamentum | 100 | 118 | 2 |
| blockui | 0 | 0 | 0 |

Two Java hazards are resolved here: `blockScarecrow` is registered as `minecolonies:blockhutfield` (it inherits `REGISTRY_NAME`), and the six registrations that code inspection could not reduce to a literal (`blockScarecrow`, `blockHutTavern`, `blockHutStable`, `blockColonyBanner`, `blockSimpleQuarry`, `blockMediumQuarry`) all have matching `blockstates/` files at the names above. BlockUI registers no blocks or items; its package `blockui.mod.item` holds only helpers, and its content is the `gui/` XML, textures and language files.

## Direct mappings

Filled in as groups are ported.

## Adaptations and API ownership

Filled in as groups are ported.

## Manual game check

Filled in as groups are ported.

## Class accounting

0 fully, 0 partially, 2633 not ported yet.

Filled in as groups are ported.

## Appendix: packages

| repo | package | classes | group |
|---|---|---:|---|
| BlockUI | com.ldtteam.blockui | 12 | BUI1 |
| BlockUI | com.ldtteam.blockui.controls | 22 | BUI1 |
| BlockUI | com.ldtteam.blockui.hooks | 7 | BUI2 |
| BlockUI | com.ldtteam.blockui.mod | 6 | BUI3 |
| BlockUI | com.ldtteam.blockui.mod.container | 1 | BUI3 |
| BlockUI | com.ldtteam.blockui.mod.item | 2 | BUI3 |
| BlockUI | com.ldtteam.blockui.support | 1 | BUI2 |
| BlockUI | com.ldtteam.blockui.util | 4 | BUI1 |
| BlockUI | com.ldtteam.blockui.util.color | 4 | BUI1 |
| BlockUI | com.ldtteam.blockui.util.cursor | 2 | BUI2 |
| BlockUI | com.ldtteam.blockui.util.records | 2 | BUI1 |
| BlockUI | com.ldtteam.blockui.util.resloc | 1 | BUI1 |
| BlockUI | com.ldtteam.blockui.util.texture | 5 | BUI2 |
| BlockUI | com.ldtteam.blockui.views | 14 | BUI1 |
| BlockUI | com.ldtteam.blockui.util.color | 1 | BUI1 |
| DomumOrnamentum | com.ldtteam.domumornamentum | 1 | DO9 |
| DomumOrnamentum | com.ldtteam.domumornamentum.block | 5 | DO1 |
| DomumOrnamentum | com.ldtteam.domumornamentum.client.model.data | 1 | DO5 |
| DomumOrnamentum | com.ldtteam.domumornamentum.client.model.properties | 1 | DO5 |
| DomumOrnamentum | com.ldtteam.domumornamentum.entity.block | 1 | DO2 |
| DomumOrnamentum | com.ldtteam.domumornamentum.recipe | 3 | DO4 |
| DomumOrnamentum | com.ldtteam.domumornamentum.recipe.architectscutter | 2 | DO4 |
| DomumOrnamentum | com.ldtteam.domumornamentum.shingles | 1 | DO1 |
| DomumOrnamentum | com.ldtteam.domumornamentum.util | 2 | DO9 |
| DomumOrnamentum | com.ldtteam.domumornamentum | 2 | DO9 |
| DomumOrnamentum | com.ldtteam.domumornamentum.api | 1 | DO1 |
| DomumOrnamentum | com.ldtteam.domumornamentum.block | 18 | DO1 |
| DomumOrnamentum | com.ldtteam.domumornamentum.block.components | 1 | DO1 |
| DomumOrnamentum | com.ldtteam.domumornamentum.block.decorative | 17 | DO1 |
| DomumOrnamentum | com.ldtteam.domumornamentum.block.interfaces | 1 | DO1 |
| DomumOrnamentum | com.ldtteam.domumornamentum.block.types | 16 | DO1 |
| DomumOrnamentum | com.ldtteam.domumornamentum.block.vanilla | 7 | DO1 |
| DomumOrnamentum | com.ldtteam.domumornamentum.client.color | 2 | DO5 |
| DomumOrnamentum | com.ldtteam.domumornamentum.client.event.handlers | 4 | DO5 |
| DomumOrnamentum | com.ldtteam.domumornamentum.client.model.baked | 3 | DO5 |
| DomumOrnamentum | com.ldtteam.domumornamentum.client.model.geometry | 1 | DO5 |
| DomumOrnamentum | com.ldtteam.domumornamentum.client.model.loader | 1 | DO5 |
| DomumOrnamentum | com.ldtteam.domumornamentum.client.model.utils | 2 | DO5 |
| DomumOrnamentum | com.ldtteam.domumornamentum.client.render | 2 | DO5 |
| DomumOrnamentum | com.ldtteam.domumornamentum.client.screens | 1 | DO4 |
| DomumOrnamentum | com.ldtteam.domumornamentum.container | 2 | DO4 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen | 1 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.allbrick | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.bricks | 5 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.door | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.door.fancy | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.extra | 5 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.fence | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.fencegate | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.floatingcarpet | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.frames.dynamic | 2 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.frames.light | 3 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.frames.timber | 3 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.global | 5 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.panel | 2 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.pillar | 3 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.post | 3 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.shingle.normal | 3 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.shingle.slab | 3 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.slab | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.stair | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.trapdoor | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.trapdoor.fancy | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.utils | 1 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.wall.paper | 3 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.datagen.wall.vanilla | 4 | DO7 |
| DomumOrnamentum | com.ldtteam.domumornamentum.entity.block | 4 | DO2 |
| DomumOrnamentum | com.ldtteam.domumornamentum.event.handlers | 1 | DO9 |
| DomumOrnamentum | com.ldtteam.domumornamentum.item.decoration | 14 | DO3 |
| DomumOrnamentum | com.ldtteam.domumornamentum.item.interfaces | 1 | DO3 |
| DomumOrnamentum | com.ldtteam.domumornamentum.item.vanilla | 7 | DO3 |
| DomumOrnamentum | com.ldtteam.domumornamentum.jei | 4 | DO8 |
| DomumOrnamentum | com.ldtteam.domumornamentum.network | 1 | DO6 |
| DomumOrnamentum | com.ldtteam.domumornamentum.network.messages | 2 | DO6 |
| DomumOrnamentum | com.ldtteam.domumornamentum.tag | 1 | DO1 |
| DomumOrnamentum | com.ldtteam.domumornamentum.util | 7 | DO9 |
| Structurize | com.ldtteam.structurize.api.util | 12 | ST10 |
| Structurize | com.ldtteam.structurize.api.util.constant | 6 | ST10 |
| Structurize | com.ldtteam.structurize | 2 | ST10 |
| Structurize | com.ldtteam.structurize.blockentities | 2 | ST3 |
| Structurize | com.ldtteam.structurize.blockentities.interfaces | 1 | ST3 |
| Structurize | com.ldtteam.structurize.blocks | 1 | ST3 |
| Structurize | com.ldtteam.structurize.blocks.interfaces | 6 | ST3 |
| Structurize | com.ldtteam.structurize.blocks.schematic | 4 | ST3 |
| Structurize | com.ldtteam.structurize.blueprints | 1 | ST1 |
| Structurize | com.ldtteam.structurize.blueprints.v1 | 6 | ST1 |
| Structurize | com.ldtteam.structurize.client | 9 | ST6 |
| Structurize | com.ldtteam.structurize.client.fakelevel | 11 | ST6 |
| Structurize | com.ldtteam.structurize.client.gui | 10 | ST5 |
| Structurize | com.ldtteam.structurize.client.gui.util | 3 | ST5 |
| Structurize | com.ldtteam.structurize.client.model | 3 | ST6 |
| Structurize | com.ldtteam.structurize.client.rendercontext | 1 | ST6 |
| Structurize | com.ldtteam.structurize.client.rendertask | 1 | ST6 |
| Structurize | com.ldtteam.structurize.client.rendertask.task | 4 | ST6 |
| Structurize | com.ldtteam.structurize.client.rendertask.tasks | 3 | ST6 |
| Structurize | com.ldtteam.structurize.client.rendertask.util | 2 | ST6 |
| Structurize | com.ldtteam.structurize.commands | 9 | ST8 |
| Structurize | com.ldtteam.structurize.config | 4 | ST9 |
| Structurize | com.ldtteam.structurize.datagen | 3 | ST10 |
| Structurize | com.ldtteam.structurize.event | 5 | ST10 |
| Structurize | com.ldtteam.structurize.items | 12 | ST4 |
| Structurize | com.ldtteam.structurize.management | 3 | ST1 |
| Structurize | com.ldtteam.structurize.network | 1 | ST7 |
| Structurize | com.ldtteam.structurize.network.messages | 27 | ST7 |
| Structurize | com.ldtteam.structurize.network.messages.splitting | 1 | ST7 |
| Structurize | com.ldtteam.structurize.operations | 10 | ST2 |
| Structurize | com.ldtteam.structurize.placement | 15 | ST2 |
| Structurize | com.ldtteam.structurize.placement.handlers.placement | 6 | ST2 |
| Structurize | com.ldtteam.structurize.placement.structure | 3 | ST2 |
| Structurize | com.ldtteam.structurize.proxy | 3 | ST10 |
| Structurize | com.ldtteam.structurize.storage | 9 | ST1 |
| Structurize | com.ldtteam.structurize.storage.rendering | 2 | ST6 |
| Structurize | com.ldtteam.structurize.storage.rendering.types | 1 | ST6 |
| Structurize | com.ldtteam.structurize.tag | 1 | ST10 |
| Structurize | com.ldtteam.structurize.util | 19 | ST10 |
| Structurize | com.ldtteam.structurize.util | 1 | ST10 |
| minecolonies | com.minecolonies.api | 2 | MC1 |
| minecolonies | com.minecolonies.api.advancements | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.all_towers | 2 | MC29 |
| minecolonies | com.minecolonies.api.advancements.army_population | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.building_add_recipe | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.citizen_bury | 2 | MC29 |
| minecolonies | com.minecolonies.api.advancements.citizen_eat_food | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.citizen_resurrect | 2 | MC29 |
| minecolonies | com.minecolonies.api.advancements.click_gui_button | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.colony_population | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.complete_build_request | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.create_build_request | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.deep_mine | 2 | MC29 |
| minecolonies | com.minecolonies.api.advancements.max_fields | 2 | MC29 |
| minecolonies | com.minecolonies.api.advancements.open_gui_window | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.place_structure | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.place_supply | 3 | MC29 |
| minecolonies | com.minecolonies.api.advancements.undertaker_totem | 2 | MC29 |
| minecolonies | com.minecolonies.api.blocks | 12 | MC2 |
| minecolonies | com.minecolonies.api.blocks.decorative | 3 | MC2 |
| minecolonies | com.minecolonies.api.blocks.huts | 1 | MC2 |
| minecolonies | com.minecolonies.api.blocks.interfaces | 4 | MC2 |
| minecolonies | com.minecolonies.api.blocks.types | 3 | MC2 |
| minecolonies | com.minecolonies.api.client | 1 | MC22 |
| minecolonies | com.minecolonies.api.client.render.modeltype | 8 | MC22 |
| minecolonies | com.minecolonies.api.client.render.modeltype.registry | 1 | MC22 |
| minecolonies | com.minecolonies.api.colony | 20 | MC6 |
| minecolonies | com.minecolonies.api.colony.buildingextensions | 1 | MC7 |
| minecolonies | com.minecolonies.api.colony.buildingextensions.modules | 1 | MC7 |
| minecolonies | com.minecolonies.api.colony.buildingextensions.plantation | 1 | MC7 |
| minecolonies | com.minecolonies.api.colony.buildingextensions.registry | 1 | MC7 |
| minecolonies | com.minecolonies.api.colony.buildings | 12 | MC7 |
| minecolonies | com.minecolonies.api.colony.buildings.modules | 25 | MC7 |
| minecolonies | com.minecolonies.api.colony.buildings.modules.settings | 10 | MC7 |
| minecolonies | com.minecolonies.api.colony.buildings.modules.stat | 1 | MC7 |
| minecolonies | com.minecolonies.api.colony.buildings.registry | 3 | MC7 |
| minecolonies | com.minecolonies.api.colony.buildings.views | 2 | MC7 |
| minecolonies | com.minecolonies.api.colony.buildings.workerbuildings | 4 | MC7 |
| minecolonies | com.minecolonies.api.colony.colonyEvents | 7 | MC6 |
| minecolonies | com.minecolonies.api.colony.colonyEvents.descriptions | 3 | MC6 |
| minecolonies | com.minecolonies.api.colony.colonyEvents.registry | 2 | MC6 |
| minecolonies | com.minecolonies.api.colony.connections | 7 | MC6 |
| minecolonies | com.minecolonies.api.colony.guardtype | 1 | MC8 |
| minecolonies | com.minecolonies.api.colony.guardtype.registry | 3 | MC8 |
| minecolonies | com.minecolonies.api.colony.interactionhandling | 6 | MC11 |
| minecolonies | com.minecolonies.api.colony.interactionhandling.registry | 2 | MC11 |
| minecolonies | com.minecolonies.api.colony.jobs | 5 | MC8 |
| minecolonies | com.minecolonies.api.colony.jobs.registry | 3 | MC8 |
| minecolonies | com.minecolonies.api.colony.managers.interfaces | 17 | MC6 |
| minecolonies | com.minecolonies.api.colony.managers.interfaces.views | 1 | MC6 |
| minecolonies | com.minecolonies.api.colony.modules | 2 | MC7 |
| minecolonies | com.minecolonies.api.colony.permissions | 7 | MC6 |
| minecolonies | com.minecolonies.api.colony.requestsystem | 1 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.data | 13 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.factory | 4 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.factory.standard | 2 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.location | 3 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.management | 5 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.management.update | 1 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.manager | 3 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.request | 4 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.requestable | 13 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.requestable.crafting | 3 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.requestable.deliveryman | 4 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.requester | 2 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.resolver | 4 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.resolver.player | 1 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.resolver.retrying | 1 | MC9 |
| minecolonies | com.minecolonies.api.colony.requestsystem.token | 7 | MC9 |
| minecolonies | com.minecolonies.api.colony.workorders | 6 | MC10 |
| minecolonies | com.minecolonies.api.compatibility | 5 | MC33 |
| minecolonies | com.minecolonies.api.compatibility.candb | 2 | MC33 |
| minecolonies | com.minecolonies.api.compatibility.dynamictrees | 2 | MC33 |
| minecolonies | com.minecolonies.api.compatibility.newstruct | 1 | MC33 |
| minecolonies | com.minecolonies.api.compatibility.resourcefulbees | 2 | MC33 |
| minecolonies | com.minecolonies.api.compatibility.tinkers | 4 | MC33 |
| minecolonies | com.minecolonies.api.configuration | 5 | MC26 |
| minecolonies | com.minecolonies.api.crafting | 20 | MC13 |
| minecolonies | com.minecolonies.api.crafting.registry | 3 | MC13 |
| minecolonies | com.minecolonies.api.creativetab | 1 | MC1 |
| minecolonies | com.minecolonies.api.enchants | 1 | MC1 |
| minecolonies | com.minecolonies.api.entity | 2 | MC20 |
| minecolonies | com.minecolonies.api.entity.ai | 5 | MC17 |
| minecolonies | com.minecolonies.api.entity.ai.combat | 1 | MC17 |
| minecolonies | com.minecolonies.api.entity.ai.combat.threat | 3 | MC17 |
| minecolonies | com.minecolonies.api.entity.ai.statemachine | 3 | MC17 |
| minecolonies | com.minecolonies.api.entity.ai.statemachine.basestatemachine | 4 | MC17 |
| minecolonies | com.minecolonies.api.entity.ai.statemachine.states | 7 | MC17 |
| minecolonies | com.minecolonies.api.entity.ai.statemachine.tickratestatemachine | 9 | MC17 |
| minecolonies | com.minecolonies.api.entity.ai.statemachine.transitions | 3 | MC17 |
| minecolonies | com.minecolonies.api.entity.ai.workers.util | 3 | MC17 |
| minecolonies | com.minecolonies.api.entity.citizen | 4 | MC16 |
| minecolonies | com.minecolonies.api.entity.citizen.citizenhandlers | 10 | MC16 |
| minecolonies | com.minecolonies.api.entity.citizen.happiness | 10 | MC16 |
| minecolonies | com.minecolonies.api.entity.mobs | 10 | MC19 |
| minecolonies | com.minecolonies.api.entity.mobs.amazons | 6 | MC19 |
| minecolonies | com.minecolonies.api.entity.mobs.barbarians | 6 | MC19 |
| minecolonies | com.minecolonies.api.entity.mobs.drownedpirate | 2 | MC19 |
| minecolonies | com.minecolonies.api.entity.mobs.egyptians | 6 | MC19 |
| minecolonies | com.minecolonies.api.entity.mobs.pirates | 6 | MC19 |
| minecolonies | com.minecolonies.api.entity.mobs.registry | 1 | MC19 |
| minecolonies | com.minecolonies.api.entity.mobs.vikings | 6 | MC19 |
| minecolonies | com.minecolonies.api.entity.other | 2 | MC20 |
| minecolonies | com.minecolonies.api.entity.pathfinding | 5 | MC18 |
| minecolonies | com.minecolonies.api.entity.pathfinding.proxy | 1 | MC18 |
| minecolonies | com.minecolonies.api.entity.pathfinding.registry | 1 | MC18 |
| minecolonies | com.minecolonies.api.equipment | 1 | MC1 |
| minecolonies | com.minecolonies.api.equipment.registry | 1 | MC1 |
| minecolonies | com.minecolonies.api.eventbus | 3 | MC28 |
| minecolonies | com.minecolonies.api.eventbus.events | 4 | MC28 |
| minecolonies | com.minecolonies.api.eventbus.events.colony | 8 | MC28 |
| minecolonies | com.minecolonies.api.eventbus.events.colony.buildings | 4 | MC28 |
| minecolonies | com.minecolonies.api.eventbus.events.colony.citizens | 6 | MC28 |
| minecolonies | com.minecolonies.api.eventbus.events.colony.permissions | 2 | MC28 |
| minecolonies | com.minecolonies.api.inventory | 2 | MC5 |
| minecolonies | com.minecolonies.api.inventory.api | 2 | MC5 |
| minecolonies | com.minecolonies.api.inventory.container | 8 | MC5 |
| minecolonies | com.minecolonies.api.items | 10 | MC4 |
| minecolonies | com.minecolonies.api.loot | 4 | MC1 |
| minecolonies | com.minecolonies.api.network | 2 | MC24 |
| minecolonies | com.minecolonies.api.quests | 17 | MC15 |
| minecolonies | com.minecolonies.api.quests.registries | 1 | MC15 |
| minecolonies | com.minecolonies.api.research | 16 | MC14 |
| minecolonies | com.minecolonies.api.research.costs | 3 | MC14 |
| minecolonies | com.minecolonies.api.research.factories | 4 | MC14 |
| minecolonies | com.minecolonies.api.research.requirements | 3 | MC14 |
| minecolonies | com.minecolonies.api.research.util | 2 | MC14 |
| minecolonies | com.minecolonies.api.sounds | 7 | MC1 |
| minecolonies | com.minecolonies.api.tileentities | 11 | MC3 |
| minecolonies | com.minecolonies.api.util | 35 | MC35 |
| minecolonies | com.minecolonies.api.util.constant | 22 | MC35 |
| minecolonies | com.minecolonies.api.util.constant.translation | 8 | MC35 |
| minecolonies | com.minecolonies.apiimp | 2 | MC1 |
| minecolonies | com.minecolonies.apiimp.initializer | 24 | MC1 |
| minecolonies | com.minecolonies.core | 2 | MC1 |
| minecolonies | com.minecolonies.core.blocks | 11 | MC2 |
| minecolonies | com.minecolonies.core.blocks.decorative | 4 | MC2 |
| minecolonies | com.minecolonies.core.blocks.huts | 55 | MC2 |
| minecolonies | com.minecolonies.core.blocks.schematic | 1 | MC2 |
| minecolonies | com.minecolonies.core.client.gui | 34 | MC21 |
| minecolonies | com.minecolonies.core.client.gui.blockui | 1 | MC21 |
| minecolonies | com.minecolonies.core.client.gui.citizen | 7 | MC21 |
| minecolonies | com.minecolonies.core.client.gui.containers | 8 | MC5 |
| minecolonies | com.minecolonies.core.client.gui.huts | 4 | MC21 |
| minecolonies | com.minecolonies.core.client.gui.map | 5 | MC21 |
| minecolonies | com.minecolonies.core.client.gui.modules | 4 | MC21 |
| minecolonies | com.minecolonies.core.client.gui.modules.building | 24 | MC21 |
| minecolonies | com.minecolonies.core.client.gui.questlog | 6 | MC21 |
| minecolonies | com.minecolonies.core.client.gui.townhall | 14 | MC21 |
| minecolonies | com.minecolonies.core.client.model | 86 | MC22 |
| minecolonies | com.minecolonies.core.client.model.raiders | 9 | MC22 |
| minecolonies | com.minecolonies.core.client.particles | 1 | MC23 |
| minecolonies | com.minecolonies.core.client.render | 16 | MC23 |
| minecolonies | com.minecolonies.core.client.render.mobs | 2 | MC23 |
| minecolonies | com.minecolonies.core.client.render.mobs.amazon | 4 | MC23 |
| minecolonies | com.minecolonies.core.client.render.mobs.barbarians | 3 | MC23 |
| minecolonies | com.minecolonies.core.client.render.mobs.drownedpirates | 3 | MC23 |
| minecolonies | com.minecolonies.core.client.render.mobs.egyptians | 4 | MC23 |
| minecolonies | com.minecolonies.core.client.render.mobs.norsemen | 4 | MC23 |
| minecolonies | com.minecolonies.core.client.render.mobs.pirates | 4 | MC23 |
| minecolonies | com.minecolonies.core.client.render.modeltype.registry | 1 | MC22 |
| minecolonies | com.minecolonies.core.client.render.projectile | 2 | MC23 |
| minecolonies | com.minecolonies.core.client.render.worldevent | 11 | MC23 |
| minecolonies | com.minecolonies.core.client.render.worldevent.highlightmanager | 3 | MC23 |
| minecolonies | com.minecolonies.core.colony | 15 | MC6 |
| minecolonies | com.minecolonies.core.colony.buildingextensions | 3 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildingextensions.modules | 1 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildingextensions.registry | 1 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings | 8 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.modules | 41 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.modules.expedition | 1 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.modules.settings | 15 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.moduleviews | 35 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.registry | 3 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.utils | 3 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.views | 5 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.workerbuildings | 50 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.workerbuildings.plantation | 1 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.workerbuildings.plantation.modules.generic | 5 | MC7 |
| minecolonies | com.minecolonies.core.colony.buildings.workerbuildings.plantation.modules.specific | 13 | MC7 |
| minecolonies | com.minecolonies.core.colony.crafting | 11 | MC13 |
| minecolonies | com.minecolonies.core.colony.eventhooks | 1 | MC6 |
| minecolonies | com.minecolonies.core.colony.eventhooks.buildingEvents | 5 | MC6 |
| minecolonies | com.minecolonies.core.colony.eventhooks.citizenEvents | 6 | MC6 |
| minecolonies | com.minecolonies.core.colony.events.raid | 4 | MC12 |
| minecolonies | com.minecolonies.core.colony.events.raid.amazonevent | 1 | MC12 |
| minecolonies | com.minecolonies.core.colony.events.raid.barbarianEvent | 2 | MC12 |
| minecolonies | com.minecolonies.core.colony.events.raid.egyptianevent | 1 | MC12 |
| minecolonies | com.minecolonies.core.colony.events.raid.norsemenevent | 2 | MC12 |
| minecolonies | com.minecolonies.core.colony.events.raid.pirateEvent | 5 | MC12 |
| minecolonies | com.minecolonies.core.colony.interactionhandling | 8 | MC11 |
| minecolonies | com.minecolonies.core.colony.interactionhandling.registry | 3 | MC11 |
| minecolonies | com.minecolonies.core.colony.jobs | 49 | MC8 |
| minecolonies | com.minecolonies.core.colony.jobs.guard | 6 | MC8 |
| minecolonies | com.minecolonies.core.colony.jobs.registry | 2 | MC8 |
| minecolonies | com.minecolonies.core.colony.jobs.views | 3 | MC8 |
| minecolonies | com.minecolonies.core.colony.managers | 15 | MC6 |
| minecolonies | com.minecolonies.core.colony.managers.views | 1 | MC6 |
| minecolonies | com.minecolonies.core.colony.permissions | 3 | MC6 |
| minecolonies | com.minecolonies.core.colony.pvp | 1 | MC6 |
| minecolonies | com.minecolonies.core.colony.requestable | 1 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.data | 9 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.init | 2 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.locations | 2 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.management | 1 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.management.handlers | 5 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.management.handlers.update | 1 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.management.handlers.update.implementation | 4 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.management.manager | 2 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.management.manager.wrapped | 3 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.requesters | 2 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.requesters.factories | 1 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.requests | 3 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.resolvers | 13 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.resolvers.core | 5 | MC9 |
| minecolonies | com.minecolonies.core.colony.requestsystem.resolvers.factory | 12 | MC9 |
| minecolonies | com.minecolonies.core.colony.workorders | 7 | MC10 |
| minecolonies | com.minecolonies.core.colony.workorders.view | 5 | MC10 |
| minecolonies | com.minecolonies.core.commands | 5 | MC25 |
| minecolonies | com.minecolonies.core.commands.arguments | 4 | MC25 |
| minecolonies | com.minecolonies.core.commands.citizencommands | 10 | MC25 |
| minecolonies | com.minecolonies.core.commands.colonycommands | 22 | MC25 |
| minecolonies | com.minecolonies.core.commands.colonycommands.requestsystem | 2 | MC25 |
| minecolonies | com.minecolonies.core.commands.commandTypes | 3 | MC25 |
| minecolonies | com.minecolonies.core.commands.generalcommands | 9 | MC25 |
| minecolonies | com.minecolonies.core.commands.killcommands | 7 | MC25 |
| minecolonies | com.minecolonies.core.compatibility | 1 | MC33 |
| minecolonies | com.minecolonies.core.compatibility.jei | 12 | MC33 |
| minecolonies | com.minecolonies.core.compatibility.jei.transfer | 7 | MC33 |
| minecolonies | com.minecolonies.core.compatibility.journeymap | 1 | MC33 |
| minecolonies | com.minecolonies.core.compatibility.journeymap.v5 | 6 | MC33 |
| minecolonies | com.minecolonies.core.compatibility.journeymap.v6 | 6 | MC33 |
| minecolonies | com.minecolonies.core.datalistener | 9 | MC30 |
| minecolonies | com.minecolonies.core.datalistener.model | 1 | MC30 |
| minecolonies | com.minecolonies.core.debug | 1 | MC34 |
| minecolonies | com.minecolonies.core.debug.command | 1 | MC34 |
| minecolonies | com.minecolonies.core.debug.gui | 1 | MC34 |
| minecolonies | com.minecolonies.core.debug.messages | 4 | MC34 |
| minecolonies | com.minecolonies.core.enchants | 1 | MC1 |
| minecolonies | com.minecolonies.core.entity.ai | 1 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.cavalry | 2 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.combat | 3 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.minimal | 11 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.visitor | 1 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers | 8 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers.builder | 1 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers.crafting | 17 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers.education | 4 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers.guard | 10 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers.guard.training | 3 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers.production | 4 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers.production.agriculture | 6 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers.production.herders | 7 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers.service | 5 | MC17 |
| minecolonies | com.minecolonies.core.entity.ai.workers.util | 10 | MC17 |
| minecolonies | com.minecolonies.core.entity.citizen | 2 | MC16 |
| minecolonies | com.minecolonies.core.entity.citizen.citizenhandlers | 11 | MC16 |
| minecolonies | com.minecolonies.core.entity.mobs | 5 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.aitasks | 6 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.camp.amazons | 3 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.camp.barbarians | 4 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.camp.drownedpirates | 3 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.camp.egyptians | 4 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.camp.norsemen | 4 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.camp.pirates | 4 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.raider.amazons | 3 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.raider.barbarians | 4 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.raider.drownedpirates | 3 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.raider.egyptians | 4 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.raider.norsemen | 4 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.raider.pirates | 4 | MC19 |
| minecolonies | com.minecolonies.core.entity.mobs.registry | 1 | MC19 |
| minecolonies | com.minecolonies.core.entity.other | 7 | MC20 |
| minecolonies | com.minecolonies.core.entity.other.cavalry | 1 | MC20 |
| minecolonies | com.minecolonies.core.entity.pathfinding | 8 | MC18 |
| minecolonies | com.minecolonies.core.entity.pathfinding.navigation | 5 | MC18 |
| minecolonies | com.minecolonies.core.entity.pathfinding.pathjobs | 17 | MC18 |
| minecolonies | com.minecolonies.core.entity.pathfinding.pathresults | 3 | MC18 |
| minecolonies | com.minecolonies.core.entity.pathfinding.proxy | 3 | MC18 |
| minecolonies | com.minecolonies.core.entity.pathfinding.registry | 1 | MC18 |
| minecolonies | com.minecolonies.core.entity.pathfinding.world | 2 | MC18 |
| minecolonies | com.minecolonies.core.entity.visitor | 2 | MC16 |
| minecolonies | com.minecolonies.core.event | 11 | MC27 |
| minecolonies | com.minecolonies.core.event.capabilityproviders | 3 | MC27 |
| minecolonies | com.minecolonies.core.generation | 9 | MC32 |
| minecolonies | com.minecolonies.core.generation.defaults | 19 | MC32 |
| minecolonies | com.minecolonies.core.generation.defaults.workers | 21 | MC32 |
| minecolonies | com.minecolonies.core.items | 52 | MC4 |
| minecolonies | com.minecolonies.core.loot | 1 | MC1 |
| minecolonies | com.minecolonies.core.network | 2 | MC24 |
| minecolonies | com.minecolonies.core.network.messages | 1 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.client | 25 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.client.colony | 17 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server | 20 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony | 18 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building | 21 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building.builder | 1 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building.enchanter | 1 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building.fields | 5 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building.guard | 1 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building.home | 1 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building.miner | 2 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building.postbox | 1 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building.university | 1 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building.warehouse | 2 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.building.worker | 5 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.server.colony.citizen | 5 | MC24 |
| minecolonies | com.minecolonies.core.network.messages.splitting | 1 | MC24 |
| minecolonies | com.minecolonies.core.placementhandlers | 21 | MC31 |
| minecolonies | com.minecolonies.core.placementhandlers.main | 2 | MC31 |
| minecolonies | com.minecolonies.core.quests | 4 | MC15 |
| minecolonies | com.minecolonies.core.quests.objectives | 12 | MC15 |
| minecolonies | com.minecolonies.core.quests.rewards | 8 | MC15 |
| minecolonies | com.minecolonies.core.quests.sideeffects | 3 | MC15 |
| minecolonies | com.minecolonies.core.quests.triggers | 8 | MC15 |
| minecolonies | com.minecolonies.core.recipes | 4 | MC13 |
| minecolonies | com.minecolonies.core.research | 11 | MC14 |
| minecolonies | com.minecolonies.core.structures | 2 | MC31 |
| minecolonies | com.minecolonies.core.tileentities | 14 | MC3 |
| minecolonies | com.minecolonies.core.util | 22 | MC35 |
| minecolonies | com.minecolonies.core.util.citizenutils | 1 | MC35 |
