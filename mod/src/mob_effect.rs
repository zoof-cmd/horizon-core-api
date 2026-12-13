//! Server callbacks for content-defined mob effects.
use crate::pure::event::Event;
use mod_api::*;
use std::sync::{Arc, Mutex};

/// Effect attribute definitions. Call `register` after building to bind them
/// to an SDK effect key for automatic lifecycle reconciliation.
#[derive(Default)]
pub struct MobEffect {
    attributes: Vec<(String, Identifier, f64, AttributeOperation)>,
}
impl MobEffect {
    /// Bind a definition once during registration, before worlds load.
    pub fn register(self, effect: EffectKey) -> Result<(), &'static str> {
        let mut definitions = DEFINITIONS.lock().unwrap_or_else(|e| e.into_inner());
        if definitions.iter().any(|(key, _)| *key == effect) {
            return Err("effect already registered");
        }
        definitions.push((effect, Arc::new(self)));
        Ok(())
    }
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

static DEFINITIONS: Mutex<Vec<(EffectKey, Arc<MobEffect>)>> = Mutex::new(Vec::new());
// `None` requests restoration of all present registered effects after load.
static PENDING: Mutex<Vec<(EntityRef, Option<EffectKey>, u8)>> = Mutex::new(Vec::new());
// Active effects need checking as the SDK can promote a hidden effect without
// posting Added or Expired. Values are the amplifier last applied.
static ACTIVE: Mutex<Vec<(EntityRef, EffectKey, i32, LevelRef)>> = Mutex::new(Vec::new());

pub(crate) fn schedule(entity: EntityRef, effect: Option<EffectKey>) {
    let definitions = DEFINITIONS.lock().unwrap_or_else(|e| e.into_inner());
    if definitions.is_empty() || effect.is_some_and(|effect| !definitions.iter().any(|(key, _)| *key == effect)) {
        return;
    }
    drop(definitions);
    let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    if !pending.iter().any(|(old, key, _)| *old == entity && *key == effect) {
        pending.push((entity, effect, 0));
    }
}

/// Effects may be cancelled by other mods after our hook returns; inspect the
/// final live list at level tick end rather than guessing from an event.
pub(crate) fn reconcile(host: &mut dyn ServerHost, level: LevelRef) {
    let active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for (entity, effect, _, at) in active {
        if at == level { schedule(entity, Some(effect)); }
    }
    let pending = std::mem::take(&mut *PENDING.lock().unwrap_or_else(|e| e.into_inner()));
    let definitions = DEFINITIONS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut retry = Vec::new();
    for (entity, requested, age) in pending {
        if entity.level(host) != Some(level) {
            retry.push((entity, requested, age));
            continue;
        }
        let Some(living) = host.living(entity) else { continue };
        let Some(effects) = living.effects(host) else {
            retry.push((entity, requested, age));
            continue;
        };
        for (key, definition) in &definitions {
            if requested.is_some_and(|requested| requested != *key) { continue; }
            let amplifier = effects.iter().find(|effect| effect.id == *key).map(|effect| effect.amplifier);
            match crate::pure::effect_modifiers::reconciliation(amplifier) {
                crate::pure::effect_modifiers::Reconciliation::Apply(amplifier) => {
                    let old = ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).iter()
                        .find(|(who, effect, _, at)| *who == entity && *effect == *key && *at == level)
                        .map(|(_, _, amplifier, _)| *amplifier);
                    if old != Some(amplifier) {
                        definition.apply_attribute_modifiers(host, living, amplifier);
                        let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
                        active.retain(|(who, effect, _, _)| *who != entity || *effect != *key);
                        active.push((entity, *key, amplifier, level));
                    }
                }
                crate::pure::effect_modifiers::Reconciliation::Remove if requested.is_some() => {
                    definition.remove_attribute_modifiers(host, living);
                    ACTIVE.lock().unwrap_or_else(|e| e.into_inner())
                        .retain(|(who, effect, _, _)| *who != entity || *effect != *key);
                }
                _ => {}
            }
        }
    }
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).extend(retry);
}

pub(crate) fn forget(entity: EntityRef) {
    ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).retain(|(who, _, _, _)| *who != entity);
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).retain(|(who, _, _)| *who != entity);
}

/// Leave notifications run after the entity becomes unavailable.
pub(crate) fn forget_left(level: LevelRef, id: u32) {
    let removed: Vec<_> = ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).iter()
        .filter(|(who, _, _, at)| *at == level && who.id() == id)
        .map(|(who, _, _, _)| *who).collect();
    for entity in removed { forget(entity); }
}

pub(crate) fn forget_level(level: LevelRef) {
    let removed: Vec<_> = ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).iter()
        .filter(|(_, _, _, at)| *at == level).map(|(who, _, _, _)| *who).collect();
    for entity in removed { forget(entity); }
}
/// Bound pending work for entities that unloaded or whose join was cancelled.
pub(crate) fn age_pending() {
    let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    pending.retain_mut(|(_, _, age)| { *age = age.saturating_add(1); *age <= 2 });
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
