//! Client particle provider registration and simple options for resolved SDK keys.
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

/// Fabric-shaped constructor for an already requested and resolved particle key.
pub struct FabricParticleTypes;
impl FabricParticleTypes {
    /// Create options without payload. This does not insert a particle type in a registry.
    pub fn simple(key: mod_api::ParticleKey) -> mod_api::ParticleOptions {
        mod_api::ParticleOptions::simple(key)
    }
}
