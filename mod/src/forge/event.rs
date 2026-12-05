//! `net.neoforged.neoforge.event`: the events posted on [`super::NeoForge::EVENT_BUS`].
//!
//! NeoForge's nested classes (`ServerTickEvent.Post`) are modules here (`ServerTickEvent::Post`).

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

    /// `event.entity.player`.
    pub mod player {
        use mod_api::ServerHost;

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
