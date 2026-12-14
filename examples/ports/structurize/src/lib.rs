//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use structurize_blueprint;
pub use structurize_packs;
pub use structurize_placement;

mod registry;

#[derive(Default)]
struct Structurize;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Structurize {
    fn blocks(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::BlocksEvent<'_>) {
        registry::blocks(event);
    }
    fn items(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::ItemsEvent<'_>) {
        registry::items(event);
    }
}
