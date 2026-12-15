//! Registration-only first stage of the borya_colors port.
//! Pawbound Companions addon for mod Боря (mcfriend).
mod borya_colors;
mod companions;
mod packets;

use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct BoryaColors;

#[mod_api::horizon_mod]
impl Hooks for BoryaColors {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        borya_colors::register(registrar);
        companions::register(registrar);
        packets::register(registrar).expect("borya_colors payload registration");
        tracing::info!("borya_colors: loaded");
    }
}
