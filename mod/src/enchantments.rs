//! Names of data-driven enchantments. Names are stable; resolved keys are not.
use mod_api::Identifier;
use std::marker::PhantomData;

/// Marker for the data-driven enchantment registry.
pub enum Enchantment {}

/// A registry-qualified resource name, not a process-local registry slot.
pub struct ResourceKey<T> {
    id: Identifier,
    marker: PhantomData<fn() -> T>,
}
impl<T> ResourceKey<T> {
    pub fn parse(id: &str) -> Option<Self> {
        Some(Self { id: Identifier::parse(id).ok()?, marker: PhantomData })
    }
    pub fn id(&self) -> &Identifier { &self.id }
}
