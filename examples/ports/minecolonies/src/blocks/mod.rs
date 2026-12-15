mod gates;
mod composted_dirt;

pub(crate) fn configure_gate(block: &mut mod_api::Block) {
    gates::configure(block);
}

pub(crate) fn register(registrar: &mut dyn mod_api::Registrar) {
    gates::register(registrar);
    composted_dirt::register(registrar);
}
