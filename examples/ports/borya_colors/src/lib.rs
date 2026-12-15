//! Pawbound Companions addon for the mcfriend port.
mod borya_colors;
mod client;
mod companions;
mod packets;

use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct BoryaColors;

#[mod_api::horizon_mod]
impl Hooks for BoryaColors {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        borya_colors::register(registrar);
        companions::dialogue::register();
        companions::manager::register();
        companions::social_engine::register(registrar);
        packets::register(registrar).expect("borya_colors payload registration");
        client::naming::register();
        client::dialogue_hud::register();
        eprintln!("borya_colors: loaded");
    }

    fn register_commands(&self, _: &mut dyn mod_api::ServerHost, event: &mut mod_api::RegisterCommandsEvent<'_>) {
        companions::buddy_commands::register(event);
    }

    fn run_mod_command(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
        companions::buddy_commands::run(host, event)
    }
}
