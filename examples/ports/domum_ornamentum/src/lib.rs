//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use domum_ornamentum;
pub use structurize_blueprint_domum;

mod registry;

#[derive(Default)]
struct DomumOrnamentum;

#[mod_api::horizon_mod]
impl mod_api::Hooks for DomumOrnamentum {
    fn blocks(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::BlocksEvent<'_>) {
        registry::blocks(event);
    }
    fn items(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::ItemsEvent<'_>) {
        registry::items(event);
    }
}
