mod gates;

pub(crate) fn configure_gate(block: &mut mod_api::Block) {
    gates::configure(block);
}

pub(crate) fn register(registrar: &mut dyn mod_api::Registrar) {
    gates::register(registrar);
}
