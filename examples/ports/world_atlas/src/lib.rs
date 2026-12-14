use mod_api::Hooks;

#[derive(Default)]
struct Atlas;

#[mod_api::horizon_mod]
impl Hooks for Atlas {}
