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
