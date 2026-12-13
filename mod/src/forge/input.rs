//! Client input events posted on the game bus.
use mod_api::{ClientHost, InputKeyEvent, MouseButtonPostEvent, MouseButtonPreEvent, MouseScrollingEvent};
use crate::forge::BusEvent;

pub struct KeyArgs<'a> {
    pub host: &'a mut dyn ClientHost,
    pub event: &'a mut InputKeyEvent<'a>,
}
pub struct MouseButtonPreArgs<'a> {
    pub host: &'a mut dyn ClientHost,
    pub event: &'a mut MouseButtonPreEvent,
    pub cancelled: bool,
}
pub struct MouseButtonPostArgs<'a> {
    pub host: &'a mut dyn ClientHost,
    pub event: &'a mut MouseButtonPostEvent,
}
pub struct MouseScrollingArgs<'a> {
    pub host: &'a mut dyn ClientHost,
    pub event: &'a mut MouseScrollingEvent,
    pub cancelled: bool,
}

#[allow(non_snake_case)]
pub mod InputEvent {
    use super::*;
    pub struct Key;
    impl BusEvent for Key { type Args<'a> = KeyArgs<'a>; }
    #[allow(non_snake_case)]
    pub mod MouseButton {
        use super::*;
        pub struct Pre;
        impl BusEvent for Pre {
            type Args<'a> = MouseButtonPreArgs<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        pub struct Post;
        impl BusEvent for Post { type Args<'a> = MouseButtonPostArgs<'a>; }
    }
    pub struct MouseScrollingEvent;
    impl BusEvent for MouseScrollingEvent {
        type Args<'a> = MouseScrollingArgs<'a>;
        fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
    }
}
