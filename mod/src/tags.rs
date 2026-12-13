//! Resolve names against the current host on every read (including after reload).
use mod_api::{BlockKey, BlockState, EntityTypeKey, Host, Identifier, ItemKey, ItemStack};
use std::marker::PhantomData;

pub struct Registry<T>(PhantomData<T>);
#[allow(non_snake_case)]
pub mod Registries {
    use super::*;
    pub const ITEM: Registry<ItemKey> = Registry(PhantomData);
    pub const BLOCK: Registry<BlockKey> = Registry(PhantomData);
    pub const ENTITY_TYPE: Registry<EntityTypeKey> = Registry(PhantomData);
}
pub use Registries as BuiltInRegistries;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagKey<T> {
    id: Identifier,
    registry: PhantomData<T>,
}
impl<T> TagKey<T> {
    pub fn create(_: Registry<T>, id: Identifier) -> Self { Self { id, registry: PhantomData } }
    pub fn location(&self) -> &Identifier { &self.id }
}

impl Registry<ItemKey> {
    pub fn get_tag(&self, host: &dyn Host, key: &TagKey<ItemKey>) -> Option<Vec<ItemKey>> {
        let tags = host.tags();
        tags.items(tags.key(&key.id)?)
    }
}
impl Registry<BlockKey> {
    pub fn get_tag(&self, host: &dyn Host, key: &TagKey<BlockKey>) -> Option<Vec<BlockKey>> {
        let tags = host.tags();
        tags.blocks(tags.key(&key.id)?)
    }
}

pub trait IsTag<T> {
    /// Unambiguous spelling when `world::ItemStackExt::is` is also imported.
    fn is_tag(&self, host: &dyn Host, tag: &TagKey<T>) -> bool { self.is(host, tag) }
    fn is(&self, host: &dyn Host, tag: &TagKey<T>) -> bool;
}
impl IsTag<ItemKey> for ItemStack {
    fn is(&self, host: &dyn Host, tag: &TagKey<ItemKey>) -> bool {
        let tags = host.tags();
        tags.key(&tag.id).and_then(|key| tags.is_in_tag(self.item(), key)) == Some(true)
    }
}
impl IsTag<BlockKey> for BlockState {
    fn is(&self, host: &dyn Host, tag: &TagKey<BlockKey>) -> bool {
        host.block_in_tag(self.block(), &tag.id.to_string()) == Some(true)
    }
}
impl IsTag<EntityTypeKey> for str {
    fn is(&self, host: &dyn Host, tag: &TagKey<EntityTypeKey>) -> bool {
        host.entity_type_in_tag(self, &tag.id.to_string())
    }
}
