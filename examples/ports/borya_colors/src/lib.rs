//! Pawbound Companions addon for the mcfriend port.
mod borya_colors;
mod companions;
// TODO(port): reconnect packets as their SDK port is completed.
// mod packets;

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
    }
}
