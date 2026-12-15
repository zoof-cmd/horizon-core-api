mod tooltips;
mod gates;
mod goggles;

pub(crate) fn register(registrar: &mut dyn mod_api::Registrar) {
    tooltips::register(registrar);
    gates::register(registrar);
    goggles::register(registrar);
}
