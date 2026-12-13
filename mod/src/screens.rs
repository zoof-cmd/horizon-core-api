//! Mod-owned screen callbacks. The SDK owns the screen shell; the mod owns its state.
use mod_api::{ClientHost, Flow};
use std::sync::{Arc, Mutex};
static SCREEN_IDS: crate::pure::gui::IdClaims = crate::pure::gui::IdClaims::new();

pub use mod_api::client::widgets::{Outcome, TextField as EditBox, WidgetId, Widgets};

/// A builder for the SDK's button description. Presses arrive through `Widgets` outcomes.
pub struct Button;
impl Button {
    pub fn builder(label: mod_api::Text) -> ButtonBuilder { ButtonBuilder::new(label) }
}
pub struct ButtonBuilder { label: mod_api::Text, rect: [f32; 4] }
impl ButtonBuilder {
    pub fn new(label: mod_api::Text) -> Self { Self { label, rect: [0.0, 0.0, 200.0, 20.0] } }
    pub fn bounds(mut self, x: f32, y: f32, width: f32, height: f32) -> Self {
        self.rect = [x, y, width, height]; self
    }
    pub fn build(self) -> mod_api::client::widgets::Button {
        mod_api::client::widgets::Button::new(self.rect, self.label)
    }
}

/// Implement a screen's handlers. Input returns `Cancel` when handled.
pub trait Screen: Send + 'static {
    fn init(&mut self, _host: &dyn ClientHost, _event: &mut mod_api::ScreenInitPostEvent<'_>) {}
    fn render(&mut self, _host: &dyn ClientHost, _event: &mut mod_api::ScreenRenderPostEvent<'_>) {}
    fn key_pressed(&mut self, _host: &dyn ClientHost, _event: &mut mod_api::ScreenKeyPressedPreEvent<'_>) -> Flow { Flow::Continue }
    fn char_typed(&mut self, _host: &dyn ClientHost, _event: &mut mod_api::ScreenCharTypedPreEvent<'_>) -> Flow { Flow::Continue }
    fn mouse_clicked(&mut self, _host: &dyn ClientHost, _event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>) -> Flow { Flow::Continue }
    fn mouse_released(&mut self, _host: &dyn ClientHost, _event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>) -> Flow { Flow::Continue }
    fn mouse_dragged(&mut self, _host: &dyn ClientHost, _event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>) -> Flow { Flow::Continue }
}

macro_rules! event {
    ($alias:ident, $name:ident, $event:ident, $result:ty) => {
        pub type $alias = dyn Fn(&dyn ClientHost, &mut mod_api::$event<'_>) -> $result + Send + Sync;
        pub static $name: crate::pure::event::Event<$alias> = crate::pure::event::Event::new();
    };
}
event!(Init, INIT, ScreenInitPostEvent, ());
event!(Key, KEY, ScreenKeyPressedPreEvent, Flow);
event!(Char, CHAR, ScreenCharTypedPreEvent, Flow);
event!(Mouse, MOUSE, ScreenMouseButtonPressedPreEvent, Flow);
event!(Release, RELEASE, ScreenMouseButtonReleasedPreEvent, Flow);
event!(Drag, DRAG, ScreenMouseDraggedPreEvent, Flow);

/// Register a screen once; `id` must be the id passed to `mod_screen_open`.
/// Returns false if this library already registered the id.
pub fn register<S: Screen>(id: &str, screen: S) -> bool {
    if !SCREEN_IDS.claim(id) { return false; }
    let state = Arc::new(Mutex::new(screen));
    let init_state = Arc::clone(&state);
    let init_id = id.to_owned();
    INIT.register_arc(Arc::new(move |host, event| {
        if host.mod_screen() == Some(init_id.as_str()) {
            init_state.lock().unwrap_or_else(|e| e.into_inner()).init(host, event);
        }
    }));
    let render_state = Arc::clone(&state);
    let render_id = id.to_owned();
    crate::client::SCREEN_RENDER_POST.register(move |host, event| {
        if host.mod_screen() == Some(render_id.as_str()) {
            render_state.lock().unwrap_or_else(|e| e.into_inner()).render(host, event);
        }
    });
    macro_rules! input {
        ($event:expr, $method:ident) => {{
            let state = Arc::clone(&state);
            let id = id.to_owned();
            $event.register_arc(Arc::new(move |host, event| {
                if host.mod_screen() == Some(id.as_str()) {
                    state.lock().unwrap_or_else(|e| e.into_inner()).$method(host, event)
                } else { Flow::Continue }
            }));
        }};
    }
    input!(KEY, key_pressed);
    input!(CHAR, char_typed);
    input!(MOUSE, mouse_clicked);
    input!(RELEASE, mouse_released);
    input!(DRAG, mouse_dragged);
    true
}

/// Open the registered mod screen in an SDK-supported context.
pub fn open(host: &mut dyn ClientHost, id: &str) -> bool { host.mod_screen_open(id) }
pub fn close(host: &mut dyn ClientHost, id: &str) { host.mod_screen_close(id); }
