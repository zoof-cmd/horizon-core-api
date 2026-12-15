//! Pawbound Companions addon for the mcfriend port.
mod borya_colors;
// TODO(port): reconnect companions and packets as their SDK ports are completed.
// mod companions;
// mod packets;

use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct BoryaColors;

#[mod_api::horizon_mod]
impl Hooks for BoryaColors {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        borya_colors::register(registrar);
    }
}
