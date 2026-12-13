//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

#[derive(Default)]
struct DomumOrnamentum;

#[mod_api::horizon_mod]
impl mod_api::Hooks for DomumOrnamentum {}
