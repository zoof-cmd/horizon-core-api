//! The Fabric API layer: Fabric's names over the shared core.
//!
//! ```ignore
//! use horizon_core_api::fabric::ServerTickEvents;
//! ServerTickEvents::END_SERVER_TICK.register(|server| { /* every tick */ });
//! ```

mod lifecycle;
mod networking;

pub use crate::pure::event::Event;
pub use lifecycle::{ClientTickEvents, ServerLifecycleEvents, ServerTickEvents};
pub use networking::ServerPlayConnectionEvents;

/// Screen lifecycle observations. Filter by the SDK's screen identity in each callback.
pub struct ScreenEvents;
impl ScreenEvents {
    pub const AFTER_INIT: &'static Event<crate::screens::AfterInit> = &crate::screens::AFTER_INIT;
    pub const REMOVE: &'static Event<crate::screens::Remove> = &crate::screens::REMOVE;
    pub const AFTER_RENDER: &'static Event<crate::client::ScreenRenderPostEventCallback> = &crate::client::SCREEN_RENDER_POST;
}

/// Global pre-input observations; return `Flow::Cancel` to block the screen action.
pub struct ScreenKeyboardEvents;
impl ScreenKeyboardEvents {
    pub const ALLOW_KEY_PRESS: &'static Event<crate::screen_input::KeyPressedCallback> = &crate::screen_input::KEY_PRESSED;
    pub const ALLOW_KEY_RELEASE: &'static Event<crate::screen_input::KeyReleasedCallback> = &crate::screen_input::KEY_RELEASED;
    pub const ALLOW_CHAR_TYPED: &'static Event<crate::screen_input::CharTypedCallback> = &crate::screen_input::CHAR_TYPED;
}
pub struct ScreenMouseEvents;
impl ScreenMouseEvents {
    pub const ALLOW_MOUSE_CLICK: &'static Event<crate::screen_input::MousePressedCallback> = &crate::screen_input::MOUSE_PRESSED;
    pub const ALLOW_MOUSE_RELEASE: &'static Event<crate::screen_input::MouseReleasedCallback> = &crate::screen_input::MOUSE_RELEASED;
    pub const ALLOW_MOUSE_SCROLL: &'static Event<crate::screen_input::MouseScrolledCallback> = &crate::screen_input::MOUSE_SCROLLED;
    pub const ALLOW_MOUSE_DRAG: &'static Event<crate::screen_input::MouseDraggedCallback> = &crate::screen_input::MOUSE_DRAGGED;
    pub const AFTER_MOUSE_CLICK: &'static Event<crate::screen_input::MousePressedPostCallback> = &crate::screen_input::MOUSE_PRESSED_POST;
    pub const AFTER_MOUSE_RELEASE: &'static Event<crate::screen_input::MouseReleasedPostCallback> = &crate::screen_input::MOUSE_RELEASED_POST;
    pub const AFTER_MOUSE_SCROLL: &'static Event<crate::screen_input::MouseScrolledPostCallback> = &crate::screen_input::MOUSE_SCROLLED_POST;
    pub const AFTER_MOUSE_DRAG: &'static Event<crate::screen_input::MouseDraggedPostCallback> = &crate::screen_input::MOUSE_DRAGGED_POST;
}

pub struct HandledScreens;
impl HandledScreens {
    pub fn register(registrar: &mut dyn mod_api::Registrar, menu: &str, factory: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::MenuScreenEvent<'_>) -> Option<mod_api::Screen> + Send + Sync + 'static) {
        crate::menu_screens::register(registrar, menu, factory);
    }
}

pub struct WorldRenderEvents;
impl WorldRenderEvents {
    pub const LAST: &'static Event<crate::world_render::RenderCallback> = &crate::world_render::LAST;
    pub const BLOCK_OUTLINE: &'static Event<crate::world_render::BlockOutlineCallback> = &crate::world_render::BLOCK_OUTLINE;
}
pub struct ParticleFactoryRegistry;
impl ParticleFactoryRegistry {
    pub const EVENT: &'static Event<crate::particles::RegisterCallback> = &crate::particles::REGISTER;
}
pub struct ColorProviderRegistry;
impl ColorProviderRegistry {
    pub const BLOCK: &'static Event<crate::colors::RegisterBlockCallback> = &crate::colors::REGISTER_BLOCK;
}
pub struct ClientLifecycleEvents;
impl ClientLifecycleEvents {
    pub const CLIENT_STARTED: &'static Event<crate::client_lifecycle::StartedCallback> = &crate::client_lifecycle::STARTED;
}
pub struct ClientPlayConnectionEvents;
impl ClientPlayConnectionEvents {
    pub const JOIN: &'static Event<crate::client_lifecycle::JoinCallback> = &crate::client_lifecycle::JOIN;
    pub const DISCONNECT: &'static Event<crate::client_lifecycle::DisconnectCallback> = &crate::client_lifecycle::DISCONNECT;
}

/// Register using the consuming mod's own registrar, not the library's registrar.
pub struct KeyBindingHelper;
impl KeyBindingHelper {
    pub fn register_key_binding(registrar: &mut dyn mod_api::Registrar, owner: &str, mapping: mod_api::KeyRegistration) -> crate::key_mapping::KeyMapping {
        crate::key_mapping::KeyMapping::register(registrar, owner, mapping)
    }
}

/// Fabric-shaped interaction callbacks. See `interaction` for SDK timing and return values.
pub struct UseEntityCallback;
impl UseEntityCallback {
    pub const EVENT: &'static Event<crate::interaction::UseEntityCallbackFn> = &crate::interaction::USE_ENTITY;
}
pub struct AttackBlockCallback;
impl AttackBlockCallback {
    pub const EVENT: &'static Event<crate::interaction::AttackBlockCallbackFn> = &crate::interaction::ATTACK_BLOCK;
}
pub struct PlayerBlockBreakEvents;
impl PlayerBlockBreakEvents {
    pub const BEFORE: &'static Event<crate::interaction::BeforeBlockBreakCallback> = &crate::interaction::BEFORE_BLOCK_BREAK;
    /// Stub: the SDK does not expose a confirmed successful player break phase.
    pub const AFTER: &'static Event<crate::interaction::BlockBreakNotification> = &crate::interaction::AFTER_BLOCK_BREAK;
    /// Stub: the SDK does not expose Fabric's cancelled-break phase.
    pub const CANCELED: &'static Event<crate::interaction::BlockBreakNotification> = &crate::interaction::CANCELED_BLOCK_BREAK;
}

/// Fabric-shaped component descriptor and registration callback.
pub use crate::components::DataComponentType;
pub struct DataComponentRegistry;
impl DataComponentRegistry {
    pub const EVENT: &'static Event<crate::components::RegisterComponentTypes> = &crate::components::COMPONENT_TYPES;
}
