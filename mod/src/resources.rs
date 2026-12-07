//! Register server data reload listeners here; listeners receive pack data from the engine.
pub use crate::pure::catalog::Catalog;
use crate::pure::event::Event;
use mod_api::{AddServerReloadListenersEvent, Host};
use std::sync::Arc;
pub type Register = dyn Fn(&dyn Host, &mut AddServerReloadListenersEvent<'_>) + Send + Sync;
pub static SERVER_RELOAD_LISTENERS: Event<Register> = Event::new();
impl Event<Register> {
    pub fn register(&self, listener: impl Fn(&dyn Host, &mut AddServerReloadListenersEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}
