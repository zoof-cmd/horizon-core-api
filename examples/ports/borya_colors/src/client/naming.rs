//! First-join naming screen, driven by the server's Naming packet.
use crate::companions::{buddy_packets, names};
use horizon_core_api::fabric::{ClientPlayConnectionEvents, ClientTickEvents};
use horizon_core_api::screens::{self, Screen};
use mod_api::client::widgets::{Button, Outcome, TextField, WidgetId, Widgets};
use mod_api::{ClientHost, Flow, GuiDraw, Text};
use std::sync::Mutex;

const ID: &str = "borya_colors";
const EN: &[&str] = &[
    "Milo", "Pepper", "Bean", "Pixel", "Clover", "Loki", "Mochi", "Sunny", "Peach", "Ash", "Bagel",
    "Fig",
];
const RU: &[&str] = &[
    "Риччи",
    "Мурсик",
    "Кузя",
    "Плюш",
    "Марсик",
    "Локи",
    "Пиксель",
    "Тиша",
    "Персик",
    "Уголёк",
    "Бублик",
    "Финик",
];
const UK: &[&str] = &[
    "Річі",
    "Мурчик",
    "Кузько",
    "Плюш",
    "Марсик",
    "Локі",
    "Піксель",
    "Тишко",
    "Персик",
    "Вуглик",
    "Бублик",
    "Фінік",
];

#[derive(Default)]
struct Shared {
    required: bool,
    message: String,
    send: Option<String>,
    waiting: bool,
    generation: u64,
}
static SHARED: Mutex<Shared> = Mutex::new(Shared {
    required: false,
    message: String::new(),
    send: None,
    waiting: false,
    generation: 0,
});

pub fn register() {
    screens::register(ID, NamingScreen::default());
    ClientPlayConnectionEvents::DISCONNECT.register(|host, _| {
        let mut shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        shared.required = false;
        shared.waiting = false;
        shared.send = None;
        shared.message.clear();
        shared.generation = shared.generation.wrapping_add(1);
        let _ = buddy_packets::take_naming();
        screens::close(host, ID);
    });
    ClientTickEvents::END_CLIENT_TICK.register(|host| {
        if let Some(packet) = buddy_packets::take_naming() {
            let mut state = SHARED.lock().unwrap_or_else(|e| e.into_inner());
            state.required = packet.required;
            state.message = packet.message;
            state.waiting = false;
            if !state.required {
                state.send = None;
                state.generation = state.generation.wrapping_add(1);
                screens::close(host, ID);
            }
        }
        let (required, send) = {
            let mut state = SHARED.lock().unwrap_or_else(|e| e.into_inner());
            (state.required, state.send.take())
        };
        if required && host.mod_screen() != Some(ID) {
            // Opening is retried while another screen is active.
            let _ = screens::open(host, ID);
        }
        if let Some(name) = send {
            if let Err(error) = buddy_packets::send_name(host, name) {
                eprintln!("borya_colors: name packet failed: {error}");
                SHARED.lock().unwrap_or_else(|e| e.into_inner()).message =
                    "borya_colors.naming.invalid".into();
                SHARED.lock().unwrap_or_else(|e| e.into_inner()).waiting = false;
            }
        }
    });
}

#[derive(Default)]
struct NamingScreen {
    widgets: Widgets,
    input: Option<WidgetId>,
    suggest: Option<WidgetId>,
    confirm: Option<WidgetId>,
    rect: [f32; 4],
    suggestion: usize,
    generation: u64,
}

impl NamingScreen {
    fn prepare(&mut self, host: &dyn ClientHost, rect: [f32; 4]) {
        let generation = SHARED.lock().unwrap_or_else(|e| e.into_inner()).generation;
        if self.input.is_some() && self.rect == rect && self.generation == generation {
            return;
        }
        let old = if self.generation == generation {
            self.input
                .and_then(|id| self.widgets.text_field(id))
                .map(|field| field.value().to_owned())
                .unwrap_or_default()
        } else {
            String::new()
        };
        self.generation = generation;
        let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
        let mut widgets = Widgets::new();
        let mut field = TextField::new([x - 130.0, y - 15.0, 260.0, 24.0], 24);
        field.message = host
            .text_string(&Text::translate("borya_colors.naming.input", vec![]))
            .unwrap_or_default();
        field.set_value(&old);
        let input = widgets.add_text_field(field);
        let suggest = widgets.add_button(Button::new(
            [x - 130.0, y + 22.0, 124.0, 22.0],
            Text::translate("borya_colors.naming.suggest", vec![]),
        ));
        let confirm = widgets.add_button(Button::new(
            [x + 6.0, y + 22.0, 124.0, 22.0],
            Text::translate("borya_colors.naming.confirm", vec![]),
        ));
        widgets.set_focus(host, Some(input));
        self.widgets = widgets;
        self.input = Some(input);
        self.suggest = Some(suggest);
        self.confirm = Some(confirm);
        self.rect = rect;
        self.update_confirm();
    }

    fn update_confirm(&mut self) {
        let valid = !SHARED.lock().unwrap_or_else(|e| e.into_inner()).waiting
            && self
                .input
                .and_then(|id| self.widgets.text_field(id))
                .is_some_and(|field| names::valid(field.value()));
        if let Some(button) = self.confirm.and_then(|id| self.widgets.button_mut(id)) {
            button.active = valid;
        }
    }

    fn outcome(&mut self, host: &dyn ClientHost, outcome: Outcome) -> Flow {
        match outcome {
            Outcome::Pressed(id) if Some(id) == self.suggest => {
                let language = host.client_session().client_language().unwrap_or_default();
                let options = match language.as_str() {
                    "ru_ru" => RU,
                    "uk_ua" => UK,
                    _ => EN,
                };
                let name = options[self.suggestion % options.len()];
                self.suggestion += 1;
                if let Some(field) = self.input.and_then(|id| self.widgets.text_field_mut(id)) {
                    field.set_value(name);
                }
                self.widgets.set_focus(host, self.input);
                self.update_confirm();
            }
            Outcome::Pressed(id) if Some(id) == self.confirm => self.submit(),
            Outcome::Submitted(id) if Some(id) == self.input => self.submit(),
            Outcome::Changed(_) => self.update_confirm(),
            _ => {}
        }
        if outcome.handled() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn submit(&mut self) {
        let Some(value) = self
            .input
            .and_then(|id| self.widgets.text_field(id))
            .map(|field| field.value())
        else {
            return;
        };
        if !names::valid(value) {
            return;
        }
        let mut shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        if !shared.waiting {
            shared.send = Some(names::normalize(value));
            shared.waiting = true;
            shared.message = "borya_colors.naming.meeting".into();
            if let Some(button) = self.confirm.and_then(|id| self.widgets.button_mut(id)) {
                button.active = false;
            }
        }
    }
}

impl Screen for NamingScreen {
    fn init(&mut self, host: &dyn ClientHost, event: &mut mod_api::ScreenInitPostEvent<'_>) {
        self.prepare(host, event.screen.rect);
    }
    fn render(&mut self, host: &dyn ClientHost, event: &mut mod_api::ScreenRenderPostEvent<'_>) {
        self.prepare(host, event.screen.rect);
        self.update_confirm();
        let rect = event.screen.rect;
        let (x, y) = (
            (rect[0] + rect[2] / 2.0) as i32,
            (rect[1] + rect[3] / 2.0) as i32,
        );
        let status = SHARED
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .message
            .clone();
        let label = |key: &str| Text::translate(key, vec![]);
        let status = if status.starts_with("borya_colors.naming.") {
            label(&status)
        } else {
            Text::literal(status)
        };
        let lines = [
            (
                label("borya_colors.naming.heading"),
                y - 65,
                0xffff_ffff,
                true,
            ),
            (
                label("borya_colors.naming.description"),
                y - 44,
                0xffaa_aaaa,
                true,
            ),
            (
                label("borya_colors.naming.length"),
                y - 28,
                0xffa0_a0a0,
                false,
            ),
            (status, y + 56, 0xffff_ff55, true),
        ];
        // TODO(Fork): restore the original "protected" label only after player
        // damage protection is actually implemented.
        for (text, y, color, centered) in lines {
            let left = if centered {
                x - host.text_width(&text).unwrap_or(0) / 2
            } else {
                x - 130
            };
            let _ = event.draw.gui_paint(&[GuiDraw::Text {
                text,
                x: left,
                y,
                color,
                shadow: true,
            }]);
        }
        let _ = self.widgets.draw(event.draw, host, event.screen.mouse);
    }
    fn key_pressed(
        &mut self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if event.key == "key.keyboard.escape" {
            return Flow::Cancel;
        }
        let outcome = self.widgets.key_pressed(host, event.key, event.modifiers);
        self.outcome(host, outcome)
    }
    fn char_typed(
        &mut self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        let outcome = self.widgets.char_typed(host, event.c);
        self.outcome(host, outcome)
    }
    fn mouse_clicked(
        &mut self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        let outcome =
            self.widgets
                .mouse_pressed(host, event.screen.mouse, event.button, event.modifiers);
        self.outcome(host, outcome)
    }
    fn mouse_released(
        &mut self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        let outcome = self.widgets.mouse_released(event.button);
        self.outcome(host, outcome)
    }
    fn mouse_dragged(
        &mut self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        let outcome = self
            .widgets
            .mouse_dragged(host, event.screen.mouse, event.button);
        self.outcome(host, outcome)
    }
}
