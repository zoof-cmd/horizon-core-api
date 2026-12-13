//! Names of data-driven enchantments. Names are stable; resolved keys are not.
use mod_api::{ClientHost, Identifier, ItemStack, Tag};
use std::marker::PhantomData;
pub use crate::pure::enchantments::ItemEnchantments;
use crate::pure::enchantments::Level;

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

const ENCHANTMENTS: &str = "minecraft:enchantments";
const STORED: &str = "minecraft:stored_enchantments";

#[derive(Debug)]
pub enum EnchantmentError {
    MalformedComponent,
    InvalidLevel,
    Unsupported,
    Incompatible,
    StackWrite(mod_api::StackError),
}

fn parse_component(tag: &Tag) -> Result<ItemEnchantments, EnchantmentError> {
    let Tag::Compound(entries) = tag else { return Err(EnchantmentError::MalformedComponent) };
    let mut values = Vec::new();
    for (id, tag) in entries {
        let id = id.to_string_lossy();
        let parsed = Identifier::parse(&id).map_err(|_| EnchantmentError::MalformedComponent)?;
        let level = match tag {
            Tag::Byte(n) => Level::Integer(i64::from(*n)),
            Tag::Short(n) => Level::Integer(i64::from(*n)),
            Tag::Int(n) => Level::Integer(i64::from(*n)),
            Tag::Long(n) => Level::Integer(*n),
            _ => Level::Invalid,
        };
        values.push((parsed.to_string(), level));
    }
    ItemEnchantments::parse(values).map_err(|_| EnchantmentError::MalformedComponent)
}

fn read_component(stack: &ItemStack, name: &str) -> Result<Option<ItemEnchantments>, EnchantmentError> {
    stack.components().and_then(|c| c.as_nbt().get(&name.into()))
        .map(parse_component).transpose()
}

/// Reads a stored component, not the effective gameplay enchantments.
pub struct EnchantmentHelper;
impl EnchantmentHelper {
    pub fn get_item_enchantment_level(
        enchantment: &ResourceKey<Enchantment>,
        stack: &ItemStack,
    ) -> Result<u32, EnchantmentError> {
        Ok(stack.get_enchantments()?.get_level(&enchantment.id().to_string()))
    }
}

/// Import this trait for Java-shaped stack operations.
pub trait ItemStackEnchantmentsExt {
    /// Prefers a stored-enchantments patch if present; otherwise reads enchantments.
    /// This is the stack's own patch, not an item-prototype default.
    fn get_enchantments(&self) -> Result<ItemEnchantments, EnchantmentError>;
    /// Requires a client host because `enchantment_supports` is client-only in this SDK.
    fn enchant(&mut self, host: &dyn ClientHost, enchantment: &ResourceKey<Enchantment>, level: u32) -> Result<(), EnchantmentError>;
}
impl ItemStackEnchantmentsExt for ItemStack {
    fn get_enchantments(&self) -> Result<ItemEnchantments, EnchantmentError> {
        if let Some(entries) = read_component(self, STORED)? { return Ok(entries); }
        Ok(read_component(self, ENCHANTMENTS)?.unwrap_or_default())
    }
    fn enchant(&mut self, host: &dyn ClientHost, enchantment: &ResourceKey<Enchantment>, level: u32) -> Result<(), EnchantmentError> {
        if !(1..=255).contains(&level) { return Err(EnchantmentError::InvalidLevel); }
        let id = enchantment.id().to_string();
        if !host.enchantment_supports(&id, self.item()) { return Err(EnchantmentError::Unsupported); }
        let book = host.item_key(&Identifier::parse("minecraft:enchanted_book").expect("valid identifier"))
            == Some(self.item());
        let name = if book { STORED } else { ENCHANTMENTS };
        // Merge with the effective prototype value too, so writing a new patch
        // cannot silently erase enchantments inherited from the item.
        let component = mod_api::ComponentId::new(name).expect("valid component id");
        let effective = mod_api::ItemResource::of(self).value(host, &component);
        let mut entries = effective.as_ref().map(parse_component).transpose()?.unwrap_or_default();
        if entries.keys().any(|existing| existing != id && !host.enchantments_compatible(existing, &id)) {
            return Err(EnchantmentError::Incompatible);
        }
        entries.upgrade(&id, level).map_err(|_| EnchantmentError::InvalidLevel)?;
        let mut levels = mod_api::Compound::new();
        for key in entries.keys() { levels.insert(key.into(), Tag::Int(entries.get_level(key) as i32)); }
        let mut patch = mod_api::Compound::new();
        patch.insert(name.into(), Tag::Compound(levels));
        self.apply_components(&patch).map_err(EnchantmentError::StackWrite)
    }
}
