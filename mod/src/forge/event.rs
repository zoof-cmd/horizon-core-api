//! `net.neoforged.neoforge.event`: the events posted on [`super::NeoForge::EVENT_BUS`].
//!
//! NeoForge's nested classes (`ServerTickEvent.Post`) are modules here (`ServerTickEvent::Post`).

/// Delivered after SDK tags become readable on either side.
pub struct TagsUpdatedEvent;
impl crate::forge::BusEvent for TagsUpdatedEvent {
    type Args<'a> = mod_api::TagsUpdateCause;
}
pub struct ItemStackedOnOtherArgs<'a> {
    pub context: &'a dyn mod_api::LoopContext,
    pub event: &'a mut (dyn StackedAccess + 'a),
    pub cancelled: bool,
}
/// Borrowed slot operations, without exposing the SDK's private slot trait.
pub trait StackedAccess {
    fn player(&self) -> Option<u128>;
    fn player_entity_id(&self) -> Option<i32>;
    fn slot(&self) -> usize;
    fn container(&self) -> usize;
    fn container_slot(&self) -> usize;
    fn primary(&self) -> bool;
    fn carried(&self) -> Option<&mod_api::ItemStack>;
    fn set_carried(&mut self, stack: Option<mod_api::ItemStack>);
    fn clicked_item(&self) -> Option<mod_api::ItemStack>;
    fn may_place(&self, stack: &mod_api::ItemStack) -> bool;
    fn may_pickup(&self) -> bool;
    fn allow_modification(&self) -> bool;
    fn safe_insert(&mut self, stack: Option<mod_api::ItemStack>, count: u32) -> Option<mod_api::ItemStack>;
    fn safe_take(&mut self, count: u32, max: u32) -> Option<mod_api::ItemStack>;
    fn cancellation_result(&self) -> bool;
    fn set_cancellation_result(&mut self, result: bool);
}
impl StackedAccess for mod_api::StackedOnOther<'_> {
    fn player(&self) -> Option<u128> { self.player }
    fn player_entity_id(&self) -> Option<i32> { self.player_entity_id }
    fn slot(&self) -> usize { self.slot }
    fn container(&self) -> usize { self.container }
    fn container_slot(&self) -> usize { self.container_slot }
    fn primary(&self) -> bool { self.primary }
    fn carried(&self) -> Option<&mod_api::ItemStack> { self.carried.get() }
    fn set_carried(&mut self, stack: Option<mod_api::ItemStack>) { self.carried.set(stack); }
    fn clicked_item(&self) -> Option<mod_api::ItemStack> { self.clicked.item() }
    fn may_place(&self, stack: &mod_api::ItemStack) -> bool { self.clicked.may_place(stack) }
    fn may_pickup(&self) -> bool { self.clicked.may_pickup() }
    fn allow_modification(&self) -> bool { self.clicked.allow_modification() }
    fn safe_insert(&mut self, stack: Option<mod_api::ItemStack>, count: u32) -> Option<mod_api::ItemStack> { self.clicked.safe_insert(stack, count) }
    fn safe_take(&mut self, count: u32, max: u32) -> Option<mod_api::ItemStack> { self.clicked.safe_take(count, max) }
    fn cancellation_result(&self) -> bool { self.cancellation_result }
    fn set_cancellation_result(&mut self, result: bool) { self.cancellation_result = result; }
}
pub struct ItemStackedOnOtherEvent;
impl crate::forge::BusEvent for ItemStackedOnOtherEvent {
    type Args<'a> = ItemStackedOnOtherArgs<'a>;
    fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
}

#[allow(non_snake_case)]
pub mod TrackingEvent {
    pub struct StartTracking;
    pub struct StopTracking;
    impl crate::forge::BusEvent for StartTracking { type Args<'a> = crate::entity_events::TrackingArgs<'a>; }
    impl crate::forge::BusEvent for StopTracking { type Args<'a> = crate::entity_events::TrackingArgs<'a>; }
}

pub struct UseItemArgs<'a> {
    pub host: mod_api::HostSide<'a>,
    pub stack: &'a mod_api::ItemStack,
    pub entity: Option<i32>,
    pub hand: mod_api::Hand,
    pub duration: i32,
    pub cancelled: bool,
}
pub struct UseItemFinishArgs<'a> {
    pub host: mod_api::HostSide<'a>,
    pub stack: &'a mod_api::ItemStack,
    pub entity: Option<i32>,
    pub hand: mod_api::Hand,
    pub duration: i32,
    pub result: &'a mut Option<mod_api::ItemStack>,
}
#[allow(non_snake_case)]
pub mod LivingEntityUseItemEvent {
    pub struct Start;
    pub struct Tick;
    pub struct Stop;
    pub struct Finish;
    macro_rules! cancel_event {
        ($event:ty) => {
            impl crate::forge::BusEvent for $event {
                type Args<'a> = super::UseItemArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
            }
        };
    }
    cancel_event!(Start);
    cancel_event!(Tick);
    cancel_event!(Stop);
    impl crate::forge::BusEvent for Finish { type Args<'a> = super::UseItemFinishArgs<'a>; }
}

pub struct RegisterCommandsEvent;
pub struct RegisterBrewingRecipesEvent;
impl crate::forge::BusEvent for RegisterBrewingRecipesEvent {
    type Args<'a> = crate::brewing::BrewingRecipeRegistry;
}
impl crate::forge::BusEvent for RegisterCommandsEvent {
    type Args<'a> = crate::commands::Dispatcher;
}
pub struct ServerChatEvent;
pub struct ServerChatArgs<'a> {
    pub player_id: i32,
    pub player: u128,
    pub username: &'a str,
    pub raw_text: &'a str,
    pub message: &'a mut mod_api::Text,
    pub cancelled: bool,
}
pub struct ClientChatArgs<'a> {
    pub original_message: &'a str,
    pub message: &'a mut String,
    pub cancelled: bool,
}
pub struct ClientChatReceivedArgs<'a> {
    pub system: bool,
    pub overlay: bool,
    pub sender: u128,
    pub message: &'a mut mod_api::Text,
    pub cancelled: bool,
}
impl crate::forge::BusEvent for ServerChatEvent {
    type Args<'a> = ServerChatArgs<'a>;
    fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
}
pub struct ClientChatEvent;
impl crate::forge::BusEvent for ClientChatEvent {
    type Args<'a> = ClientChatArgs<'a>;
    fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
}
pub struct ClientChatReceivedEvent;
impl crate::forge::BusEvent for ClientChatReceivedEvent {
    type Args<'a> = ClientChatReceivedArgs<'a>;
    fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
}

/// Client-side registration events posted on `forge::ModBus::EVENT_BUS`.
pub mod client {
    pub struct RegisterRenderersArgs<'a> {
        pub context: &'a mod_api::RegistrationContext,
        pub renderers: &'a mut dyn mod_api::EntityRenderers,
    }
    pub struct RegisterLayerDefinitionsArgs<'a> {
        pub context: &'a mod_api::RegistrationContext,
        pub layers: &'a mut Vec<(String, mod_api::LayerDefinition)>,
    }
    pub struct AddLayersArgs<'a> {
        pub context: &'a mod_api::RegistrationContext,
        pub layers: &'a mut dyn mod_api::EntityLayers,
    }
    #[allow(non_snake_case)]
    pub mod EntityRenderersEvent {
        pub struct RegisterRenderers;
        impl crate::forge::BusEvent for RegisterRenderers {
            type Args<'a> = super::RegisterRenderersArgs<'a>;
        }
        impl RegisterRenderers {
            /// Use the consumer's own registrar during `Hooks::register`.
            /// The later SDK entity-renderer event does not carry a registrar.
            pub fn register_block_entity_renderer<R: crate::block_render::BlockEntityRenderer>(
                registrar: &mut dyn mod_api::Registrar,
                kind: &mod_api::BlockEntityTypeKey,
                provider: impl Fn() -> R + Send + Sync + 'static,
            ) -> Result<(), mod_api::BlockEntityPartError> {
                crate::block_render::BlockEntityRenderers::new(registrar)
                    .register_block_entity_renderer(kind, provider)
            }
        }
        pub struct RegisterLayerDefinitions;
        impl crate::forge::BusEvent for RegisterLayerDefinitions {
            type Args<'a> = super::RegisterLayerDefinitionsArgs<'a>;
        }
        pub struct AddLayers;
        impl crate::forge::BusEvent for AddLayers {
            type Args<'a> = super::AddLayersArgs<'a>;
        }
    }
}

pub mod input { pub use crate::forge::input::*; }

pub mod screen {
    use mod_api::{ClientHost, DrawContext, ScreenClosingEvent, ScreenInitPostEvent, ScreenView};
    pub struct OpeningArgs<'a> {
        pub host: &'a dyn ClientHost,
        pub current: &'a ScreenView<'a>,
        pub new: &'a ScreenView<'a>,
        pub cancelled: bool,
    }
    pub struct RenderArgs<'a> {
        pub host: &'a dyn ClientHost,
        pub screen: &'a ScreenView<'a>,
        pub draw: &'a mut dyn DrawContext,
        pub cancelled: bool,
    }
    pub struct InitArgs<'a> {
        pub host: &'a dyn ClientHost,
        pub event: &'a ScreenInitPostEvent<'a>,
    }
    pub struct ClosingArgs<'a> {
        pub host: &'a dyn ClientHost,
        pub event: &'a ScreenClosingEvent<'a>,
    }
    #[allow(non_snake_case)]
    pub mod ScreenEvent {
        pub use crate::screen_input::{KeyPressedPre, KeyReleasedPre, CharTypedPre, MousePressedPre, MouseReleasedPre, MouseScrolledPre, MouseDraggedPre};
        #[allow(non_snake_case)]
        pub mod KeyPressed { pub use crate::screen_input::{KeyPressedPre as Pre, KeyPressedPost as Post}; }
        #[allow(non_snake_case)]
        pub mod KeyReleased { pub use crate::screen_input::{KeyReleasedPre as Pre, KeyReleasedPost as Post}; }
        #[allow(non_snake_case)]
        pub mod CharacterTyped { pub use crate::screen_input::{CharTypedPre as Pre, CharTypedPost as Post}; }
        #[allow(non_snake_case)]
        pub mod MouseButtonPressed { pub use crate::screen_input::{MousePressedPre as Pre, MousePressedPost as Post}; }
        #[allow(non_snake_case)]
        pub mod MouseButtonReleased { pub use crate::screen_input::{MouseReleasedPre as Pre, MouseReleasedPost as Post}; }
        #[allow(non_snake_case)]
        pub mod MouseScrolled { pub use crate::screen_input::{MouseScrolledPre as Pre, MouseScrolledPost as Post}; }
        #[allow(non_snake_case)]
        pub mod MouseDragged { pub use crate::screen_input::{MouseDraggedPre as Pre, MouseDraggedPost as Post}; }
        pub struct Opening;
        impl crate::forge::BusEvent for Opening {
            type Args<'a> = super::OpeningArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        #[allow(non_snake_case)]
        pub mod Render {
            pub struct Pre;
            impl crate::forge::BusEvent for Pre {
                type Args<'a> = super::super::RenderArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
            }
            pub struct Background;
            impl crate::forge::BusEvent for Background { type Args<'a> = super::super::RenderArgs<'a>; }
            pub struct Foreground;
            impl crate::forge::BusEvent for Foreground { type Args<'a> = super::super::RenderArgs<'a>; }
            pub struct Post;
            impl crate::forge::BusEvent for Post { type Args<'a> = super::super::RenderArgs<'a>; }
        }
        #[allow(non_snake_case)]
        pub mod Init {
            pub struct Post;
            impl crate::forge::BusEvent for Post { type Args<'a> = super::super::InitArgs<'a>; }
        }
        pub struct Closing;
        impl crate::forge::BusEvent for Closing { type Args<'a> = super::ClosingArgs<'a>; }
    }
}

/// Gameplay enchantment reads. Changes affect the current read, not the stored stack.
pub struct GetEnchantmentLevelEvent;
impl crate::forge::BusEvent for GetEnchantmentLevelEvent {
    type Args<'a> = mod_api::GetEnchantmentLevelEvent<'a>;
}

/// Fishing loot before it is awarded. The SDK accepts list changes as well as
/// stack changes, unlike NeoForge's fixed-size drop list.
pub struct ItemFishedEvent;
impl crate::forge::BusEvent for ItemFishedEvent {
    type Args<'a> = mod_api::ItemFishedEvent<'a>;
    fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
}

pub struct AnvilUpdateEvent;
impl crate::forge::BusEvent for AnvilUpdateEvent {
    type Args<'a> = mod_api::AnvilUpdateEvent<'a>;
    fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
}

#[allow(non_snake_case)]
pub mod GrindstoneEvent {
    pub struct OnPlaceItem;
    impl crate::forge::BusEvent for OnPlaceItem {
        type Args<'a> = mod_api::GrindstonePlaceEvent<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }
    pub struct OnTakeItem;
    impl crate::forge::BusEvent for OnTakeItem {
        type Args<'a> = mod_api::GrindstoneTakeEvent<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }
}

/// Horizon's raid state notification; it is not a direct NeoForge event equivalent.
pub struct RaidStateChangeArgs<'a> {
    pub host: &'a mut dyn mod_api::ServerHost,
    pub raid: mod_api::RaidRef,
    pub pos: [i32; 3],
    pub state: &'a str,
}
pub struct RaidStateChangeEvent;
impl crate::forge::BusEvent for RaidStateChangeEvent {
    type Args<'a> = RaidStateChangeArgs<'a>;
}

pub mod tick {
    //! `event.tick`.

    use mod_api::{ClientHost, ServerHost};

    /// What a server tick listener gets.
    pub struct ServerTickArgs<'a> {
        /// The server.
        pub host: &'a mut dyn ServerHost,
        /// False for a frozen step, when the world does not advance.
        pub world_running: bool,
    }

    /// What a client tick listener gets.
    pub struct ClientTickArgs<'a> {
        /// The client.
        pub host: &'a mut dyn ClientHost,
    }
    pub struct PlayerTickArgs<'a> {
        pub host: mod_api::HostSide<'a>,
        pub player: mod_api::PlayerRef,
    }
    pub struct LevelTickArgs<'a> {
        pub host: mod_api::HostSide<'a>,
        pub level: mod_api::LevelRef,
    }
    #[allow(non_snake_case)]
    pub mod PlayerTickEvent {
        pub struct Pre;
        impl crate::forge::BusEvent for Pre { type Args<'a> = super::PlayerTickArgs<'a>; }
        pub struct Post;
        impl crate::forge::BusEvent for Post { type Args<'a> = super::PlayerTickArgs<'a>; }
    }
    #[allow(non_snake_case)]
    pub mod LevelTickEvent {
        pub struct Pre;
        impl crate::forge::BusEvent for Pre { type Args<'a> = super::LevelTickArgs<'a>; }
        pub struct Post;
        impl crate::forge::BusEvent for Post { type Args<'a> = super::LevelTickArgs<'a>; }
    }

    /// NeoForge's `ServerTickEvent`.
    #[allow(non_snake_case)]
    pub mod ServerTickEvent {
        use super::ServerTickArgs;
        use crate::forge::BusEvent;

        /// `ServerTickEvent.Pre`: before the server ticks any level.
        pub struct Pre;
        impl BusEvent for Pre {
            type Args<'a> = ServerTickArgs<'a>;
        }

        /// `ServerTickEvent.Post`: after the server ticked every level.
        pub struct Post;
        impl BusEvent for Post {
            type Args<'a> = ServerTickArgs<'a>;
        }
    }

    /// NeoForge's `ClientTickEvent`.
    #[allow(non_snake_case)]
    pub mod ClientTickEvent {
        use super::ClientTickArgs;
        use crate::forge::BusEvent;

        /// `ClientTickEvent.Pre`.
        pub struct Pre;
        impl BusEvent for Pre {
            type Args<'a> = ClientTickArgs<'a>;
        }

        /// `ClientTickEvent.Post`.
        pub struct Post;
        impl BusEvent for Post {
            type Args<'a> = ClientTickArgs<'a>;
        }
    }
}

pub mod entity {
    //! `event.entity`.
    /// Server-side breeding before a baby is created.
    pub struct BabyEntitySpawnEvent;
    pub struct BabyEntitySpawnArgs<'a> {
        pub host: &'a mut dyn mod_api::ServerHost,
        pub event: &'a mod_api::BabyEntitySpawnEvent<'a>,
        pub cancelled: bool,
    }
    impl BabyEntitySpawnArgs<'_> {
        pub fn get_parent_a(&self) -> u32 { self.event.parent }
        pub fn get_parent_b(&self) -> u32 { self.event.partner }
        pub fn get_caused_by_player(&self) -> Option<u128> { self.event.player }
        /// The baby has not been constructed at this SDK phase.
        pub fn get_child(&self) -> Option<mod_api::EntityRef> { None }
        pub fn child_type(&self) -> &str { self.event.kind }
        /// Replacement requires an unspawned entity handle, absent in the SDK.
        pub fn set_child(&mut self, _: mod_api::EntityRef) -> Result<(), &'static str> {
            Err("SDK does not expose an unspawned child")
        }
        pub fn set_cancelled(&mut self, cancelled: bool) { self.cancelled = cancelled; }
    }
    impl crate::forge::BusEvent for BabyEntitySpawnEvent {
        type Args<'a> = BabyEntitySpawnArgs<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }

    pub struct ProjectileImpactArgs<'a> {
        pub host: &'a mut dyn mod_api::ServerHost,
        pub projectile: u32,
        pub kind: &'a str,
        pub owner: u32,
        pub dimension: &'a str,
        pub entity: Option<u32>,
        pub entity_kind: &'a str,
        pub block: [i32; 3],
        pub face: [i32; 3],
        pub at: [f64; 3],
        pub cancelled: bool,
    }
    pub struct ProjectileImpactEvent;
    impl crate::forge::BusEvent for ProjectileImpactEvent {
        type Args<'a> = ProjectileImpactArgs<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }
    pub struct JoinLevelArgs<'a> {
        pub host: &'a mut dyn mod_api::ServerHost,
        pub dimension: &'a str,
        pub entity: u32,
        pub kind: &'a str,
        pub pos: [f64; 3],
        pub loaded_from_disk: bool,
        pub cancelled: bool,
    }
    pub struct EntityJoinLevelEvent;
    impl crate::forge::BusEvent for EntityJoinLevelEvent {
        type Args<'a> = JoinLevelArgs<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }
    pub struct LeaveLevelArgs<'a> {
        pub host: &'a mut dyn mod_api::ServerHost,
        pub dimension: &'a str,
        pub entity: u32,
        pub kind: &'a str,
    }
    pub struct EntityLeaveLevelEvent;
    impl crate::forge::BusEvent for EntityLeaveLevelEvent {
        type Args<'a> = LeaveLevelArgs<'a>;
    }
    pub mod living {
        /// Before knockback resistance is applied.
        pub struct LivingKnockBackEvent;
        pub struct KnockBackArgs<'a> {
            pub level: &'a mut dyn mod_api::LevelRandomHost,
            pub event: &'a mod_api::LivingKnockbackEvent<'a>,
            pub strength: f64,
            pub ratio_x: f64,
            pub ratio_z: f64,
            pub cancelled: bool,
        }
        impl KnockBackArgs<'_> {
            pub fn get_strength(&self) -> f64 { self.strength }
            pub fn set_strength(&mut self, value: f64) { self.strength = value; }
            pub fn get_ratio_x(&self) -> f64 { self.ratio_x }
            pub fn get_ratio_z(&self) -> f64 { self.ratio_z }
            pub fn set_ratio_x(&mut self, value: f64) { self.ratio_x = value; }
            pub fn set_ratio_z(&mut self, value: f64) { self.ratio_z = value; }
            pub fn set_cancelled(&mut self, cancelled: bool) { self.cancelled = cancelled; }
        }
        impl crate::forge::BusEvent for LivingKnockBackEvent {
            type Args<'a> = KnockBackArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        pub use crate::forge::event::LivingEntityUseItemEvent;
        pub struct LivingEquipmentChangeEvent;
        pub struct EquipmentArgs<'a> {
            pub host: &'a mut dyn mod_api::ServerHost,
            pub event: &'a mod_api::LivingEquipmentChangeEvent<'a>,
        }
        impl crate::forge::BusEvent for LivingEquipmentChangeEvent {
            type Args<'a> = EquipmentArgs<'a>;
        }
        pub struct CanContinueSleepingEvent;
        pub struct ContinueSleepingArgs<'a> {
            pub host: &'a mut dyn mod_api::ServerHost,
            pub event: &'a mod_api::CanContinueSleepingEvent<'a>,
            pub may_continue: Option<bool>,
        }
        impl crate::forge::BusEvent for CanContinueSleepingEvent {
            type Args<'a> = ContinueSleepingArgs<'a>;
        }
        pub struct EffectAddedArgs<'a> {
            pub host: &'a mut dyn mod_api::ServerHost,
            pub effect: mod_api::EffectKey,
            pub entity: Option<i32>,
            pub amplifier: i32,
            pub duration: i32,
            pub new: bool,
            pub cause: &'a str,
        }
        pub struct EffectApplicableArgs<'a> {
            pub host: &'a mut dyn mod_api::ServerHost,
            pub entity: mod_api::LivingRef,
            pub effect: mod_api::EffectKey,
            pub result: Option<mod_api::EffectApplicable>,
        }
        pub struct EffectRemoveArgs<'a> {
            pub host: &'a mut dyn mod_api::ServerHost,
            pub entity: mod_api::LivingRef,
            pub effect: mod_api::EffectKey,
            pub amplifier: i32,
            pub cancelled: bool,
        }
        pub struct EffectExpiredArgs<'a> {
            pub host: &'a dyn mod_api::Host,
            pub entity: mod_api::LivingRef,
            pub effect: mod_api::EffectKey,
            pub amplifier: i32,
            pub cancelled: bool,
        }
        #[allow(non_snake_case)]
        pub mod MobEffectEvent {
            pub struct Applicable;
            impl crate::forge::BusEvent for Applicable { type Args<'a> = super::EffectApplicableArgs<'a>; }
            pub struct Added;
            impl crate::forge::BusEvent for Added { type Args<'a> = super::EffectAddedArgs<'a>; }
            pub struct Remove;
            impl crate::forge::BusEvent for Remove {
                type Args<'a> = super::EffectRemoveArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
            }
            pub struct Expired;
            impl crate::forge::BusEvent for Expired {
                type Args<'a> = super::EffectExpiredArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
            }
        }
        pub struct JumpArgs<'a> {
            pub context: &'a dyn mod_api::LoopContext,
            pub entity: u32,
            pub kind: &'a str,
        }
        #[allow(non_snake_case)]
        pub mod LivingEvent {
            pub struct LivingJumpEvent;
            impl crate::forge::BusEvent for LivingJumpEvent { type Args<'a> = super::JumpArgs<'a>; }
        }
        pub struct FallArgs<'a> {
            pub context: &'a dyn mod_api::LoopContext,
            pub entity: u32,
            pub kind: &'a str,
            pub distance: &'a mut f64,
            pub multiplier: &'a mut f32,
            pub cancelled: bool,
        }
        pub struct LivingFallEvent;
        impl crate::forge::BusEvent for LivingFallEvent {
            type Args<'a> = FallArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        pub struct HealArgs<'a> {
            pub context: &'a dyn mod_api::LoopContext,
            pub entity: u32,
            pub amount: &'a mut f32,
            pub cancelled: bool,
        }
        pub struct LivingHealEvent;
        impl crate::forge::BusEvent for LivingHealEvent {
            type Args<'a> = HealArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        /// Server-side pre-death decision. Cancellation does not heal the entity.
        pub struct DeathArgs<'a> {
            pub host: &'a mut dyn mod_api::ServerHost,
            pub entity: u32,
            pub kind: &'a str,
            pub source: &'a mod_api::HurtSource<'a>,
            pub weapon: Option<&'a mod_api::ItemStack>,
            pub cancelled: bool,
        }
        pub struct LivingDeathEvent;
        impl crate::forge::BusEvent for LivingDeathEvent {
            type Args<'a> = DeathArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        /// Editable whole death-drop list, before item entities are spawned.
        pub struct DropsArgs<'a> {
            pub host: &'a mut dyn mod_api::ServerHost,
            pub entity: u32,
            pub kind: &'a str,
            pub player: Option<u128>,
            pub source: &'a mod_api::HurtSource<'a>,
            pub recently_hit: bool,
            pub drops: &'a mut Vec<mod_api::ItemDrop>,
            pub cancelled: bool,
        }
        pub struct LivingDropsEvent;
        impl crate::forge::BusEvent for LivingDropsEvent {
            type Args<'a> = DropsArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        pub struct LivingIncomingDamageEvent;
        pub struct IncomingArgs<'a> {
            pub level: &'a mut dyn mod_api::LevelRandomHost,
            pub entity: i32,
            pub kind: &'a str,
            pub source: &'a mod_api::HurtSource<'a>,
            pub container: &'a mut mod_api::DamageContainer,
            pub cancelled: bool,
        }
        impl crate::forge::BusEvent for LivingIncomingDamageEvent {
            type Args<'a> = IncomingArgs<'a>;
            fn is_cancelled(e: &IncomingArgs<'_>) -> bool { e.cancelled }
        }
        /// Death experience after vanilla eligibility checks, server-side.
        pub struct LivingExperienceDropEvent;
        impl crate::forge::BusEvent for LivingExperienceDropEvent {
            type Args<'a> = mod_api::LivingExperienceDropEvent<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }

        /// After armor and magic, before absorption. Listeners may adjust new damage and cooldown.
        pub struct DamagePreArgs<'a> {
            pub entity: i32,
            pub kind: &'a str,
            pub source: &'a mod_api::HurtSource<'a>,
            pub container: &'a mut mod_api::DamageContainer,
            pub level: &'a mut dyn mod_api::LevelRandomHost,
        }
        /// Final server-side hit, including hits fully absorbed. The damage cannot be changed here.
        pub struct DamageArgs<'a> {
            pub entity: i32,
            pub kind: &'a str,
            pub source: &'a mod_api::HurtSource<'a>,
            pub container: &'a mod_api::DamageContainer,
            pub level: &'a mut dyn mod_api::LevelRandomHost,
        }
        #[allow(non_snake_case)]
        pub mod LivingDamageEvent {
            pub struct Pre;
            impl crate::forge::BusEvent for Pre { type Args<'a> = super::DamagePreArgs<'a>; }
            pub struct Post;
            impl crate::forge::BusEvent for Post { type Args<'a> = super::DamageArgs<'a>; }
        }
    }

    /// `event.entity.player`.
    pub mod player {
        use mod_api::ServerHost;

        pub struct CriticalHitArgs<'a> {
            pub host: &'a mut dyn ServerHost,
            pub target_kind: &'a str,
            pub vanilla_critical: bool,
            pub critical: &'a mut bool,
            pub damage_multiplier: &'a mut f32,
        }
        pub struct CriticalHitEvent;
        impl crate::forge::BusEvent for CriticalHitEvent { type Args<'a> = CriticalHitArgs<'a>; }
        pub struct CanPlayerSleepArgs<'a> {
            pub host: &'a mut dyn ServerHost,
            pub player: u128,
            pub name: &'a str,
            pub pos: [i32; 3],
            pub problem: &'a mut Option<String>,
        }
        pub struct CanPlayerSleepEvent;
        impl crate::forge::BusEvent for CanPlayerSleepEvent { type Args<'a> = CanPlayerSleepArgs<'a>; }
        pub struct XpChangeArgs<'a> {
            pub host: &'a mut dyn ServerHost,
            pub player: u128,
            pub player_entity_id: i32,
            pub name: &'a str,
            pub amount: &'a mut i32,
            pub cancelled: bool,
        }
        pub struct XpLevelArgs<'a> {
            pub host: &'a mut dyn ServerHost,
            pub player: u128,
            pub name: &'a str,
            pub levels: &'a mut i32,
            pub cancelled: bool,
        }
        #[allow(non_snake_case)]
        pub mod PlayerXpEvent {
            pub struct XpChange;
            impl crate::forge::BusEvent for XpChange {
                type Args<'a> = super::XpChangeArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
            }
            pub struct LevelChange;
            impl crate::forge::BusEvent for LevelChange {
                type Args<'a> = super::XpLevelArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
            }
        }
        /// An attack that reached the server; the acting player is available from the host.
        pub struct AttackArgs<'a> {
            pub host: &'a mut dyn ServerHost,
            pub dimension: &'a str,
            pub entity: i32,
            pub kind: &'a str,
            pub pos: [f64; 3],
            pub cancelled: bool,
        }
        pub struct AttackEntityEvent;
        impl crate::forge::BusEvent for AttackEntityEvent {
            type Args<'a> = AttackArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }

        /// Server-side block attack. The SDK does not expose the client prediction phase.
        pub struct LeftClickBlockArgs<'a> {
            pub host: &'a mut dyn mod_api::ServerHost,
            pub event: &'a mut mod_api::LeftClickBlockEvent,
        }
        pub struct EntityInteractArgs<'a> {
            pub host: mod_api::HostSide<'a>,
            pub dimension: &'a str,
            pub hand: mod_api::Hand,
            pub entity: i32,
            pub kind: &'a str,
            pub stack: Option<&'a mod_api::ItemStack>,
            pub cancelled: bool,
            pub cancellation_result: mod_api::InteractionResult,
        }
        #[allow(non_snake_case)]
        pub mod PlayerInteractEvent {
            pub struct RightClickBlock;
            pub struct RightClickItem;
            pub struct EntityInteractSpecific;
            pub struct RightClickArgs<'a> {
                pub host: mod_api::HostSide<'a>,
                pub hand: mod_api::Hand,
                pub stack: Option<&'a mod_api::ItemStack>,
                pub pos: Option<[i32; 3]>,
                pub cancelled: bool,
                pub cancellation_result: mod_api::InteractionResult,
            }
            impl crate::forge::BusEvent for RightClickBlock {
                type Args<'a> = RightClickArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
            }
            impl crate::forge::BusEvent for RightClickItem {
                type Args<'a> = RightClickArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
            }
            pub struct SpecificArgs<'a> {
                pub host: &'a mut dyn mod_api::ServerHost,
                pub entity: i32,
                pub kind: &'a str,
                pub hit: [f64; 3],
                pub cancelled: bool,
            }
            impl crate::forge::BusEvent for EntityInteractSpecific {
                type Args<'a> = SpecificArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
            }
            pub struct LeftClickBlock;
            impl crate::forge::BusEvent for LeftClickBlock {
                type Args<'a> = super::LeftClickBlockArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.event.cancelled }
            }
            pub struct EntityInteract;
            impl crate::forge::BusEvent for EntityInteract {
                type Args<'a> = super::EntityInteractArgs<'a>;
                fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
            }
        }

        /// What a login or logout listener gets.
        pub struct PlayerArgs<'a> {
            /// The server.
            pub host: &'a mut dyn ServerHost,
            /// The player's UUID.
            pub player: u128,
            /// The player's name.
            pub name: &'a str,
        }
        pub struct CloneArgs<'a> {
            pub host: &'a mut dyn ServerHost,
            pub player: u128,
            pub name: &'a str,
            pub was_death: bool,
            pub original: mod_api::OriginalPlayerRef,
        }

        /// NeoForge's `PlayerEvent`.
        #[allow(non_snake_case)]
        pub mod PlayerEvent {
            use super::{PlayerArgs, CloneArgs};
            use crate::forge::BusEvent;
            pub use crate::forge::event::TrackingEvent::{StartTracking, StopTracking};
            pub struct Clone;
            impl BusEvent for Clone {
                type Args<'a> = CloneArgs<'a>;
            }

            pub struct ItemCraftedEvent;
            impl BusEvent for ItemCraftedEvent { type Args<'a> = mod_api::ItemCraftedEvent<'a>; }
            pub struct ItemSmeltedEvent;
            impl BusEvent for ItemSmeltedEvent { type Args<'a> = mod_api::ItemSmeltedEvent<'a>; }

            /// `PlayerEvent.PlayerLoggedInEvent`.
            pub struct PlayerLoggedInEvent;
            impl BusEvent for PlayerLoggedInEvent {
                type Args<'a> = PlayerArgs<'a>;
            }

            /// `PlayerEvent.PlayerLoggedOutEvent`.
            pub struct PlayerLoggedOutEvent;
            impl BusEvent for PlayerLoggedOutEvent {
                type Args<'a> = PlayerArgs<'a>;
            }
            /// Death respawn, after the replacement has been placed.
            pub struct PlayerRespawnEvent;
            impl BusEvent for PlayerRespawnEvent {
                type Args<'a> = PlayerArgs<'a>;
            }
        }
    }
}

pub struct OnDatapackSyncEvent;
pub struct AddReloadListenerEvent;
impl crate::forge::BusEvent for AddReloadListenerEvent {
    type Args<'a> = &'a mut dyn mod_api::ServerReloadListeners;
}
pub struct RegisterClientReloadListenersEvent;
impl crate::forge::BusEvent for RegisterClientReloadListenersEvent {
    type Args<'a> = &'a mut dyn mod_api::ClientReloadListeners;
}
pub struct SyncArgs<'a> {
    pub host: &'a mut dyn mod_api::ServerHost,
    pub player: mod_api::PlayerRef,
    pub recipe_types: &'a mut Vec<String>,
}
impl crate::forge::BusEvent for OnDatapackSyncEvent { type Args<'a> = SyncArgs<'a>; }

/// Server lifecycle notifications.
pub mod server {
    use crate::forge::BusEvent;
    use mod_api::ServerHost;
    pub struct ServerAboutToStartEvent;
    impl BusEvent for ServerAboutToStartEvent { type Args<'a> = &'a mut dyn ServerHost; }
    pub struct ServerStartingEvent;
    impl BusEvent for ServerStartingEvent { type Args<'a> = &'a mut dyn ServerHost; }
    pub struct ServerStartedEvent;
    impl BusEvent for ServerStartedEvent { type Args<'a> = &'a mut dyn ServerHost; }
    pub struct ServerStoppingEvent;
    impl BusEvent for ServerStoppingEvent { type Args<'a> = &'a mut dyn ServerHost; }
    pub struct ServerStoppedEvent;
    impl BusEvent for ServerStoppedEvent { type Args<'a> = &'a mut dyn ServerHost; }
}

/// Level save notifications, once per saved dimension.
pub mod level {
    use mod_api::ServerHost;
    pub struct SaveArgs<'a> {
        pub host: &'a mut dyn ServerHost,
        pub dimension: &'a str,
    }
    #[allow(non_snake_case)]
    pub mod LevelEvent {
        pub struct Save;
        impl crate::forge::BusEvent for Save { type Args<'a> = super::SaveArgs<'a>; }
        pub struct Load;
        impl crate::forge::BusEvent for Load { type Args<'a> = super::SaveArgs<'a>; }
        pub struct Unload;
        impl crate::forge::BusEvent for Unload { type Args<'a> = super::SaveArgs<'a>; }
    }
}

pub mod explosion {
    pub struct StartArgs<'a> {
        pub host: &'a mut dyn mod_api::ServerHost,
        pub explosion: &'a mod_api::ExplosionStart<'a>,
        pub cancelled: bool,
    }
    pub struct DetonateArgs<'a> {
        pub host: &'a mut dyn mod_api::ServerHost,
        pub dimension: &'a str,
        pub center: [f64; 3],
        pub blocks: &'a mut Vec<[i32; 3]>,
        pub entities: &'a mut Vec<mod_api::EntityRef>,
    }
    #[allow(non_snake_case)]
    pub mod ExplosionEvent {
        pub struct Start;
        impl crate::forge::BusEvent for Start {
            type Args<'a> = super::StartArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        pub struct Detonate;
        impl crate::forge::BusEvent for Detonate { type Args<'a> = super::DetonateArgs<'a>; }
    }
}

/// Block destruction, on the server immediately before destruction.
pub mod block {
    pub struct EntityPlaceArgs<'a> {
        pub host: &'a mut dyn mod_api::ServerHost,
        pub placer: Option<mod_api::EntityRef>,
        pub pos: mod_api::BlockPos,
        pub state: &'a mod_api::BlockState,
        pub placed_against: &'a mod_api::BlockState,
        pub placement: &'a mod_api::Placement,
        pub cancelled: bool,
    }
    pub struct FarmlandTrampleArgs<'a> {
        pub context: &'a dyn mod_api::LoopContext,
        pub entity: u32,
        pub pos: [i32; 3],
        pub state: u32,
        pub distance: f64,
        pub cancelled: bool,
    }
    pub struct BreakArgs<'a> {
        pub host: &'a mut dyn mod_api::ServerHost,
        pub pos: [i32; 3],
        pub state: &'a mod_api::BlockState,
        pub exp_to_drop: &'a mut Option<u32>,
        pub cancelled: bool,
    }
    #[allow(non_snake_case)]
    pub mod BlockEvent {
        pub struct EntityPlaceEvent;
        impl crate::forge::BusEvent for EntityPlaceEvent {
            type Args<'a> = super::EntityPlaceArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        pub struct FarmlandTrampleEvent;
        impl crate::forge::BusEvent for FarmlandTrampleEvent {
            type Args<'a> = super::FarmlandTrampleArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        /// Runs after the block's own tool-modification part.
        pub struct BlockToolModificationEvent;
        impl crate::forge::BusEvent for BlockToolModificationEvent {
            type Args<'a> = mod_api::BlockToolModificationEvent<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }

        pub struct BreakEvent;
        impl crate::forge::BusEvent for BreakEvent {
            type Args<'a> = super::BreakArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
    }
}

/// Component-type subset of NeoForge's registry event, before content loads.
pub struct RegisterComponentTypesArgs<'a> {
    pub context: &'a mod_api::RegistrationContext,
    pub types: &'a mut Vec<String>,
}
pub struct RegisterEvent;
impl crate::forge::BusEvent for RegisterEvent {
    type Args<'a> = RegisterComponentTypesArgs<'a>;
}

/// Client creative-tab additions; the SDK supplies only the new entries.
pub struct BuildCreativeModeTabContentsEvent;
impl crate::forge::BusEvent for BuildCreativeModeTabContentsEvent {
    type Args<'a> = mod_api::BuildCreativeModeTabContentsEvent<'a>;
}

/// Server reload registration of data map types.
pub struct RegisterDataMapTypesEvent;
impl crate::forge::BusEvent for RegisterDataMapTypesEvent {
    type Args<'a> = mod_api::DataMapTypesEvent<'a>;
}

pub struct LootTableLoadEvent;
impl crate::forge::BusEvent for LootTableLoadEvent {
    type Args<'a> = mod_api::LootTableLoadEvent<'a>;
}
#[allow(non_snake_case)]
pub mod EntityRenderersEvent {
    pub use crate::block_render::BlockEntityRenderers as RegisterRenderers;
}
