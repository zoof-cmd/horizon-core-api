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
        api: "forge::DeferredRegister", support: Support::Partial,
        behaviour: "Ordered factories produce declarations for the consumer's own SDK registration hook; no automatic subscription, registry holders or arbitrary Java object registration.",
        unblocked_by: "Per-consumer registration integration and typed deferred SDK handles.",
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
        behaviour: "The SDK entity-interaction path treats FAIL as fall-through; it cannot guarantee Java cancellation semantics. PASS continues listeners.",
        unblocked_by: "A host interaction hook that stops entity interaction on FAIL.",
    },
    SupportEntry {
        api: "fabric::DataComponentType / forge::DataComponentType", support: Support::Partial,
        behaviour: "NBT-backed component descriptors only; stack access sees the explicit patch, not the effective default. Registration takes names in the component-types hook; codec/network behavior is the SDK's NBT contract, not Java codec parity.",
        unblocked_by: "SDK support for effective component defaults and broader codec/network semantics.",
    },
    SupportEntry {
        api: "forge::event::RegisterEvent", support: Support::Partial,
        behaviour: "Only the data-component type registration phase is exposed, as a list of names; no generic Java registry event.",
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
