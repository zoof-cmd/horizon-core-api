//! Forward the owning mod's SDK phase to its typed declaration batches.
pub use crate::pure::registry::*;
use crate::forge::EventBus;
use mod_api::{Block, Item, Registrar};

pub type Blocks = DeferredRegister<Block>;
pub type Items = DeferredRegister<Item>;

#[derive(Clone, Copy)]
pub struct DataRegistry(&'static str);
impl DataRegistry {
    pub fn reference(self, id: &str) -> Result<DataHolder, &'static str> {
        DataHolder::new(self.0, id)
    }
}

/// A declaration that needs access to the consumer's registrar (including
/// block entity builders, feature placers and custom recipe serializers).
pub type Declaration = fn(&mut dyn Registrar, &str) -> Result<(), String>;

#[allow(non_snake_case)]
pub mod Registries {
    use super::*;
    pub const BLOCK: RegistryKey<Block> = RegistryKey::new("block");
    pub const ITEM: RegistryKey<Item> = RegistryKey::new("item");
    pub const DATA_COMPONENT_TYPE: RegistryKey<String> = RegistryKey::new("data_component_type");
    pub const ENTITY_TYPE: RegistryKey<crate::entity_types::EntityTypeBuilder> = RegistryKey::new("entity_type");
    pub const FLUID: RegistryKey<crate::fluids::FlowingFluid> = RegistryKey::new("fluid");
    pub const RECIPE_TYPE: RegistryKey<crate::pure::recipe_type::RecipeType> = RegistryKey::new("recipe_type");
    pub const BLOCK_ENTITY_TYPE: RegistryKey<Declaration> = RegistryKey::new("block_entity_type");
    pub const FEATURE: RegistryKey<Declaration> = RegistryKey::new("feature");
    pub const ATTRIBUTE: RegistryKey<Declaration> = RegistryKey::new("attribute");
    pub const RECIPE_SERIALIZER: RegistryKey<Declaration> = RegistryKey::new("recipe_serializer");
    pub const MENU: DataRegistry = DataRegistry("menu");
    pub const SOUND_EVENT: DataRegistry = DataRegistry("sound_event");
    pub const PARTICLE_TYPE: DataRegistry = DataRegistry("particle_type");
    pub const MOB_EFFECT: DataRegistry = DataRegistry("mob_effect");
    pub const POTION: DataRegistry = DataRegistry("potion");
    pub const CREATIVE_MODE_TAB: DataRegistry = DataRegistry("creative_mode_tab");
    pub const ATTACHMENT_TYPE: DataRegistry = DataRegistry("attachment_type");
}
pub use Registries as BuiltInRegistries;

impl DeferredRegister<Block> {
    pub fn register_block(&mut self, name: &str, template: &'static str) -> Result<DeferredHolder<Block>, &'static str> {
        self.register(name, move |id| Block::new(id, template))
    }
    /// Horizon creates this item from the block declaration. Never push a duplicate Item.
    pub fn register_block_item(&self, block: &DeferredHolder<Block>) -> Result<DataHolder, &'static str> {
        if DeferredHolder::of(block.id(), self).is_none() { return Err("unknown block"); }
        DataHolder::new(Registries::ITEM.name(), block.id())
    }
    pub fn apply_blocks(&self, event: &mut mod_api::BlocksEvent<'_>) -> Result<(), String> {
        self.apply(|id, value| submit_block(event, id, value))
    }
}
impl DeferredRegister<Item> {
    pub fn register_simple_item(&mut self, name: &str, template: &'static str) -> Result<DeferredHolder<Item>, &'static str> {
        self.register(name, move |id| Item::new(id, template))
    }
    pub fn apply_items(&self, event: &mut mod_api::ItemsEvent<'_>) -> Result<(), String> {
        self.apply(|id, value| submit_item(event, id, value))
    }
}
fn submit_block(event: &mut mod_api::BlocksEvent<'_>, id: &str, block: &Block) -> Result<(), String> {
    if block.id != id { return Err(format!("block {} supplied for {id}", block.id)); }
    if event.blocks.iter().any(|b| b.id == id) { return Err(format!("duplicate block {id}")); }
    event.blocks.push(block.clone());
    Ok(())
}
fn submit_item(event: &mut mod_api::ItemsEvent<'_>, id: &str, item: &Item) -> Result<(), String> {
    if item.id != id { return Err(format!("item {} supplied for {id}", item.id)); }
    if event.items.iter().any(|i| i.id == id) { return Err(format!("duplicate item {id}")); }
    event.items.push(item.clone());
    Ok(())
}

pub fn blocks(bus: &EventBus, owner: &str, event: &mut mod_api::BlocksEvent<'_>) -> Result<(), String> {
    RegisterEvent::dispatch(bus, Registries::BLOCK, owner, |id, block| submit_block(event, id, block))
}
pub fn items(bus: &EventBus, owner: &str, event: &mut mod_api::ItemsEvent<'_>) -> Result<(), String> {
    RegisterEvent::dispatch(bus, Registries::ITEM, owner, |id, item| submit_item(event, id, item))
}
pub fn component_types(bus: &EventBus, owner: &str, event: &mut mod_api::ComponentTypesEvent<'_>) -> Result<(), String> {
    RegisterEvent::dispatch(bus, Registries::DATA_COMPONENT_TYPE, owner, |id, value| {
        if value != id || event.types.contains(value) { return Err(format!("invalid or duplicate component {id}")); }
        event.types.push(value.clone());
        Ok(())
    })
}

/// Call once per registrar collection after attaching the batches to the mod bus.
pub fn register(bus: &EventBus, owner: &str, r: &mut dyn Registrar) -> Result<(), String> {
    use Registries::*;
    RegisterEvent::dispatch(bus, ENTITY_TYPE, owner, |id, builder| {
        builder.build(r, id).map_err(|e| format!("{id}: {e:?}"))
    })?;
    RegisterEvent::dispatch(bus, FLUID, owner, |id, fluid| {
        if fluid.get_source() != id { return Err(format!("wrong fluid id for {id}")); }
        fluid.register(r).map(drop).map_err(String::from)
    })?;
    RegisterEvent::dispatch(bus, RECIPE_TYPE, owner, |id, recipe| {
        if recipe.id() != id { return Err(format!("wrong recipe type for {id}")); }
        recipe.register(r);
        Ok(())
    })?;
    for key in [BLOCK_ENTITY_TYPE, ATTRIBUTE, RECIPE_SERIALIZER, FEATURE] {
        RegisterEvent::dispatch(bus, key, owner, |id, declare| declare(r, id))?;
    }
    Ok(())
}
