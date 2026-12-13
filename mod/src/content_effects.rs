//! Runtime callbacks for data-driven enchantment and consumable effects.
use crate::pure::event::Event;
use mod_api::{ConsumeEffectEvent, EnchantEffectEvent, ServerHost};
use std::sync::Arc;

pub type EnchantmentEffect = dyn Fn(&mut dyn ServerHost, &mut EnchantEffectEvent<'_>) + Send + Sync;
pub static ENCHANT_EFFECT: Event<EnchantmentEffect> = Event::new();
impl Event<EnchantmentEffect> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mut EnchantEffectEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
pub type ConsumeEffect = dyn Fn(&mut dyn ServerHost, &mut ConsumeEffectEvent<'_>) + Send + Sync;
pub static CONSUME_EFFECT: Event<ConsumeEffect> = Event::new();
impl Event<ConsumeEffect> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mut ConsumeEffectEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
