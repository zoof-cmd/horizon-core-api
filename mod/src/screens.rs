//! Screen lifecycle callbacks over Horizon's observed screen phases.
//! The SDK owns the screen shell; the mod owns its state.
use crate::pure::event::Event;
use mod_api::{ClientHost, Flow, ScreenClosingEvent, ScreenInitPostEvent};
use std::sync::{Arc, Mutex};

pub type AfterInit = dyn Fn(&dyn ClientHost, &mut ScreenInitPostEvent<'_>) + Send + Sync;
pub static AFTER_INIT: Event<AfterInit> = Event::new();
impl Event<AfterInit> {
    pub fn register(&self, callback: impl Fn(&dyn ClientHost, &mut ScreenInitPostEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

pub type Remove = dyn Fn(&dyn ClientHost, &mut ScreenClosingEvent<'_>) + Send + Sync;
pub static REMOVE: Event<Remove> = Event::new();
impl Event<Remove> {
    pub fn register(&self, callback: impl Fn(&dyn ClientHost, &mut ScreenClosingEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

static SCREEN_IDS: crate::pure::gui::IdClaims = crate::pure::gui::IdClaims::new();

pub use mod_api::client::widgets::{Outcome, TextField as EditBox, WidgetId, Widgets};

/// Button actions for exactly one `Widgets` group. Route each input outcome
/// through `handle` yourself; SDK screens do not call this automatically.
#[derive(Default)]
pub struct WidgetActions {
    buttons: crate::pure::widget_actions::ButtonActions<WidgetId>,
}
impl WidgetActions {
    pub fn add_renderable_widget(
        &mut self,
        widgets: &mut Widgets,
        button: mod_api::client::widgets::Button,
        on_press: impl FnMut() + Send + 'static,
    ) -> WidgetId {
        let id = widgets.add_button(button);
        self.buttons.insert(id, on_press);
        id
    }
    /// Returns whether the SDK widget group handled the input, even if there
    /// is no callback for it. Only Pressed invokes a registered action.
    pub fn handle(&mut self, outcome: Outcome) -> bool {
        if let Outcome::Pressed(id) = outcome { self.buttons.press(&id); }
        outcome.handled()
    }
}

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

/// A slider built from SDK GUI drawing and ordinary screen input.
///
/// Route mouse/keyboard input from the owning screen and react to value changes
/// yourself; this is not part of the SDK `Widgets` focus/narration group.
pub struct AbstractSliderButton {
    pub state: crate::pure::slider::Slider,
    pub label: mod_api::Text,
}
impl AbstractSliderButton {
    pub fn new(rect: [f32; 4], value: f64, label: mod_api::Text) -> Self {
        Self { state: crate::pure::slider::Slider::new(rect, value), label }
    }
    pub fn mouse_clicked(&mut self, pos: [f32; 2], button: i32) -> bool {
        button == 0 && self.state.press(pos)
    }
    pub fn mouse_dragged(&mut self, x: f32, button: i32) -> bool {
        button == 0 && self.state.drag(x)
    }
    pub fn mouse_released(&mut self, button: i32) -> bool {
        button == 0 && self.state.release()
    }
    pub fn key_pressed(&mut self, key: &str) -> bool {
        match key {
            "key.keyboard.left" => self.state.key_left(),
            "key.keyboard.right" => self.state.key_right(),
            _ => false,
        }
    }
    /// Draw the background, handle and current caller-supplied label.
    pub fn render(&self, draw: &mut dyn mod_api::DrawContext, host: &dyn ClientHost) -> Result<(), mod_api::TextFormError> {
        let rect = self.state.rect();
        let width = host.text_width(&self.label)?;
        draw.gui_nine_slice("widget/slider", rect, u32::MAX);
        let track = (rect[2] - 8.0).max(0.0);
        let handle_x = rect[0] + (track * self.state.value() as f32).round();
        draw.gui_nine_slice("widget/slider_handle", [handle_x, rect[1], 8.0, rect[3]], u32::MAX);
        draw.gui_paint(&[mod_api::GuiDraw::Text {
            text: self.label.clone(), x: (rect[0] + rect[2] / 2.0 - width as f32 / 2.0) as i32,
            y: (rect[1] + (rect[3] - 8.0) / 2.0) as i32, color: u32::MAX, shadow: true,
        }])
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

// Share registration order and cancellation with the Fabric input callbacks.
pub use self::{AfterInit as Init, AFTER_INIT as INIT};
pub use crate::screen_input::{
    KeyPressedCallback as Key, KEY_PRESSED as KEY,
    CharTypedCallback as Char, CHAR_TYPED as CHAR,
    MousePressedCallback as Mouse, MOUSE_PRESSED as MOUSE,
    MouseReleasedCallback as Release, MOUSE_RELEASED as RELEASE,
    MouseDraggedCallback as Drag, MOUSE_DRAGGED as DRAG,
};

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
