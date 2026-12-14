//! Just Enough Items for Horizon, moved onto Horizon Core API.

use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct JeiHorizon;

#[mod_api::horizon_mod]
impl Hooks for JeiHorizon {
    fn register(&self, _r: &mut dyn Registrar, _cx: &RegistrationContext) {}
}
