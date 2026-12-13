//! Block tint source registration.
use crate::pure::event::Event;
use mod_api::{BlockTintSources, RegisterBlockTintSourcesEvent, RegistrationContext};
use std::sync::Arc;

pub type RegisterBlockCallback = dyn Fn(&RegistrationContext, &mut RegisterBlockTintSourcesEvent<'_>) + Send + Sync;
pub static REGISTER_BLOCK: Event<RegisterBlockCallback> = Event::new();
impl Event<RegisterBlockCallback> {
    pub fn register(&self, callback: impl Fn(&RegistrationContext, &mut RegisterBlockTintSourcesEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
pub struct BlockArgs<'a> {
    pub context: &'a RegistrationContext,
    pub sources: &'a mut dyn BlockTintSources,
}
pub struct RegisterBlockTintSources;
impl crate::forge::BusEvent for RegisterBlockTintSources {
    type Args<'a> = BlockArgs<'a>;
}
