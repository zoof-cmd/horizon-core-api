//! Code-defined client particle provider registration.
use crate::pure::event::Event;
use mod_api::{ParticleProviders, RegisterParticleProvidersEvent, RegistrationContext};
use std::sync::Arc;

pub type RegisterCallback = dyn Fn(&RegistrationContext, &mut RegisterParticleProvidersEvent<'_>) + Send + Sync;
pub static REGISTER: Event<RegisterCallback> = Event::new();
impl Event<RegisterCallback> {
    pub fn register(&self, callback: impl Fn(&RegistrationContext, &mut RegisterParticleProvidersEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
pub struct RegisterArgs<'a> {
    pub context: &'a RegistrationContext,
    pub providers: &'a mut dyn ParticleProviders,
}
pub struct RegisterParticleProviders;
impl crate::forge::BusEvent for RegisterParticleProviders {
    type Args<'a> = RegisterArgs<'a>;
}
