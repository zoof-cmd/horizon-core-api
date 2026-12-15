mod tooltips;
mod food;
mod hut;
mod gates;
mod goggles;
pub(crate) mod adventure_token;
pub(crate) mod bread;

pub(crate) fn register(registrar: &mut dyn mod_api::Registrar) {
    tooltips::register(registrar);
    food::register(registrar);
    hut::register(registrar);
    gates::register(registrar);
    goggles::register(registrar);
    adventure_token::register(registrar);
}
