//! Trigger matching and stat updates stay in the engine.
use mod_api::{Identifier, PlayerRef, Registrar, ServerHost, StatType, TriggerCriterionError};
pub use mod_api::CriterionTest;
use std::sync::Arc;

pub struct CriteriaTriggers;
pub struct SimpleCriterionTrigger(Identifier);
pub use SimpleCriterionTrigger as CriterionTrigger;
impl CriteriaTriggers {
    /// The SDK resolves the id against loaded criteria when fired.
    pub fn register(id: Identifier) -> SimpleCriterionTrigger { SimpleCriterionTrigger(id) }
}
impl SimpleCriterionTrigger {
    /// Success means reached, not necessarily granted.
    pub fn trigger(&self, host: &mut dyn ServerHost, player: PlayerRef, predicate: Arc<dyn CriterionTest>)
        -> Result<(), TriggerCriterionError>
    {
        player.trigger_criterion(host, &self.0, predicate)
    }
}

pub struct Stats;
impl Stats {
    pub fn register(r: &mut dyn Registrar, id: &str) -> Result<(), String> {
        r.register_custom_stat(id)
    }
    pub fn award_custom(host: &mut dyn ServerHost, player: PlayerRef, id: &str, amount: i32) -> bool {
        player.award_stat(host, StatType::Custom, id, amount)
    }
}

pub trait PlayerProgress {
    /// Current advancement JSON, including criteria and completion flags.
    fn get_advancements(self, host: &dyn ServerHost) -> Option<String>;
}
impl PlayerProgress for PlayerRef {
    fn get_advancements(self, host: &dyn ServerHost) -> Option<String> {
        self.advancements(host)
    }
}
