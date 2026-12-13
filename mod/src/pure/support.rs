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
