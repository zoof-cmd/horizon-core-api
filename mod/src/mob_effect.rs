//! Server callbacks for content-defined mob effects.
use crate::pure::event::Event;
use mod_api::*;
use std::sync::Arc;

pub type TickDecision = dyn Fn(&dyn Host, &mut ShouldApplyEffectTickThisTickEvent) + Send + Sync;
pub static SHOULD_APPLY_EFFECT_TICK_THIS_TICK: Event<TickDecision> = Event::new();
impl Event<TickDecision> {
    pub fn register(&self, callback: impl Fn(&dyn Host, &mut ShouldApplyEffectTickThisTickEvent) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
pub type ApplyTick = dyn Fn(&dyn Host, &mut ApplyEffectTickEvent<'_>) + Send + Sync;
pub static APPLY_EFFECT_TICK: Event<ApplyTick> = Event::new();
impl Event<ApplyTick> {
    pub fn register(&self, callback: impl Fn(&dyn Host, &mut ApplyEffectTickEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
pub type EffectStarted = dyn Fn(&mut dyn ServerHost, &mut MobEffectAddedEvent) + Send + Sync;
pub static ON_EFFECT_STARTED: Event<EffectStarted> = Event::new();
impl Event<EffectStarted> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mut MobEffectAddedEvent) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
