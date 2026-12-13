//! Screen input at the SDK's cancellable pre-dispatch phases.
use crate::pure::event::Event;
use mod_api::{ClientHost, Flow};
use std::sync::Arc;

macro_rules! input_event {
    ($callback:ident, $constant:ident, $args:ident, $marker:ident, $dispatch:ident, $event:ident) => {
        pub type $callback = dyn Fn(&dyn ClientHost, &mut mod_api::$event<'_>) -> Flow + Send + Sync;
        pub static $constant: Event<$callback> = Event::new();
        impl Event<$callback> {
            pub fn register(&self, callback: impl Fn(&dyn ClientHost, &mut mod_api::$event<'_>) -> Flow + Send + Sync + 'static) {
                self.register_arc(Arc::new(callback));
            }
        }
        pub struct $args<'a> {
            pub host: &'a dyn ClientHost,
            pub event: &'a mod_api::$event<'a>,
            pub cancelled: bool,
        }
        pub struct $marker;
        impl crate::forge::BusEvent for $marker {
            type Args<'a> = $args<'a>;
            fn is_cancelled(args: &Self::Args<'_>) -> bool { args.cancelled }
        }
        pub(crate) fn $dispatch(host: &dyn ClientHost, event: &mut mod_api::$event<'_>) -> Flow {
            let cancelled = event.cancelled || $constant.any_listener(|callback| matches!(callback(host, event), Flow::Cancel) || event.cancelled);
            let mut args = $args { host, event, cancelled };
            crate::forge::NeoForge::EVENT_BUS.post::<$marker>(&mut args);
            let cancelled = args.cancelled;
            event.cancelled = cancelled;
            if cancelled { Flow::Cancel } else { Flow::Continue }
        }
    };
}

input_event!(KeyPressedCallback, KEY_PRESSED, KeyPressedArgs, KeyPressedPre, key_pressed, ScreenKeyPressedPreEvent);
input_event!(KeyReleasedCallback, KEY_RELEASED, KeyReleasedArgs, KeyReleasedPre, key_released, ScreenKeyReleasedPreEvent);
input_event!(CharTypedCallback, CHAR_TYPED, CharTypedArgs, CharTypedPre, char_typed, ScreenCharTypedPreEvent);
input_event!(MousePressedCallback, MOUSE_PRESSED, MousePressedArgs, MousePressedPre, mouse_pressed, ScreenMouseButtonPressedPreEvent);
input_event!(MouseReleasedCallback, MOUSE_RELEASED, MouseReleasedArgs, MouseReleasedPre, mouse_released, ScreenMouseButtonReleasedPreEvent);
input_event!(MouseScrolledCallback, MOUSE_SCROLLED, MouseScrolledArgs, MouseScrolledPre, mouse_scrolled, ScreenMouseScrolledPreEvent);
input_event!(MouseDraggedCallback, MOUSE_DRAGGED, MouseDraggedArgs, MouseDraggedPre, mouse_dragged, ScreenMouseDraggedPreEvent);
input_event!(KeyPressedPostCallback, KEY_PRESSED_POST, KeyPressedPostArgs, KeyPressedPost, key_pressed_post, ScreenKeyPressedPostEvent);
input_event!(KeyReleasedPostCallback, KEY_RELEASED_POST, KeyReleasedPostArgs, KeyReleasedPost, key_released_post, ScreenKeyReleasedPostEvent);
input_event!(CharTypedPostCallback, CHAR_TYPED_POST, CharTypedPostArgs, CharTypedPost, char_typed_post, ScreenCharTypedPostEvent);

macro_rules! observe_event {
    ($callback:ident, $constant:ident, $args:ident, $marker:ident, $dispatch:ident, $event:ident) => {
        pub type $callback = dyn Fn(&dyn ClientHost, &mut mod_api::$event<'_>) + Send + Sync;
        pub static $constant: Event<$callback> = Event::new();
        impl Event<$callback> {
            pub fn register(&self, callback: impl Fn(&dyn ClientHost, &mut mod_api::$event<'_>) + Send + Sync + 'static) {
                self.register_arc(Arc::new(callback));
            }
        }
        pub struct $args<'a> {
            pub host: &'a dyn ClientHost,
            pub event: &'a mod_api::$event<'a>,
        }
        pub struct $marker;
        impl crate::forge::BusEvent for $marker { type Args<'a> = $args<'a>; }
        pub(crate) fn $dispatch(host: &dyn ClientHost, event: &mut mod_api::$event<'_>) {
            for callback in $constant.listeners() { callback(host, event); }
            let mut args = $args { host, event };
            crate::forge::NeoForge::EVENT_BUS.post::<$marker>(&mut args);
        }
    };
}
observe_event!(MousePressedPostCallback, MOUSE_PRESSED_POST, MousePressedPostArgs, MousePressedPost, mouse_pressed_post, ScreenMouseButtonPressedPostEvent);
observe_event!(MouseReleasedPostCallback, MOUSE_RELEASED_POST, MouseReleasedPostArgs, MouseReleasedPost, mouse_released_post, ScreenMouseButtonReleasedPostEvent);
observe_event!(MouseScrolledPostCallback, MOUSE_SCROLLED_POST, MouseScrolledPostArgs, MouseScrolledPost, mouse_scrolled_post, ScreenMouseScrolledPostEvent);
observe_event!(MouseDraggedPostCallback, MOUSE_DRAGGED_POST, MouseDraggedPostArgs, MouseDraggedPost, mouse_dragged_post, ScreenMouseDraggedPostEvent);
