//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use structurize_blueprint;
pub use structurize_packs;
pub use structurize_placement;

#[derive(Default)]
struct Structurize;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Structurize {}
