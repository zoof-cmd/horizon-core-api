//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use blockui;
pub mod runtime;
pub use runtime::{
    ClickEvent, WindowError, active_xml, close_xml, open_xml, open_xml_with_handler,
};

#[derive(Default)]
struct BlockUi;

#[mod_api::horizon_mod]
impl mod_api::Hooks for BlockUi {
    fn input_key(
        &self,
        host: &mut dyn mod_api::ClientHost,
        event: &mut mod_api::InputKeyEvent<'_>,
    ) {
        runtime::dev_input(host, event);
    }

    fn client_tick_pre(
        &self,
        host: &mut dyn mod_api::ClientHost,
        event: &mut mod_api::ClientTickPreEvent,
    ) {
        runtime::tick(host, event);
    }

    fn screen_render_post(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenRenderPostEvent<'_>,
    ) {
        runtime::render(host, event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> mod_api::Flow {
        runtime::click(host, event)
    }
}
