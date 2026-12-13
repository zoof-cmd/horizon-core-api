//! Server callbacks for content-defined mob effects.
use crate::pure::event::Event;
use mod_api::*;
use std::sync::Arc;

/// Explicit attribute-modifier facade. The SDK does not attach these definitions
/// to effects, so callers must apply and remove them at their own lifecycle boundaries.
#[derive(Default)]
pub struct MobEffect {
    attributes: Vec<(String, Identifier, f64, AttributeOperation)>,
}
impl MobEffect {
    pub fn add_attribute_modifier(
        &mut self, attribute: impl Into<String>, id: Identifier, amount: f64, operation: AttributeOperation,
    ) -> Result<&mut Self, &'static str> {
        if !amount.is_finite() { return Err("non-finite modifier"); }
        let attribute = attribute.into();
        if self.attributes.iter().any(|(a, existing, _, _)| a == &attribute && existing == &id) {
            return Err("duplicate attribute modifier");
        }
        self.attributes.push((attribute, id, amount, operation));
        Ok(self)
    }
    /// Applies transient, amplifier-scaled modifiers. The returned count is the
    /// number accepted by the host; a missing attribute or stale holder is refused.
    pub fn apply_attribute_modifiers(&self, host: &mut dyn ServerHost, entity: LivingRef, amplifier: i32) -> usize {
        self.attributes.iter().filter(|(attribute, id, amount, op)| {
            let Some(amount) = crate::pure::effect_modifiers::scaled_amount(*amount, amplifier) else { return false };
            entity.replace_attribute_modifier(host, attribute, AttributeModifier::new(id.clone(), amount, *op), ModifierLifetime::Transient)
        }).count()
    }
    /// Removes these modifier IDs; callers must do so only after removal actually succeeds.
    pub fn remove_attribute_modifiers(&self, host: &mut dyn ServerHost, entity: LivingRef) -> usize {
        self.attributes.iter().filter(|(attribute, id, _, _)| entity.remove_attribute_modifier(host, attribute, id)).count()
    }
}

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
