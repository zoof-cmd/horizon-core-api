//! Typed NBT-backed item data components on the SDK's component registry.
use crate::pure::event::Event;
use mod_api::{Component, ComponentTypesEvent, RegistrationContext, Tag};
use std::sync::Arc;

/// A typed descriptor for a namespaced NBT component registered with `component_types`.
pub struct DataComponentType<T> {
    id: &'static str,
    decode: fn(&Tag) -> Option<T>,
    encode: fn(T) -> Tag,
}
impl<T> DataComponentType<T> {
    pub const fn new(id: &'static str, decode: fn(&Tag) -> Option<T>, encode: fn(T) -> Tag) -> Self {
        Self { id, decode, encode }
    }
    pub const fn id(&self) -> &'static str { self.id }
}
impl<T> Component for DataComponentType<T> {
    type Value = T;
    fn id(&self) -> &str { self.id }
    fn decode(&self, tag: &Tag) -> Option<T> { (self.decode)(tag) }
    fn encode(&self, value: T) -> Tag { (self.encode)(value) }
}

/// Registration occurs on both sides, before content loads.
pub type RegisterComponentTypes = dyn Fn(&RegistrationContext, &mut ComponentTypesEvent<'_>) + Send + Sync;
pub static COMPONENT_TYPES: Event<RegisterComponentTypes> = Event::new();
impl Event<RegisterComponentTypes> {
    pub fn register(&self, listener: impl Fn(&RegistrationContext, &mut ComponentTypesEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}
