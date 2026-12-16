mod tooltips;
mod food;
pub(crate) mod hut;
mod gates;
mod goggles;
mod crop;
mod armor;
mod bottle;
mod colony_tools;
mod raider_eggs;
mod compost;
mod scroll_highlight;
mod ancient_tome;
mod chief_sword;
pub(crate) mod scrolls;
pub(crate) mod adventure_token;
pub(crate) mod bread;

pub(crate) fn configure_crop(block: &mut mod_api::Block) {
    crop::configure(block);
}

pub(crate) fn configure_farmland(block: &mut mod_api::Block, flooded: bool) {
    crop::configure_farmland(block, flooded);
}

pub(crate) fn configure_armor(item: &mut mod_api::Item, id: &str) {
    armor::configure(item, id);
}

pub(crate) fn register(registrar: &mut dyn mod_api::Registrar) {
    tooltips::register(registrar);
    food::register(registrar);
    hut::register(registrar);
    gates::register(registrar);
    goggles::register(registrar);
    crop::register(registrar);
    bottle::register(registrar);
    colony_tools::register(registrar);
    raider_eggs::register(registrar);
    compost::register(registrar);
    ancient_tome::register(registrar);
    chief_sword::register(registrar);
    scrolls::register(registrar);
    adventure_token::register(registrar);
}
