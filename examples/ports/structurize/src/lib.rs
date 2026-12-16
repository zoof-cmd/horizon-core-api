//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use structurize_blueprint;
pub use structurize_packs;
pub use structurize_placement;

pub mod build_tool;
mod build_tool_item;
pub mod block_item_registry;
mod build_tool_client;
mod commands;
mod migration;
mod packs;
mod placement;
mod registry;
mod resource_rules;

/// Existing server adapters needed by a colony's incremental structure job.
pub mod builder_bridge {
    pub use super::placement::{parse_state, ServerWorld};
    pub use super::resource_rules::ResourceRules;
}

#[derive(Default)]
struct Structurize;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Structurize {
    fn right_click_block(
        &self,
        host: mod_api::HostSide<'_>,
        event: &mut mod_api::RightClickBlockEvent<'_>,
    ) -> mod_api::Flow {
        build_tool_client::click_block(host, event)
    }
    fn right_click_item(
        &self,
        host: mod_api::HostSide<'_>,
        event: &mut mod_api::RightClickItemEvent<'_>,
    ) -> mod_api::Flow {
        build_tool_client::click_air(host, event)
    }
    fn client_tick_pre(
        &self,
        host: &mut dyn mod_api::ClientHost,
        _: &mut mod_api::ClientTickPreEvent,
    ) {
        build_tool_client::tick(host);
    }
    fn client_level_unload(
        &self,
        _: &mut dyn mod_api::ClientHost,
        _: &mut mod_api::ClientLevelUnloadEvent<'_>,
    ) {
        build_tool_client::clear();
    }
    fn submit_custom_geometry(
        &self,
        _: &dyn mod_api::ClientHost,
        event: &mut mod_api::SubmitCustomGeometryEvent<'_>,
    ) {
        build_tool_client::draw_preview(event);
    }
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        build_tool::register(r);
        build_tool_item::register(r);
    }
    fn blocks(&self, context: &mod_api::RegistrationContext, event: &mut mod_api::BlocksEvent<'_>) {
        packs::set_mods(context.mods().ids().map(str::to_owned).collect());
        registry::blocks(event);
    }
    fn items(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::ItemsEvent<'_>) {
        registry::items(event);
    }
    fn add_server_reload_listeners(
        &self,
        _: &dyn mod_api::Host,
        event: &mut mod_api::AddServerReloadListenersEvent<'_>,
    ) {
        packs::register(event);
    }
    fn server_stopped(&self, _: &mut dyn mod_api::ServerHost, _: &mut mod_api::ServerStoppedEvent) {
        packs::clear();
    }
    fn register_commands(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::RegisterCommandsEvent<'_>,
    ) {
        commands::register(event);
    }
    fn run_mod_command(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::RunModCommandEvent<'_>,
    ) -> mod_api::Flow {
        commands::run(host, event)
    }
}
