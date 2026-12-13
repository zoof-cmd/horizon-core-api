//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use blockui;

#[derive(Default)]
struct BlockUi;

#[mod_api::horizon_mod]
impl mod_api::Hooks for BlockUi {}
