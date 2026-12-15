mod tooltips;

pub(crate) fn register(registrar: &mut dyn mod_api::Registrar) {
    tooltips::register(registrar);
}
