//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use structurize_blueprint;
pub use structurize_packs;
pub use structurize_placement;

mod build_tool;
mod commands;
mod migration;
mod packs;
mod placement;
mod registry;

#[derive(Default)]
struct Structurize;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Structurize {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        build_tool::register(r);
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
