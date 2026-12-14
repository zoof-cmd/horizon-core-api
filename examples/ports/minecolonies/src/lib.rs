//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use minecolonies_colony;
pub use minecolonies_data;
pub use minecolonies_quests;
pub use minecolonies_research;

mod registry;

#[derive(Default)]
struct MineColonies;

#[mod_api::horizon_mod]
impl mod_api::Hooks for MineColonies {
    fn blocks(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::BlocksEvent<'_>) {
        registry::blocks(event);
    }
    fn items(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::ItemsEvent<'_>) {
        registry::items(event);
    }
}
