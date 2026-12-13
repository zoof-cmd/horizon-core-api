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
        behaviour: "The consumer supplies its own registrar and mod id; the host queues clicks only without a screen and clears them on screen opening. Repeat presses count.",
        unblocked_by: "An owner-bound key handle and Java-equivalent GUI click semantics in the SDK.",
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
