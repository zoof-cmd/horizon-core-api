//! Item-model property and tint sources backed by the SDK's global client hooks.
use mod_api::ClientHost;
use std::sync::Arc;
use crate::pure::gui::IdClaims;
static RANGE_IDS: IdClaims = IdClaims::new();
static SELECT_IDS: IdClaims = IdClaims::new();
static TINT_IDS: IdClaims = IdClaims::new();

macro_rules! registration_event {
    ($alias:ident, $static:ident, $sdk:ident) => {
        pub type $alias = dyn Fn(&mod_api::RegistrationContext, &mut mod_api::$sdk<'_>) + Send + Sync;
        pub static $static: crate::pure::event::Event<$alias> = crate::pure::event::Event::new();
        impl crate::pure::event::Event<$alias> {
            pub fn register(&self, cb: impl Fn(&mod_api::RegistrationContext, &mut mod_api::$sdk<'_>) + Send + Sync + 'static) {
                self.register_arc(Arc::new(cb));
            }
        }
    };
}
macro_rules! value_event {
    ($alias:ident, $static:ident, $sdk:ident) => {
        pub type $alias = dyn Fn(&dyn ClientHost, &mut mod_api::$sdk<'_>) + Send + Sync;
        pub static $static: crate::pure::event::Event<$alias> = crate::pure::event::Event::new();
        impl crate::pure::event::Event<$alias> {
            pub fn register(&self, cb: impl Fn(&dyn ClientHost, &mut mod_api::$sdk<'_>) + Send + Sync + 'static) {
                self.register_arc(Arc::new(cb));
            }
        }
    };
}
registration_event!(RegisterRange, REGISTER_RANGE, RegisterRangeSelectItemModelPropertyEvent);
registration_event!(RegisterSelect, REGISTER_SELECT, RegisterSelectItemModelPropertyEvent);
registration_event!(RegisterTint, REGISTER_TINT, RegisterItemTintSourcesEvent);
value_event!(RangeCallback, RANGE, ItemModelRangePropertyEvent);
value_event!(SelectCallback, SELECT, ItemModelSelectPropertyEvent);
value_event!(ConditionCallback, CONDITION, ItemModelPropertyEvent);
value_event!(TintCallback, TINT, ItemTintSourceEvent);

/// Register a `range_dispatch` property and its per-stack evaluator.
pub fn register_range(id: &str, evaluator: impl Fn(&dyn ClientHost, &mut mod_api::ItemModelRangePropertyEvent<'_>) + Send + Sync + 'static) -> bool {
    if !RANGE_IDS.claim(id) { return false; }
    let registration_id = id.to_owned();
    REGISTER_RANGE.register(move |_, e| e.properties.push(registration_id.clone()));
    let id = id.to_owned();
    RANGE.register(move |host, e| { if e.property == id { evaluator(host, e); } });
    true
}
/// Register a `select` property and its per-stack evaluator.
pub fn register_select(id: &str, evaluator: impl Fn(&dyn ClientHost, &mut mod_api::ItemModelSelectPropertyEvent<'_>) + Send + Sync + 'static) -> bool {
    if !SELECT_IDS.claim(id) { return false; }
    let registration_id = id.to_owned();
    REGISTER_SELECT.register(move |_, e| e.properties.push(registration_id.clone()));
    let id = id.to_owned();
    SELECT.register(move |host, e| { if e.property == id { evaluator(host, e); } });
    true
}
/// Register an item tint source and its per-stack evaluator.
pub fn register_tint(id: &str, evaluator: impl Fn(&dyn ClientHost, &mut mod_api::ItemTintSourceEvent<'_>) + Send + Sync + 'static) -> bool {
    if !TINT_IDS.claim(id) { return false; }
    let registration_id = id.to_owned();
    REGISTER_TINT.register(move |_, e| e.sources.push(registration_id.clone()));
    let id = id.to_owned();
    TINT.register(move |host, e| { if e.source == id { evaluator(host, e); } });
    true
}
