//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use blockui;
pub mod runtime;
pub use runtime::{
    ClickEvent, WindowError, active_xml, close_xml, input_text, open_xml, open_xml_with_handler,
    dropdown_selected, set_dropdown_options, set_list_data_provider, set_list_rows,
    set_text, set_text_component, set_visible, ListDataProvider, ListRow,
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

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> mod_api::Flow {
        runtime::mouse_released(host, event)
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>,
    ) -> mod_api::Flow {
        runtime::mouse_dragged(host, event)
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenMouseScrolledPreEvent<'_>,
    ) -> mod_api::Flow {
        runtime::mouse_scrolled(host, event)
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenKeyPressedPreEvent<'_>,
    ) -> mod_api::Flow {
        runtime::key_pressed(host, event)
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::ScreenCharTypedPreEvent<'_>,
    ) -> mod_api::Flow {
        runtime::char_typed(host, event)
    }
}
