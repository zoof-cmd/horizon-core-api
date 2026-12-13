//! Server living-entity lifecycle callbacks.
use crate::pure::event::Event;
use mod_api::{LivingDeathEvent, LivingDeathPostEvent, ServerHost};
use std::sync::Arc;

/// SDK notices can describe entities or players that have already left.
pub struct TrackingArgs<'a> {
    pub host: &'a mut dyn ServerHost,
    pub player: u128,
    pub name: &'a str,
    pub entity: u32,
    pub uuid: u128,
    pub kind: &'a str,
}
pub type Tracking = dyn Fn(&mut TrackingArgs<'_>) + Send + Sync;
pub static START_TRACKING: Event<Tracking> = Event::new();
pub static STOP_TRACKING: Event<Tracking> = Event::new();
impl Event<Tracking> {
    pub fn register(&self, callback: impl Fn(&mut TrackingArgs<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

/// None passes to the next callback; Some(true/false) allows or denies sleep.
pub type AllowSleeping = dyn Fn(&mut dyn ServerHost, &mut mod_api::CanPlayerSleepEvent<'_>) -> Option<bool> + Send + Sync;
pub static ALLOW_SLEEPING: Event<AllowSleeping> = Event::new();
pub type EquipmentChange = dyn Fn(&mut dyn ServerHost, &mod_api::LivingEquipmentChangeEvent<'_>) + Send + Sync;
pub static EQUIPMENT_CHANGE: Event<EquipmentChange> = Event::new();
impl Event<EquipmentChange> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mod_api::LivingEquipmentChangeEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
impl Event<AllowSleeping> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mut mod_api::CanPlayerSleepEvent<'_>) -> Option<bool> + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
pub type StopSleeping = dyn Fn(&mut dyn ServerHost, u128, &str, [i32; 3]) + Send + Sync;
pub static STOP_SLEEPING: Event<StopSleeping> = Event::new();
impl Event<StopSleeping> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, u128, &str, [i32; 3]) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
pub type WorldLifecycle = dyn Fn(&mut dyn ServerHost, &str) + Send + Sync;
pub static WORLD_LOAD: Event<WorldLifecycle> = Event::new();
pub static WORLD_UNLOAD: Event<WorldLifecycle> = Event::new();
impl Event<WorldLifecycle> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &str) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
/// Old player snapshot and replacement UUID, before placement.
pub type CopyPlayer = dyn Fn(&mut dyn ServerHost, &mut mod_api::PlayerCloneEvent<'_>) + Send + Sync;
pub static COPY_FROM: Event<CopyPlayer> = Event::new();
impl Event<CopyPlayer> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &mut mod_api::PlayerCloneEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
/// Entity lifecycle notice on the server, with dimension, entity ID and type.
pub type EntityLifecycle = dyn Fn(&mut dyn ServerHost, &str, u32, &str) + Send + Sync;
pub static ENTITY_LOAD: Event<EntityLifecycle> = Event::new();
pub static ENTITY_UNLOAD: Event<EntityLifecycle> = Event::new();
impl Event<EntityLifecycle> {
    pub fn register(&self, callback: impl Fn(&mut dyn ServerHost, &str, u32, &str) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}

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
