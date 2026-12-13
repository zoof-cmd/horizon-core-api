//! Item-scoped ability rules, called where the SDK checks the named action.
use mod_api::{CanPerformActionEvent, Host, ItemPart, Registrar};

pub use crate::pure::abilities::{ItemAbility, ItemAbilities, ToolActions};

type Rule = dyn Fn(&dyn Host, &mut CanPerformActionEvent<'_>) + Send + Sync;
struct AbilityPart(Box<Rule>);
#[mod_api::horizon_part]
impl ItemPart for AbilityPart {
    fn can_perform_action(&self, host: &dyn Host, event: &mut CanPerformActionEvent<'_>) {
        (self.0)(host, event);
    }
}

/// Attach a rule to an item during registration. The event starts with vanilla's answer.
pub fn register(
    registrar: &mut dyn Registrar,
    item: &str,
    rule: impl Fn(&dyn Host, &mut CanPerformActionEvent<'_>) + Send + Sync + 'static,
) {
    let key = registrar.item_key(item);
    registrar.item_part(key, AbilityPart(Box::new(rule)));
}
