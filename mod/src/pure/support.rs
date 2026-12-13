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
