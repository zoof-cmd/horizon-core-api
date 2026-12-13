//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use minecolonies_colony;
pub use minecolonies_data;
pub use minecolonies_quests;
pub use minecolonies_research;

#[derive(Default)]
struct MineColonies;

#[mod_api::horizon_mod]
impl mod_api::Hooks for MineColonies {}
