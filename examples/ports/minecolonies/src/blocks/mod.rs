mod gates;
mod composted_dirt;
mod half_hut;
mod named_grave;
mod barrel;
pub(crate) mod barrel_be;
mod grave;
mod hut;

pub(crate) fn reject_hut_offhand(host: &dyn mod_api::ClientHost, event: &mod_api::RightClickBlockEvent<'_>) -> bool {
    hut::reject_offhand(host, event)
}

pub(crate) fn hut_break_speed(host: mod_api::HostSide<'_>, event: &mut mod_api::PlayerBreakSpeedEvent) -> mod_api::Flow {
    hut::break_speed(host, event)
}

pub(crate) fn configure_hut(block: &mut mod_api::Block, graveyard: bool) {
    hut::configure(block, graveyard);
}

pub(crate) fn configure_grave(block: &mut mod_api::Block) {
    grave::configure(block);
}

pub(crate) fn configure_barrel(block: &mut mod_api::Block) {
    barrel::configure(block);
}

pub(crate) fn configure_named_grave(block: &mut mod_api::Block) {
    named_grave::configure(block);
}

pub(crate) fn configure_half_hut(block: &mut mod_api::Block) {
    half_hut::configure(block);
}

pub(crate) fn configure_gate(block: &mut mod_api::Block) {
    gates::configure(block);
}

pub(crate) fn register(registrar: &mut dyn mod_api::Registrar) {
    gates::register(registrar);
    composted_dirt::register(registrar);
    named_grave::register(registrar);
    barrel::register(registrar);
    barrel_be::register_recipes(registrar);
    grave::register(registrar);
    half_hut::register(registrar);
    hut::register(registrar);
}
