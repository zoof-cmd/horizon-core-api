mod gates;

pub(crate) fn register(registrar: &mut dyn mod_api::Registrar) {
    gates::register(registrar);
}
