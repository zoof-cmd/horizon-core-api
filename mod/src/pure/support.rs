//! The support matrix: every public call that does less than its Fabric or NeoForge namesake.
//!
//! Horizon Core API always offers the full call. Where the pinned Horizon cannot do what it means yet,
//! the call exists and does what `behaviour` says; a row here says so, so that missing behaviour is
//! never silent. Add the row in the same change that adds the call. When Horizon gains what
//! `unblocked_by` names, only the library changes and the row goes.

/// How far a call is from its namesake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    /// Works, with a difference from the namesake that `behaviour` describes.
    Partial,
    /// Callable but does nothing (or returns the documented default): Horizon has nothing to hook yet.
    Stub,
}

/// One row of the matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportEntry {
    /// The call, `layer::Type::MEMBER` (layer `fabric` or `forge`).
    pub api: &'static str,
    pub support: Support,
    /// What the call does now.
    pub behaviour: &'static str,
    /// What change in Horizon (a hook in zoof-cmd/horizon, or a mixin here) completes it.
    pub unblocked_by: &'static str,
}

/// Every call that is not complete.
pub const SUPPORT: &[SupportEntry] = &[
    SupportEntry {
        api: "forge::LivingKnockBackEvent", support: Support::Partial,
        behaviour: "SDK knockback callback runs before resistance and supports cancellation and mutable strength and ratios. Source and held items describe the current push, not necessarily Java's last damage source. Runtime parity is unverified.",
        unblocked_by: "Java-equivalent damage-source context and in-game parity verification.",
    },
    SupportEntry {
        api: "forge::BabyEntitySpawnEvent", support: Support::Partial,
        behaviour: "Animal breeding on the server, before construction: parent IDs, responsible player UUID and child type only. Cancellation prevents offspring and rewards after parents enter cooldown. Child entity and replacement are unavailable; turtles, frogs, sniffers and armadillos are excluded.",
        unblocked_by: "An unspawned child handle and replacement operation, plus equivalent missing breeding paths.",
    },
    SupportEntry {
        api: "fabric::BlockEntityRendererFactories / forge::EntityRenderersEvent::RegisterRenderers::register_block_entity_renderer",
        support: Support::Partial,
        behaviour: "Both names delegate to the existing block-entity Part registration using the consumer's registrar during Hooks::register; Fabric's factory context is an empty marker, and SDK client renderer events have no registrar.",
        unblocked_by: "SDK client-phase block-entity renderer registration and Java renderer-provider context.",
    },
    SupportEntry {
        api: "geckolib::GeoBlockEntity", support: Support::Partial,
        behaviour: "Cache eviction on client chunk unload, clock rewind and idle expiry. A quick replacement at the same position may reuse animation state.",
        unblocked_by: "Per-copy removal hook covering client replacements and world teardown.",
    },
    SupportEntry {
        api: "entity_types::register_tick / hurt_server", support: Support::Partial,
        behaviour: "General types tick on the server after common bookkeeping. Damage submission only.",
        unblocked_by: "Client tick, baseTick and per-type damage callbacks.",
    },
    SupportEntry {
        api: "projectiles::ProjectileBehavior", support: Support::Partial,
        behaviour: "Server pre-impact event for a matching type, with SDK cancellation.",
        unblocked_by: "Per-type projectile methods with full hit lifecycle.",
    },
    SupportEntry {
        api: "entity_data::SynchedEntityData / entity_nbt::AdditionalSaveData", support: Support::Partial,
        behaviour: "Saved attachments, class-local IDs, tracking Horizon clients, server write callback only. Codec owns just its compound.",
        unblocked_by: "Custom entity metadata slots, client sync notification and root entity save/load hooks.",
    },
    SupportEntry {
        api: "forge::TagsUpdatedEvent / PlayerEvent::StartTracking / StopTracking / fabric::EntityTrackingEvents", support: Support::Partial,
        behaviour: "SDK tags_updated and player tracking hooks; tracking reports snapshots that may already be stale, and tag updates run in reload phase.",
        unblocked_by: "Full live Java entity and registry contexts.",
    },
    SupportEntry {
        api: "forge::LivingEntityUseItemEvent / ItemStackedOnOtherEvent", support: Support::Partial,
        behaviour: "Dispatches SDK use-item phases and pickup-click stack hook. Mob use events only fire through SDK start_using_item; client predictions and Tick cancellation follow SDK semantics.",
        unblocked_by: "Equivalent hooks for every engine mob use path and full Java event contexts.",
    },
    SupportEntry {
        api: "fabric::DynamicRegistries", support: Support::Partial,
        behaviour: "Declares SDK datapack schemas through the consumer registrar; synced registries require the mod on clients.",
        unblocked_by: "SDK support for arbitrary Java-compatible codecs and registry semantics.",
    },
    SupportEntry {
        api: "fabric::AttachmentRegistry", support: Support::Partial,
        behaviour: "Builds SDK attachments with a static id, initializer, optional persistent codec, copy-on-death flag and tracking-client sync. Access uses SDK descriptors and explicit host/holder.",
        unblocked_by: "SDK distinct network codecs, recipient predicates and entity attachment presence API.",
    },
    SupportEntry {
        api: "fabric::HudElementRegistry", support: Support::Partial,
        behaviour: "Queues before/after/first/last SDK HUD layers under Core API's registration context; SDK ownership validation can reject consumer-namespaced ids. Replacement and removal cancel the original at pre-draw; its ordering slot remains and replacements receive the pre-draw context.",
        unblocked_by: "Consumer-owned registration delegation and native registry-level replacement/removal with Java callback and lifecycle semantics.",
    },
    SupportEntry {
        api: "curios::CuriosApi / trinkets::TrinketsApi", support: Support::Partial,
        behaviour: "Server layouts, tracked attachments, single items, tag/all validators. Death relies on living_drops. No UI or cosmetic slots.",
        unblocked_by: "mod-inventory-slots and full predicate and death lifecycle support.",
    },
    SupportEntry {
        api: "forge::ModConfig::register", support: Support::Partial,
        behaviour: "Owner registers in register_configs. STARTUP loads with COMMON. SERVER reads an existing world override or global fallback; sync at play join and reload (256 KiB per mod). Corrections are in memory.",
        unblocked_by: "Early SDK config phase, scoped world config writes and pre-play config delivery.",
    },
    SupportEntry {
        api: "fabric::CommandRegistrationCallback / forge::RegisterCommandsEvent", support: Support::Partial,
        behaviour: "Flat usages; selectors deliver resolved IDs. Custom argument types own suggestions. Built-in integer bounds are checked only at execution.",
        unblocked_by: "command/types.rs::Command needs nested nodes, parser bounds and per-node predicates and suggestions.",
    },
    SupportEntry {
        api: "fabric::ServerMessageEvents / ClientReceiveMessageEvents / ClientSendMessageEvents", support: Support::Partial,
        behaviour: "Receive CHAT and GAME route non-system and system messages separately; GAME can cancel or modify text. The SDK hooks are pre-delivery, so notifications do not confirm delivery; outgoing commands are not covered. Disguised messages are routed as chat.",
        unblocked_by: "SDK hooks for matching post-delivery and outgoing command phases, and distinct disguised-message routing.",
    },
    SupportEntry {
        api: "forge::ProjectileImpactEvent", support: Support::Partial,
        behaviour: "Server-only SDK impact families; water is not an impact and bobbers and rockets differ in the precise effect cancelled. The SDK listener gate is enabled only while this bus has a listener.",
        unblocked_by: "Additional projectile-family and client impact phases in the SDK.",
    },
    SupportEntry {
        api: "fabric::EntitySleepEvents::{ALLOW_SLEEPING,STOP_SLEEPING} / forge::CanPlayerSleepEvent", support: Support::Partial,
        behaviour: "Server players only. Sleep checks run after vanilla finds a problem; a denial uses other_problem. Wake notification precedes clearing sleep state. Fabric callbacks run before the NeoForge bus.",
        unblocked_by: "hooks/player_bed_enter.rs runs before success. Add a post-start hook at LivingEntity.startSleeping; can_continue_sleeping is a separate tick check.",
    },
    SupportEntry {
        api: "fabric::ServerEntityEvents::EQUIPMENT_CHANGE / forge::LivingEquipmentChangeEvent", support: Support::Partial,
        behaviour: "Server slot changes for mobs, armor stands and connected players. Excludes the integrated host and player body/saddle.",
        unblocked_by: "Extend hooks/living_equipment_change.rs to the integrated player and all applicable slots. on_equip lacks the previous stack.",
    },
    SupportEntry {
        api: "forge::BlockEvent::{EntityPlaceEvent,FarmlandTrampleEvent}", support: Support::Partial,
        behaviour: "Server-side only. Placement includes the multi-block descriptor; trampling receives a loop context and numeric block state, not a writable world.",
        unblocked_by: "Client phases and a synchronous writable host for the landing phase.",
    },
    SupportEntry {
        api: "forge::ExplosionEvent::{Start,Detonate}", support: Support::Partial,
        behaviour: "Server only. Detonate exposes mutable block and entity lists but entity processing uses separate passes, so list order is not global damage order.",
        unblocked_by: "Client explosion notification and a unified ordered entity pass.",
    },
    SupportEntry {
        api: "forge::PlayerXpEvent::{XpChange,LevelChange}", support: Support::Partial,
        behaviour: "Server-side SDK XP change hooks expose UUID and name rather than the Java player object; the SDK additionally permits cancellation.",
        unblocked_by: "Client-side XP event phases and complete player context.",
    },
    SupportEntry {
        api: "forge::MobEffectEvent::{Added,Remove,Expired}", support: Support::Partial,
        behaviour: "Server-side; Added uses the SDK detail hook for vanilla and content effects on a changed effect, resolving its name to a key; entity ID may be absent and an unresolved key is skipped. Expired has a read-only host.",
        unblocked_by: "SDK detail hook with a resolved key and a living handle for every holder; richer expiration host.",
    },
    SupportEntry {
        api: "forge::CriticalHitEvent", support: Support::Partial,
        behaviour: "Server melee hits on living target kinds that deal damage; the SDK does not expose the target handle in this hook.",
        unblocked_by: "Critical-hit target and attacker handles in the SDK.",
    },
    SupportEntry {
        api: "forge::LivingEvent::LivingJumpEvent / forge::LivingFallEvent / forge::LivingHealEvent", support: Support::Partial,
        behaviour: "The SDK supplies a loop context and entity ID, not a writable world host or Java entity object; callbacks run inside the tick.",
        unblocked_by: "A safe synchronous world host and richer entity handles at these phases.",
    },
    SupportEntry {
        api: "fabric::ServerWorldEvents::{LOAD,UNLOAD} / forge::LevelEvent::{Load,Unload}", support: Support::Partial,
        behaviour: "Server levels only; callbacks receive a dimension key and server host, not a Java level object. Fabric listeners run before the NeoForge bus.",
        unblocked_by: "SDK client level event adapters for NeoForge and richer level context.",
    },
    SupportEntry {
        api: "fabric::ServerPlayerEvents::COPY_FROM / forge::PlayerEvent::Clone", support: Support::Partial,
        behaviour: "Server only, before placement; the old player is a hook-scoped snapshot, and the replacement is represented by UUID, not a live player object. Fabric callbacks run before the NeoForge bus.",
        unblocked_by: "SDK live old/new player handles during clone.",
    },
    SupportEntry {
        api: "fabric::ServerEntityEvents::{ENTITY_LOAD,ENTITY_UNLOAD} / forge::EntityJoinLevelEvent,EntityLeaveLevelEvent", support: Support::Partial,
        behaviour: "Server-side only. SDK omits unsimulated displays, markers and interactions; some joins and removals are deferred to tick phases or transaction commit. ENTITY_LOAD runs after this library's join bus, but before other mods may veto the SDK join, so it is not a guaranteed successful load.",
        unblocked_by: "Complete server entity coverage and a post-commit successful join notification.",
    },
    SupportEntry {
        api: "fabric::ServerPlayerEvents::AFTER_RESPAWN / forge::PlayerEvent::PlayerRespawnEvent", support: Support::Partial,
        behaviour: "The SDK reports death respawns only, not End-exit replacement; the callback has UUID and name, not the old player or alive flag.",
        unblocked_by: "Completed End-exit replacement hook and old/new player context.",
    },
    SupportEntry {
        api: "fabric::ServerLivingEntityEvents::{ALLOW_DEATH,AFTER_DEATH} / forge::LivingDeathEvent", support: Support::Partial,
        behaviour: "Server mobs and players only; the ender dragon is not reported. AFTER_DEATH exposes a damage type and attacker rather than the complete damage source. Fabric vetoes run before the NeoForge bus; cancellation does not restore health.",
        unblocked_by: "Dragon death phases and complete post-death damage source in the SDK.",
    },
    SupportEntry {
        api: "geckolib::GeoEntityRenderer / AnimatableInstanceCache", support: Support::Partial,
        behaviour: "SDK-supported entity types only. Predicates, triggers and event handlers advance on render submissions. Cache cleanup uses age and inactivity unless the caller removes IDs or clears the world.",
        unblocked_by: "Client entity removal and world-change notifications, plus rendering support for native-owned types.",
    },
    SupportEntry {
        api: "fabric::EntityRendererRegistry / EntityModelLayerRegistry / LivingEntityFeatureRendererRegistrationCallback", support: Support::Partial,
        behaviour: "Renderer factories take no Java provider context; SDK renderers cover only supported entity families, model ids reject vanilla and duplicates, and entity layers run after vanilla layers on supported living targets only. Layers are rebuilt on each resource reload; no Java renderer object is exposed.",
        unblocked_by: "SDK support for additional entity families, renderer objects and Java registration semantics.",
    },
    SupportEntry {
        api: "forge::event::client::EntityRenderersEvent", support: Support::Partial,
        behaviour: "Posted on the library-wide ModBus after Fabric callbacks, not on per-mod Java buses. SDK registration contexts and registries replace Java objects; AddLayers runs again on each reload and only supports certain living targets.",
        unblocked_by: "SDK renderer context and additional entity render routes; per-mod bus ownership.",
    },
    SupportEntry {
        api: "world::Level::{play_sound,get_entities,send_particles,set_block}", support: Support::Partial,
        behaviour: "Server only. No excluded sound listener; limited entity walk; particle success rather than recipient count; unsupported flags rejected.",
        unblocked_by: "Host audience controls, full spatial queries, recipient counts and additional block flags.",
    },
    SupportEntry {
        api: "world::Player::{get_inventory,add_item,drop,give_experience_points}", support: Support::Partial,
        behaviour: "Server inventory snapshots support slot reads, count and slot removal; give drops overflow; toss returns a refused stack, not an entity. Point grants are unsigned and use orb-style Mending; levels support signed deltas.",
        unblocked_by: "Live inventory insertion with remainder, toss entity handle and signed direct XP point delta.",
    },
    SupportEntry {
        api: "world::ItemStackExt::{has,hurt_and_break}", support: Support::Partial,
        behaviour: "Checks decodable typed data; durability applies only to a live equipped slot.",
        unblocked_by: "Resolved component presence and detached stack durability processing.",
    },
    SupportEntry {
        api: "fabric::LocalInventoryStorage", support: Support::Partial,
        behaviour: "Local slots support simulation but do not join SDK transactions. Use transfer::HandlerStorage for journalled world storage.",
        unblocked_by: "An adapter that journals arbitrary local slot mutations in the host transaction.",
    },
    SupportEntry {
        api: "forge::MenuScreens / fabric::HandledScreens", support: Support::Partial,
        behaviour: "Registers SDK slot layouts. Block-owned layouts use register_block on both sides, not a client-only screen class.",
        unblocked_by: "A client-only screen factory independent of server slot visibility.",
    },
    SupportEntry {
        api: "forge::AbstractContainerMenu", support: Support::Partial,
        behaviour: "Chest-style quick move is explicit, one pass per call. CLICKED covers standalone mod clicks only. Slot counts come from content JSON; integer data broadcasts require a mod block entity.",
        unblocked_by: "General pre-click routing and data slots on standalone windows.",
    },
    SupportEntry {
        api: "forge::DeferredRegister", support: Support::Partial,
        behaviour: "Typed registry::DeferredRegister binds submitted declarations in owner-forwarded hooks. SDK content admission can still fail later.",
        unblocked_by: "SDK post-admission registry handles and owner-aware event forwarding.",
    },
    SupportEntry {
        api: "registry::Registries / fabric::Registry",
        support: Support::Partial,
        behaviour: "Menu, sound, particle, mob effect, potion, creative tab and attachment references expose keys only. Fabric registration uses an owner batch. Generated block items share the block id.",
        unblocked_by: "SDK code declaration and resolution phases for each registry; attachments currently use descriptors.",
    },
    SupportEntry {
        api: "fabric::TillableBlockRegistry", support: Support::Partial,
        behaviour: "A scoped tool_modified_state Part uses the caller's predicate and a fixed destination state. The predicate must be side-effect-free and handle simulated calls; Java till actions and extra drops are not provided. SDK Part ordering applies.",
        unblocked_by: "A tool transformation API exposing Fabric's complete predicate and action contract.",
    },
    SupportEntry {
        api: "fabric::StrippableBlockRegistry", support: Support::Partial,
        behaviour: "A scoped tool_modified_state Part, registered through the consumer's registrar; preserves axis when present. Other state properties and Fabric's mutable global registry semantics are not reproduced. SDK Part ordering applies.",
        unblocked_by: "A state-property-copying global transformer registry with explicit ordering.",
    },
    SupportEntry {
        api: "fabric::FlammableBlockRegistry", support: Support::Partial,
        behaviour: "Requires the consumer's registrar; attaches a fire_odds block Part, subject to SDK Part ordering and conflicts. Server only; waterlogged blocks are not queried, and the SDK clamps odds.",
        unblocked_by: "An SDK global fire registry with Fabric's replacement semantics.",
    },
    SupportEntry {
        api: "fabric::CompostingChanceRegistry", support: Support::Partial,
        behaviour: "Item ids only; writes a compostable layers provider at item-default load. Registration is not reloadable and tags are not supported; finite chances from 0 to 1 only. Provider behavior has not been game-verified.",
        unblocked_by: "SDK tag-aware reloadable compost registry and in-game parity tests.",
    },
    SupportEntry {
        api: "fabric::FuelRegistry", support: Support::Partial,
        behaviour: "Item ids only; adds minecraft:cooking_fuel to item defaults during the owning load. Register before defaults load; late changes and tags are not applied. Speed multiplier is 1.",
        unblocked_by: "SDK tag-aware fuel registration and an explicit reloadable fuel registry.",
    },
    SupportEntry {
        api: "fabric::BiomeModifications / forge::BiomeModifier", support: Support::Partial,
        behaviour: "SDK declarative biome operations on named biomes and tags, registered through the consumer's registrar or JSON; no arbitrary Java selectors or custom modifier implementations.",
        unblocked_by: "SDK extensible biome modifier callbacks and selector context.",
    },
    SupportEntry {
        api: "fabric::FabricDefaultAttributeRegistry / forge::EntityAttributeCreationEvent / forge::EntityAttributeModificationEvent", support: Support::Partial,
        behaviour: "Helpers require the consumer's own registrar during registration; no posted Java event. Creation starts from a required vanilla template; modifications affect defaults, not live entities.",
        unblocked_by: "SDK-owned per-mod attribute event phases and arbitrary initial attribute sets.",
    },
    SupportEntry {
        api: "fabric::LootTableEvents::{REPLACE,MODIFY} / forge::event::LootTableLoadEvent", support: Support::Partial,
        behaviour: "Callbacks mutate server-side loot-table JSON at load or reload; replacement listeners return true to claim a table, false discards their edits. Fabric replacements run before modifiers, then NeoForge listeners. Java source metadata and registries are not provided.",
        unblocked_by: "SDK data-load context exposing Java-equivalent source metadata and registries.",
    },
    SupportEntry {
        api: "fabric::ItemGroupEvents::modify_entries_event", support: Support::Partial,
        behaviour: "Client-side append-only additions; cannot inspect, remove or position relative to existing entries, control visibility or run for search/inventory tabs. Fabric listeners run in registration order.",
        unblocked_by: "A creative tab build hook exposing the mutable complete entries and visibility/ordering controls.",
    },
    SupportEntry {
        api: "forge::event::BuildCreativeModeTabContentsEvent", support: Support::Partial,
        behaviour: "Client-side append-only additions after Fabric callbacks; existing entries, insertion positions and per-entry visibility are unavailable.",
        unblocked_by: "A creative tab build hook exposing mutable complete entries and visibility/ordering controls.",
    },
    SupportEntry {
        api: "forge::DataMapType", support: Support::Partial,
        behaviour: "SDK data maps are server-side only, with no automatic client sync or Java codec parity; mod map types are collected on every server data load.",
        unblocked_by: "SDK client synchronization and broader codec support.",
    },
    SupportEntry {
        api: "forge::event::screen::ScreenEvent input Post", support: Support::Partial,
        behaviour: "Post keys and characters run only when the screen did not handle them; mouse posts lack handled/double-click flags and do not fire when input closes the screen. Cancellable key post can suppress subsequent gameplay handling.",
        unblocked_by: "SDK screen input post phases with complete handled, double-click and original-screen context.",
    },
    SupportEntry {
        api: "forge::event::screen::ScreenEvent::{Opening,Render}", support: Support::Partial,
        behaviour: "Opening can cancel but cannot redirect to the listener's screen: the SDK attributes replacements to Core API. Render uses SDK screen snapshots and draw context; pre cancels stock rendering but post still runs.",
        unblocked_by: "SDK support for delegating replacement ownership to a consuming mod and fuller screen-instance context.",
    },
    SupportEntry {
        api: "fabric::WorldRenderEvents::BLOCK_OUTLINE", support: Support::Partial,
        behaviour: "SDK block_highlight runs only after eligibility, HUD and game-mode checks and can suppress the default outline; it does not supply Fabric's rendering context for replacement drawing.",
        unblocked_by: "A matching block-outline draw phase and full Fabric rendering context in the SDK.",
    },
    SupportEntry {
        api: "forge::render::{RenderPlayerEvent,RenderHandEvent}", support: Support::Partial,
        behaviour: "Player callbacks use SDK render snapshots and draw context. Hand exposes the hand, pose fields and draw context, not the full SDK or NeoForge player/item render state. The hand draw pose stack differs from the default-hand pose.",
        unblocked_by: "Full first-person hand/player context and matching pose-stack semantics in the SDK and adapter.",
    },
    SupportEntry {
        api: "forge::viewport::ViewportEvent::{CameraPose,CameraRoll,ComputeFogColor} / forge::viewport::ComputeFovModifierEvent", support: Support::Partial,
        behaviour: "Camera yaw/pitch and roll are separate SDK phases rather than one NeoForge event; fog changes RGB only, and FOV modifiers outside 0.01..=10 are rejected by the SDK. Camera changes do not move the hand or player aim.",
        unblocked_by: "A unified camera-angles hook and full NeoForge viewport context in the SDK.",
    },
    SupportEntry {
        api: "fabric::ClientLifecycleEvents::CLIENT_STARTED / fabric::ClientPlayConnectionEvents", support: Support::Partial,
        behaviour: "Started uses client_setup after resources apply; join/logout use SDK player login/logout and provide host plus SDK events rather than Java handler/sender. Logout player identity may be absent.",
        unblocked_by: "Full Fabric client lifecycle and networking context in the SDK.",
    },
    SupportEntry {
        api: "fabric::ColorProviderRegistry::BLOCK / forge::RegisterColorHandlersEvent::BlockTintSources", support: Support::Partial,
        behaviour: "Registers per-block SDK tint layers, not Java's block color callback API. SDK queries a world source on mesher threads with no Host; Core API's registration context is supplied.",
        unblocked_by: "A Java-compatible color provider context and per-consumer registration context.",
    },
    SupportEntry {
        api: "fabric::ParticleFactoryRegistry / forge::RegisterParticleProvidersEvent", support: Support::Partial,
        behaviour: "Registers SDK tick providers on the Core API registration context, not Java particle factories. Particles use declarative sprite/spawn data, and providers have no world host.",
        unblocked_by: "SDK support for Java-style particle construction and per-consumer registration context.",
    },
    SupportEntry {
        api: "fabric::WorldRenderEvents::LAST", support: Support::Partial,
        behaviour: "Runs while the world view is extracted, not at draw time; submitted geometry is drawn at AfterLevel before the hand and obeys shared SDK geometry limits.",
        unblocked_by: "A matching draw-time world render callback with Fabric's render context.",
    },
    SupportEntry {
        api: "fabric::HandledScreens::register / forge::RegisterMenuScreensEvent", support: Support::Partial,
        behaviour: "Registers an SDK MenuPart for the consumer's content-owned, blockless menu layout, not a Java Screen factory. Every container slot must be laid out. Block-owned menus use their block screen hooks.",
        unblocked_by: "A broader screen factory and block-owned menu screen registration boundary in the SDK.",
    },
    SupportEntry {
        api: "fabric::ScreenKeyboardEvents / fabric::ScreenMouseEvents", support: Support::Partial,
        behaviour: "Global SDK callbacks, not per-screen events; SDK excludes some loading screens, dialogs and prompts. Pre callbacks return Flow rather than boolean. Mouse post lacks handled/double-click data and is skipped when input closes the screen. Fabric callbacks run before the NeoForge bus.",
        unblocked_by: "Screen-instance handles and equivalent input coverage in the SDK.",
    },
    SupportEntry {
        api: "fabric::ScreenEvents::{AFTER_INIT,REMOVE,AFTER_RENDER}", support: Support::Partial,
        behaviour: "Global observations filtered by SDK screen id, not per-screen-instance events. Init observes opening or rectangle changes at most once per frame; remove is the pre-replacement closing phase.",
        unblocked_by: "Stable screen-instance handles and exact init and removal phases in the SDK.",
    },
    SupportEntry {
        api: "fabric::KeyBindingHelper::register_key_binding", support: Support::Partial,
        behaviour: "The consumer supplies its own registrar and mod id; is_down/is_pressed and consume_click/was_pressed use the owner-bound SDK mapping. The host queues clicks only without a screen and clears them on screen opening. Repeat presses count.",
        unblocked_by: "Registration under the consuming mod's own identity without an explicit registrar and Java-equivalent GUI click semantics.",
    },
    SupportEntry {
        api: "fabric::ClientModInitializer / fabric::DedicatedServerModInitializer / forge::FMLCommonSetupEvent / forge::FMLClientSetupEvent / forge::FMLDedicatedServerSetupEvent / forge::FMLLoadCompleteEvent", support: Support::Partial,
        behaviour: "Serial phases at client_setup after initial resource loading (later than NeoForge), or dedicated server_about_to_start. Work drains on the hook thread.",
        unblocked_by: "Separate SDK loader phases before resource loading.",
    },
    SupportEntry {
        api: "cca::ComponentKey / cca::RespawnCopyStrategy", support: Support::Partial,
        behaviour: "Server player snapshots, zero-argument factories, full tracking sync by opt-in. INVENTORY falls back to LOSSLESS_ONLY.",
        unblocked_by: "SDK player clone inventory retention decision.",
    },
    SupportEntry {
        api: "transfer::simulate_insert / transfer::move_exact", support: Support::Partial,
        behaviour: "Transactions require supplied handlers. RegisterCapabilitiesEvent is unavailable for block entity, entity and item providers.",
        unblocked_by: "SDK registration and engine lookup hooks for item, fluid and energy providers.",
    },
    SupportEntry {
        api: "fabric::FabricLoader::is_mod_loaded / forge::ModList::is_loaded", support: Support::Stub,
        behaviour: "Always false. Host::on is a user preference, not evidence that a mod is installed.",
        unblocked_by: "A public installed-mod query from the SDK.",
    },
    SupportEntry {
        api: "fabric::FabricLoader::is_development_environment", support: Support::Stub,
        behaviour: "Always false: the SDK does not expose a development-environment flag.",
        unblocked_by: "An SDK development-environment flag.",
    },
    SupportEntry {
        api: "fabric::FabricLoader::get_config_dir / forge::FMLPaths::CONFIGDIR", support: Support::Partial,
        behaviour: "World phase only: instance_dir/config without relocation detection.",
        unblocked_by: "SDK config path available during registration.",
    },
    SupportEntry {
        api: "fabric::FabricLoader::get_game_dir / fabric::FabricLoader::get_environment_type / forge::FMLEnvironment::dist", support: Support::Partial,
        behaviour: "Requires an explicit Horizon host; instance_dir is only accessible in the World phase.",
        unblocked_by: "An appropriate process-wide SDK metadata API.",
    },
    SupportEntry {
        api: "content_effects::{ENCHANT_EFFECT,CONSUME_EFFECT}", support: Support::Partial,
        behaviour: "Runtime dispatch only, not component-type registration. Enchantments dispatch only custom post_attack attacker-to-victim entries for player weapons hitting mobs, excluding all_of. Consume effects dispatch for acting players.",
        unblocked_by: "SDK custom enchantment component registration and dispatch for all component contexts; consumable dispatch for other living holders.",
    },
    SupportEntry {
        api: "mob_effect::{SHOULD_APPLY_EFFECT_TICK_THIS_TICK,APPLY_EFFECT_TICK,ON_EFFECT_STARTED}", support: Support::Partial,
        behaviour: "Hooks cover content-mod effects, not arbitrary vanilla effects. Tick host is read-only; writes are queued through EffectTickChange. Registered MobEffect modifiers are reconciled on effect events and entity load at level tick end, not synchronously; instant effects remain unsupported.",
        unblocked_by: "SDK instant effects and richer ticking access.",
    },
    SupportEntry {
        api: "brewing::BrewingRecipeRegistry / fabric::FabricBrewingRecipeRegistryBuilder / forge::RegisterBrewingRecipesEvent", support: Support::Partial,
        behaviour: "Fixed potion mixes become data-pack recipes on server load and reload. Three bottle kinds are preserved, but custom input components are not; engine recipe-ID order and world-pack overrides apply. No dynamic predicates or outputs.",
        unblocked_by: "SDK brewing recipe callbacks with dynamic inputs, outputs and Java ordering.",
    },
    SupportEntry {
        api: "fabric::FabricParticleTypes::simple", support: Support::Partial,
        behaviour: "Accepts an SDK ParticleKey and returns simple particle options; it requests or registers no type. Custom keys require a matching resource-backed provider.",
        unblocked_by: "SDK server particle-type registry insertion with simple-type metadata.",
    },
    SupportEntry {
        api: "fabric::SoundEvent / forge::SoundEvent", support: Support::Partial,
        behaviour: "The descriptor names a variable-range sound; it does not register a Java sound registry entry. Playback queues a server level broadcast; actual audio requires client resources.",
        unblocked_by: "SDK sound registry declaration phase and registry-backed handles.",
    },
    SupportEntry {
        api: "fabric::BuiltinItemRendererRegistry / IClientItemExtensions::get_custom_renderer", support: Support::Partial,
        behaviour: "Special model type registration and resource model extraction, no arbitrary item draw context.",
        unblocked_by: "Per-item renderer selection and client submission hook with pose and buffers.",
    },
    SupportEntry {
        api: "forge::EntityRenderersEvent::RegisterRenderers", support: Support::Partial,
        behaviour: "Native registration adapter with lazy provider. Combined pose/draw context; no overlay.",
        unblocked_by: "Dedicated client registration event and overlay input on block_entity_submit.",
    },
    SupportEntry {
        api: "forge::PlayerInteractEvent::EntityInteractSpecific / fabric::AttackEntityCallback", support: Support::Partial,
        behaviour: "Server claim/cancel only; no client prediction or custom swing result.",
        unblocked_by: "Both-side interaction hooks with a result channel.",
    },
    SupportEntry {
        api: "block_entity::BlockEntity", support: Support::Partial,
        behaviour: "Tick-scoped saved NBT, not a persistent Java object. Client updates use projected tags.",
        unblocked_by: "Independent native serialization callbacks and custom update packets.",
    },
    SupportEntry {
        api: "forge::NetworkRegistry / SimpleChannel", support: Support::Partial,
        behaviour: "Required bidirectional play declaration with exact SDK version. Discriminator dispatch on the main thread; version predicates validate locally.",
        unblocked_by: "Negotiation hooks for custom remote version predicates.",
    },
    SupportEntry {
        api: "network::ItemStackCodecs / ByteBufCodecs::COMPOUND_TAG", support: Support::Partial,
        behaviour: "Explicit Host for named item NBT, no provenance. Network NBT limited to 2 MiB (trusted 8 MiB), subject to smaller frame limits.",
        unblocked_by: "Registry-aware vanilla item and component wire codecs.",
    },
    SupportEntry {
        api: "fabric::ServerPlayNetworking::send / ClientPlayNetworking::send / forge::PacketDistributor", support: Support::Partial,
        behaviour: "Requires SDK typed direction tokens and hosts. Returns explicit queue or per-recipient errors; this is not remote delivery confirmation or Java payload registration.",
        unblocked_by: "Remote delivery acknowledgements from the SDK.",
    },
    SupportEntry {
        api: "fabric::PayloadTypeRegistry / register_global_receiver", support: Support::Partial,
        behaviour: "Separate type and receiver registration until install; each direction requires a handler. Late registration returns an error.",
        unblocked_by: "Runtime handler replacement after SDK negotiation.",
    },
    SupportEntry {
        api: "network::{FriendlyByteBuf,StreamCodec,ByteBufCodecs}", support: Support::Partial,
        behaviour: "StreamCodec frames use typed SDK Vec<u8> payloads capped at 4096 bytes. Version inner layouts explicitly.",
        unblocked_by: "SDK negotiation of custom inner schemas.",
    },
    SupportEntry {
        api: "items::{Item,Properties}", support: Support::Partial,
        behaviour: "Item delegates use, use_on, inventory_tick, hurt_enemy, use_duration, use_animation, item_bar and tooltip through a scoped SDK Part. Inventory ticks are server-player-only; hurt_enemy observes landed hits on mobs only; use_duration has no user. Properties use SDK declarations rather than Java classes.",
        unblocked_by: "SDK scoped item completion, computed foil and mining behavior.",
    },
    SupportEntry {
        api: "entity_types::EntityType::builder / fabric::FabricEntityTypeBuilder", support: Support::Partial,
        behaviour: "Declares an SDK general entity in the consumer's registration hook, Misc category only; sized and summon policy supported. No Java factory, living mob category or implicit spawn egg.",
        unblocked_by: "SDK entity construction factories and non-Misc general entity categories.",
    },
    SupportEntry {
        api: "fabric::BiomeModifications::add_spawn / forge::RegisterSpawnPlacementsEvent", support: Support::Partial,
        behaviour: "Declarative SDK rules through the consumer's registrar, not Java selector/predicate callbacks or a posted event. Placement applies to owned types; biome spawn additions name biomes or tags.",
        unblocked_by: "SDK support for arbitrary registration-phase selectors and Java event semantics.",
    },
    SupportEntry {
        api: "recipes::{register_crafting,register_type,recipes_of_type}", support: Support::Partial,
        behaviour: "Custom crafting kinds use the SDK Wire codec and grid contract; custom non-crafting types are read-only and must be matched by the consumer. Reload replaces published recipes; no general Java RecipeManager or arbitrary recipe class parity.",
        unblocked_by: "SDK matching/assembly support for arbitrary registered recipe types and Java-equivalent context.",
    },
    SupportEntry {
        api: "screens::Screen / screens::ButtonBuilder / screens::EditBox", support: Support::Partial,
        behaviour: "SDK mod-screen shell only, opened in supported gameplay contexts. Init is observed at most once per frame; render is post-screen. WidgetActions can invoke button callbacks when the caller routes widget outcomes; screen state persists across openings.",
        unblocked_by: "Full screen lifecycle and automatic screen-owned widget registration, focus and input dispatch.",
    },
    SupportEntry {
        api: "screens::AbstractSliderButton", support: Support::Partial,
        behaviour: "Library-managed slider uses SDK drawing and explicit input routing; it is not integrated with Widgets focus, narration, callbacks or Java subclass update methods. Caller updates the displayed label and reacts to value changes.",
        unblocked_by: "SDK slider widget with Widgets focus/narration integration.",
    },
    SupportEntry {
        api: "fabric::ItemProperties / fabric::ColorProviderRegistry::register_item_source", support: Support::Partial,
        behaviour: "The SDK registers namespaced resource-defined range/select properties and item tint source types; model JSON must name the source. Evaluators are global and can still run on an id colliding with a separately registered mod. No legacy per-item predicate or direct Java item-color callback.",
        unblocked_by: "Legacy per-item predicate and Java-style direct item-color registration in the SDK.",
    },
    SupportEntry {
        api: "forge::RenderTooltipEvent::{GatherComponents,Pre}", support: Support::Partial,
        behaviour: "The SDK gathers text then images and draws all text before images, even if interleaved in elements. Pre receives an anchor before positioner offsets, not a final box position.",
        unblocked_by: "An SDK tooltip renderer preserving arbitrary text/image order and exposing final placement.",
    },
    SupportEntry {
        api: "fabric::ItemTooltipCallback / forge::ItemTooltipEvent / tooltips::register_image", support: Support::Partial,
        behaviour: "SDK item tooltip omits hidden tooltips and crossbow projectile sub-tooltips. Image components are item-attached Parts with measured dimensions, not arbitrary Java ClientTooltipComponent factories.",
        unblocked_by: "Full tooltip coverage and generic image-component factory registration in the SDK.",
    },
    SupportEntry {
        api: "fabric::HudRenderCallback / forge::RenderGuiLayerEvent", support: Support::Partial,
        behaviour: "HudRenderCallback uses gui_render_post after screens and even with F1; GUI layer post also fires after a cancelled layer, and SDK groups some vanilla layers. Registration callbacks run under Core API's context.",
        unblocked_by: "A matching post-HUD pre-screen callback and complete vanilla layer granularity in the SDK.",
    },
    SupportEntry {
        api: "gui::GuiGraphics", support: Support::Partial,
        behaviour: "draw_string accepts plain strings; styled components use separate methods and client-host measurement. Pose supports 2D translation only, with an eight-entry stack. Sprite drawing uses the GUI atlas. Tooltip draws text lines only; render_item omits count, available separately via render_item_decorations.",
        unblocked_by: "A shared GUI pose scale/rotation stack and image tooltip drawing in the SDK.",
    },
    SupportEntry {
        api: "damage::DamageSource", support: Support::Partial,
        behaviour: "Type ids resolve on hurt in the target level. No merged damage tag query.",
        unblocked_by: "SDK damage type tag access.",
    },
    SupportEntry {
        api: "progress::CriteriaTriggers / progress::PlayerProgress", support: Support::Partial,
        behaviour: "Mod trigger ids resolved when fired. JSON progress snapshot; no arbitrary criterion award.",
        unblocked_by: "SDK typed progress and direct criterion award.",
    },
    SupportEntry {
        api: "forge::SavedData / fabric::PersistentState", support: Support::Partial,
        behaviour: "Current level attachment; set_dirty writes a snapshot immediately, not a live Java object.",
        unblocked_by: "Live level state handles with deferred save callbacks.",
    },
    SupportEntry {
        api: "forge::FluidInteractionRegistry", support: Support::Partial,
        behaviour: "Explicit server checks of adjacent standalone liquid blocks, not automatic reactions during spread.",
        unblocked_by: "SDK contact hook with both fluid states before replacement and neighbor updates.",
    },
    SupportEntry {
        api: "fluids::FlowingFluid / forge::FluidType / fabric::FluidRenderHandlerRegistry", support: Support::Partial,
        behaviour: "WorldFluid sets spread and bucket options; player swimming and model sprites use hooks. Density, viscosity, temperature, light, drowning and tint are metadata. Replacement is a local predicate.",
        unblocked_by: "Writable fluid-type properties, replacement check and dynamic model tint in the SDK.",
    },
    SupportEntry {
        api: "mob_ai::TamableAnimal", support: Support::Partial,
        behaviour: "Persistent library owner UUID and sit order, with vanilla owner fallback. Taming also sets the SDK tame bit where supported, but not vanilla ownership or sit pose, collar rendering, attributes, advancement or taming particles.",
        unblocked_by: "SDK operation updating vanilla ownership, sitting pose and taming side effects.",
    },
    SupportEntry {
        api: "mob_ai::{PathfinderMob,Navigation,MoveControl,LookControl,JumpControl}", support: Support::Partial,
        behaviour: "Server-side SDK handles, not Java class instances. Unavailable/stale mobs are refused; navigation and control wishes may be replaced by the mob's own AI. Goal ticks use GoalContext rather than these live host calls.",
        unblocked_by: "By design: SDK mob handles and their scoped tick context.",
    },
    SupportEntry {
        api: "mob_ai::{Goal,GoalRegistrar,VanillaGoals}", support: Support::Partial,
        behaviour: "SDK goals attach through the consumer's EntityPart at mob construction; built-in GoalSpec is added through an existing MobRef, not GoalRegistrar. FollowOwnerGoal and SitWhenOrderedToGoal use library tame attachments; sitting stops navigation but does not set a pose. Follow teleport is deferred to level tick end and uses SDK random teleport, not vanilla's exact landing search. GoalContext uses a snapshot for other entities and read-only host. The pure selector is a standalone model, not the game's selector.",
        unblocked_by: "SDK construction-time GoalSpec insertion and richer synchronous entity access where needed.",
    },
    SupportEntry {
        api: "worldgen::ServerPlayer::teleport_to / change_dimension", support: Support::Partial,
        behaviour: "SDK acceptance only; player travel is deferred and cancellation can still return true.",
        unblocked_by: "A travel result tied to completion of the requested teleport.",
    },
    SupportEntry {
        api: "worldgen::StructureTemplateManager::place_in_world", support: Support::Partial,
        behaviour: "Replays transformed blocks and block entity data only; no template entities or processors. Failures can leave earlier writes.",
        unblocked_by: "SDK access to the engine's complete template placement operation.",
    },
    SupportEntry {
        api: "fabric::BiomeModifications::add_feature", support: Support::Partial,
        behaviour: "Registration takes a modifier ID and biome IDs/tags. No arbitrary Java biome predicate.",
        unblocked_by: "A biome modification callback over resolved biome entries before generation settings freeze.",
    },
    SupportEntry {
        api: "wood::sign_blocks", support: Support::Partial,
        behaviour: "Creates two SDK block declarations from oak sign templates; wood_type selects sign editor textures, and wall placement is linked. The caller registers blocks and supplies resources and tags; no Java WoodType registration, per-wood sound set or boat.",
        unblocked_by: "SDK wood and block-set registries with independent sounds and boat types.",
    },
    SupportEntry {
        api: "wood::wood_block / WoodType / BlockSetType / Boat.Type", support: Support::Partial,
        behaviour: "wood_block constructs SDK declarations using oak door, trapdoor, button or pressure-plate templates; it does not register a wood or block set, alter their type-specific sounds, or create boats. Not game-verified.",
        unblocked_by: "Engine-owned wood and block-set registries and block attachment semantics; boat type registration, entity behavior and client rendering.",
    },
    SupportEntry {
        api: "villagers::VillagerProfession / fabric::PointOfInterestHelper / forge::PoiTypes", support: Support::Partial,
        behaviour: "Profession registration uses the consumer's own SDK load-scoped registrar, with workstation selectors and work sound. PointOfInterestHelper constructs a workstation within a profession, not an independently registered POI. PoiTypes is an identity alias; vanilla POIs can be extended through the SDK separately.",
        unblocked_by: "SDK standalone POI registration with Java ticket/range semantics and cross-mod registration phases.",
    },
    SupportEntry {
        api: "resource_key::ResourceKey", support: Support::Partial,
        behaviour: "Typed, validated resource identities and conventional data paths only; a key neither registers nor resolves an engine entry. Empty and dot path segments are rejected conservatively.",
        unblocked_by: "Per-registry SDK lookup adapters and verified loaders.",
    },
    SupportEntry {
        api: "render_primitives::{MultiBufferSource,VertexConsumer,RenderType}", support: Support::Partial,
        behaviour: "Only untextured world-space line pairs with uniform endpoint colour are submitted; UV, normals, light, overlay, gradients and entity materials are rejected. Captured attributes do not imply the SDK can render them.",
        unblocked_by: "SDK general material and per-vertex rendering with overlay, normals and light.",
    },
    SupportEntry {
        api: "render_primitives::{PoseStack,LevelRenderer,ItemRenderer,BlockRenderDispatcher}", support: Support::Partial,
        behaviour: "PoseStack is independent pure math; DrawPoseStack mirrors operations to SDK draws and exposes matrices relative to the unknown initial SDK pose. Line boxes submit world-space untextured lines, not Java buffers. Item/block use the SDK's current draw pose and its narrower model/context API. Java light packing differs from SDK draw-light packing.",
        unblocked_by: "SDK general matrix/vertex buffer bridge, complete Java render state and material support.",
    },
    SupportEntry {
        api: "client_fx::SoundManager / SimpleSoundInstance / Music", support: Support::Partial,
        behaviour: "SoundPlay requests queue local playback through ClientHost and expose SDK SoundRef controls; music selection and layers use consumer SDK hooks. Tick-following and volume scheduling are consumer-managed, not Java SoundManager parity.",
        unblocked_by: "Tickable sound ownership and lifecycle hooks, full MusicManager controls and exact Java instance semantics.",
    },
    SupportEntry {
        api: "client_fx::ParticleFactoryRegistry / add_particle", support: Support::Partial,
        behaviour: "SDK providers tick shared code over ModParticle; sprite sets and spawn values are resource-defined. Local spawn can be submitted but is not guaranteed visible; no world access in particle ticks or arbitrary particle render type.",
        unblocked_by: "Per-particle provider construction, world context and arbitrary render-type/sprite-set APIs.",
    },
    SupportEntry {
        api: "client_fx::set_overlay_message / title / toast", support: Support::Partial,
        behaviour: "Local action bar via show_action_bar; existing client tick adapters also run paused and on title screen. Local title and custom toast creation are not provided by this adapter.",
        unblocked_by: "SDK local title writes and custom toast producer/render lifecycle.",
    },
    SupportEntry {
        api: "enchantments::EnchantmentHelper / ItemStackEnchantmentsExt", support: Support::Partial,
        behaviour: "Reads levels from the stack's stored component patch without other mods' get_enchantment_level modifiers or inherited item defaults. Stored-enchantments takes precedence if both patches exist. Writes require client-only SDK support checks and are validated by the game at write-back.",
        unblocked_by: "SDK effective gameplay-enchantment reads and server-side enchantment support checks.",
    },
    SupportEntry {
        api: "abilities::ItemAbilities / ToolActions", support: Support::Partial,
        behaviour: "Item-scoped rules are called at shield and shears action sites; no general host-side can-perform query. Other action sites retain vanilla answers.",
        unblocked_by: "SDK host query and engine action-site coverage.",
    },
    SupportEntry {
        api: "forge::event::GrindstoneEvent", support: Support::Partial,
        behaviour: "Place and take hooks are server-side; cancelling take does not undo the already-taken result.",
        unblocked_by: "Client-side grindstone lifecycle hooks where required.",
    },
    SupportEntry {
        api: "forge::event::entity::player::PlayerEvent::ItemSmeltedEvent", support: Support::Partial,
        behaviour: "Server-side SDK result-slot notification can include zero-count callbacks on shift-click and hotbar swaps.",
        unblocked_by: "SDK event semantics matching the intended consumer's slot-take cases.",
    },
    SupportEntry {
        api: "items::ItemStackExt", support: Support::Partial,
        behaviour: "Damageability, effective maximum and repairability use SDK resources. Damage reads the numeric override, not an inherited prototype; writes are validated at the game boundary.",
        unblocked_by: "SDK effective damage read and immediate stack validation.",
    },
    SupportEntry {
        api: "forge::event::GetEnchantmentLevelEvent", support: Support::Partial,
        behaviour: "Changes affect gameplay reads on both sides, not saved enchantments, tooltips, the anvil or grindstone.",
        unblocked_by: "A separate SDK boundary for modifying stored enchantments and non-gameplay reads.",
    },
    SupportEntry {
        api: "forge::event::ItemFishedEvent", support: Support::Partial,
        behaviour: "Server-side fishing rewards hook allows changing the drop list; invalid stack writes discard the entire event write-back, including cancellation and rod damage.",
        unblocked_by: "SDK write-back semantics matching NeoForge's fixed-size list and cancellation.",
    },
    SupportEntry {
        api: "fabric::ServerLifecycleEvents::{END_DATA_PACK_RELOAD,SYNC_DATA_PACK_CONTENTS} / forge::OnDatapackSyncEvent",
        support: Support::Partial,
        behaviour: "Successful apply reported at next tick only. Sync has one recipient per call, no join/reload flag, no empty-server sync.",
        unblocked_by: "Reload completion with result and server host; sync reason and broadcast phase.",
    },
    SupportEntry {
        api: "server::MinecraftServer", support: Support::Partial,
        behaviour: "Tasks run at the next observed server tick start; tick_count counts observed ticks. Pending tasks are discarded on stop.",
        unblocked_by: "Direct SDK server executor and authoritative tick counter.",
    },
    SupportEntry {
        api: "fabric::InventoryStorage::of / fabric::Transaction::open_outer", support: Support::Partial,
        behaviour: "Block containers by level and position; SDK transactions nest in any existing host journal.",
        unblocked_by: "A journalled arbitrary container adapter and top-level-only transaction open.",
    },
    SupportEntry {
        api: "server_ui::ServerBossEvent", support: Support::Partial,
        behaviour: "Uses a named custom bar, not an ephemeral mob bar. Progress is quantized to one million units. Caller updates health and tracking; registered namespaces are cleaned at server start, and handle drop does not remove the bar.",
        unblocked_by: "SDK transient mob boss events and floating-point progress.",
    },
    SupportEntry {
        api: "server_ui::send_title", support: Support::Partial,
        behaviour: "Console commands serialize literal and translated components, children and standard colour and decoration fields; unsupported content and extra styles are refused. Commands can partially succeed.",
        unblocked_by: "Complete SDK component JSON serialization and a direct title packet operation.",
    },
    SupportEntry {
        api: "server_ui::Scoreboard / PlayerTeam", support: Support::Partial,
        behaviour: "Team creation, colour and joining use SDK handles; objectives, score and other team changes use validated console commands. Score reads depend on English feedback; score facade creation does not create an entry.",
        unblocked_by: "SDK typed scoreboard objective and score host methods.",
    },
    SupportEntry {
        api: "displays::spawn", support: Support::Partial,
        behaviour: "Uses summon in the current level; during a transaction the returned entity id may not resolve before commit.",
        unblocked_by: "A deferred, authoritative display spawn result.",
    },
    SupportEntry {
        api: "fabric::PlayerBlockBreakEvents::{AFTER,CANCELED}", support: Support::Stub,
        behaviour: "Listeners can be registered but are never called: the SDK pre-destruction hook does not establish the final outcome.",
        unblocked_by: "SDK hooks for successful player block destruction and its cancelled outcome.",
    },
    SupportEntry {
        api: "fabric::PlayerBlockBreakEvents::BEFORE", support: Support::Partial,
        behaviour: "Server pre-destruction only, after earlier checks; does not observe earlier denials or expose the full Fabric context.",
        unblocked_by: "Earlier engine phase and full player/world context.",
    },
    SupportEntry {
        api: "fabric::AttackBlockCallback", support: Support::Partial,
        behaviour: "Server dig-start only, after reach and protection checks; no client callback or full Fabric result semantics.",
        unblocked_by: "Matching client and server attack-block phases and interaction result contract.",
    },
    SupportEntry {
        api: "fabric::UseEntityCallback / forge::PlayerInteractEvent::EntityInteract", support: Support::Partial,
        behaviour: "The SDK supplies the clicker when available on both sides; no nearby-player guess. FAIL denies the click; PASS continues listeners.",
        unblocked_by: "An event player on both sides and a host interaction hook that stops entity interaction on FAIL.",
    },
    SupportEntry {
        api: "forge::RenderLivingEvent::Pre", support: Support::Partial,
        behaviour: "Exposes living render state, drawing, hidden parts and cancellation; cancellation also suppresses name, shadow and leash.",
        unblocked_by: "An instance-scoped vanilla renderer continuation and camera-facing name-tag submission.",
    },
    SupportEntry {
        api: "entity_types::EntityTypeBuilder::template / fabric::FabricDefaultAttributeRegistry", support: Support::Partial,
        behaviour: "Build-time living content JSON and registrar attribute overrides; supported templates inherit category, dimensions, behaviour and saves.",
        unblocked_by: "Arbitrary mob factory, category, dimensions, spawn policy and runtime insertion.",
    },
    SupportEntry {
        api: "sleep_visual::set_sleeping_visual", support: Support::Partial,
        behaviour: "Overrides pose for connected viewers and future trackers only; no server sleep, bed occupancy or persistence.",
        unblocked_by: "The integrated owner's local window has no connection for per-viewer overrides.",
    },
    SupportEntry {
        api: "sleep_visual::{start_sleeping,stop_sleeping}", support: Support::Partial,
        behaviour: "Authoritative SDK sleep and wake for supported living entities; actual bed, pose, synchronization and save behavior follow the engine.",
        unblocked_by: "The SDK refuses fake players, armor stands, the dragon and certain cross-level guests.",
    },
    SupportEntry {
        api: "fabric::DataComponentType / forge::DataComponentType", support: Support::Partial,
        behaviour: "NBT-backed component descriptors only; stack access sees the explicit patch, not the effective default. Registration takes names in the component-types hook; codec/network behavior is the SDK's NBT contract, not Java codec parity.",
        unblocked_by: "SDK support for effective component defaults and broader codec/network semantics.",
    },
    SupportEntry {
        api: "forge::event::RegisterEvent", support: Support::Partial,
        behaviour: "Legacy game-bus event covers component types. Use forge::RegisterEvent<T> on the mod bus for typed owner-forwarded phases.",
        unblocked_by: "Additional typed SDK registration phases and adapters.",
    },
    SupportEntry {
        api: "fabric::Event::register(phase, ..)",
        support: Support::Stub,
        behaviour: "No event phases: listeners run in registration order; there is no addPhaseOrdering.",
        unblocked_by: "Nothing in Horizon: add phases to pure::event when a ported mod needs them.",
    },
    SupportEntry {
        api: "fabric::ServerTickEvents::*",
        support: Support::Partial,
        behaviour: "The callback gets `&mut dyn ServerHost`, not a MinecraftServer.",
        unblocked_by: "By design: Horizon's server is reached through its host.",
    },
    SupportEntry {
        api: "fabric::ClientTickEvents::*",
        support: Support::Partial,
        behaviour: "The callback gets `&mut dyn ClientHost`, not a MinecraftClient; it also fires on the title screen.",
        unblocked_by: "By design: Horizon's client is reached through its host.",
    },
    SupportEntry {
        api: "forge::EventBus::post (cancellation)",
        support: Support::Partial,
        behaviour: "AttackEntityEvent supports cancellation and receiving cancelled posts within this library. Other interaction hooks currently use interaction callbacks.",
        unblocked_by: "Expose the remaining cancellable SDK events as typed bus events.",
    },
    SupportEntry {
        api: "forge::EventBus::register(object)",
        support: Support::Stub,
        behaviour: "No @SubscribeEvent scanning: register each listener with add_listener.",
        unblocked_by: "Not possible in Rust without a macro; a derive may come later.",
    },
];

/// The row for `api`, if the call is incomplete.
pub fn support_of(api: &str) -> Option<&'static SupportEntry> {
    SUPPORT.iter().find(|e| e.api == api)
}
