//! Loot table callbacks during server data loading.
use crate::pure::event::Event;
use std::sync::Arc;

/// A replacement listener mutates the table and returns true to claim it.
pub type Replace = dyn Fn(&mut mod_api::LootTableLoadEvent<'_>) -> bool + Send + Sync;
pub static REPLACE: Event<Replace> = Event::new();
impl Event<Replace> {
    pub fn register(&self, listener: impl Fn(&mut mod_api::LootTableLoadEvent<'_>) -> bool + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}

pub type Modify = dyn Fn(&mut mod_api::LootTableLoadEvent<'_>) + Send + Sync;
pub static MODIFY: Event<Modify> = Event::new();
impl Event<Modify> {
    pub fn register(&self, listener: impl Fn(&mut mod_api::LootTableLoadEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}
