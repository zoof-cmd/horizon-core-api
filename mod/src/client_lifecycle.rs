//! Client startup and play connection notifications.
use crate::pure::event::Event;
use mod_api::{ClientHost, ClientPlayerLoggingInEvent, ClientPlayerLoggingOutEvent};
use std::sync::Arc;

pub type StartedCallback = dyn Fn(&mut dyn ClientHost) + Send + Sync;
pub static STARTED: Event<StartedCallback> = Event::new();
impl Event<StartedCallback> {
    pub fn register(&self, callback: impl Fn(&mut dyn ClientHost) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
pub type JoinCallback = dyn Fn(&mut dyn ClientHost, &mut ClientPlayerLoggingInEvent) + Send + Sync;
pub static JOIN: Event<JoinCallback> = Event::new();
impl Event<JoinCallback> {
    pub fn register(&self, callback: impl Fn(&mut dyn ClientHost, &mut ClientPlayerLoggingInEvent) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
pub type DisconnectCallback = dyn Fn(&mut dyn ClientHost, &mut ClientPlayerLoggingOutEvent) + Send + Sync;
pub static DISCONNECT: Event<DisconnectCallback> = Event::new();
impl Event<DisconnectCallback> {
    pub fn register(&self, callback: impl Fn(&mut dyn ClientHost, &mut ClientPlayerLoggingOutEvent) + Send + Sync + 'static) {
        self.register_arc(Arc::new(callback));
    }
}
