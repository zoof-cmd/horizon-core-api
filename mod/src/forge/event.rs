//! `net.neoforged.neoforge.event`: the events posted on [`super::NeoForge::EVENT_BUS`].
//!
//! NeoForge's nested classes (`ServerTickEvent.Post`) are modules here (`ServerTickEvent::Post`).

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

    pub mod living {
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

        /// NeoForge's `PlayerEvent`.
        #[allow(non_snake_case)]
        pub mod PlayerEvent {
            use super::PlayerArgs;
            use crate::forge::BusEvent;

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
        }
    }
}

/// Server lifecycle notifications.
pub mod server {
    use crate::forge::BusEvent;
    use mod_api::ServerHost;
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
    }
}

/// Block destruction, on the server immediately before destruction.
pub mod block {
    pub struct BreakArgs<'a> {
        pub host: &'a mut dyn mod_api::ServerHost,
        pub pos: [i32; 3],
        pub state: &'a mod_api::BlockState,
        pub exp_to_drop: &'a mut Option<u32>,
        pub cancelled: bool,
    }
    #[allow(non_snake_case)]
    pub mod BlockEvent {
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
