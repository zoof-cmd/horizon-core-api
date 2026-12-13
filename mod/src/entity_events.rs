//! Server living-entity lifecycle callbacks.
use crate::pure::event::Event;
use mod_api::{LivingDeathEvent, LivingDeathPostEvent, ServerHost};
use std::sync::Arc;

/// Return false to prevent death. Cancellation does not restore health.
pub type AllowDeath = dyn Fn(&mut dyn ServerHost, &mut LivingDeathEvent<'_>) -> bool + Send + Sync;
pub static ALLOW_DEATH: Event<AllowDeath> = Event::new();
impl Event<AllowDeath> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mut LivingDeathEvent<'_>) -> bool + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

pub type AfterDeath = dyn Fn(&mut dyn ServerHost, &mut LivingDeathPostEvent<'_>) + Send + Sync;
pub static AFTER_DEATH: Event<AfterDeath> = Event::new();
impl Event<AfterDeath> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mut LivingDeathPostEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
