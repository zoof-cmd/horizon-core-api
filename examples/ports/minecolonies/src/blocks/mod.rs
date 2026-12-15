mod gates;
mod composted_dirt;
mod half_hut;

pub(crate) fn configure_half_hut(block: &mut mod_api::Block) {
    half_hut::configure(block);
}

pub(crate) fn configure_gate(block: &mut mod_api::Block) {
    gates::configure(block);
}

pub(crate) fn register(registrar: &mut dyn mod_api::Registrar) {
    gates::register(registrar);
    composted_dirt::register(registrar);
}
