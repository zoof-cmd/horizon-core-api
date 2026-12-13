//! Display entity adapters. A spawn returns the entity id, which may resolve later in a transaction.
use mod_api::{Billboard, BlockState, Compound, DisplayKind, DisplayRef, EntityRef, ItemStack, ServerHost, StackWriteError, Text, TextFormError, Transformation};

pub fn spawn(host: &mut dyn ServerHost, dimension: &str, kind: DisplayKind, pos: [f64; 3], nbt: Compound) -> Option<u32> {
    let id = match kind {
        DisplayKind::Text => "minecraft:text_display",
        DisplayKind::Item => "minecraft:item_display",
        DisplayKind::Block => "minecraft:block_display",
        _ => return None,
    };
    host.summon(dimension, id, pos, nbt)
}

#[derive(Clone, Copy)]
pub struct Display { inner: DisplayRef }
impl Display {
    pub fn from_entity(host: &dyn ServerHost, entity: EntityRef) -> Option<Self> {
        Some(Self { inner: host.display(entity)? })
    }
    pub fn kind(&self, host: &dyn ServerHost) -> Option<DisplayKind> { self.inner.kind(host) }
    pub fn set_transformation(&self, host: &mut dyn ServerHost, value: Transformation) -> bool { self.inner.set_transformation(host, value) }
    pub fn set_billboard(&self, host: &mut dyn ServerHost, value: Billboard) -> bool { self.inner.set_billboard(host, value) }
    pub fn set_text(&self, host: &mut dyn ServerHost, value: Text) -> Result<bool, TextFormError> { self.inner.set_text(host, value) }
    pub fn set_item(&self, host: &mut dyn ServerHost, value: Option<ItemStack>) -> Result<bool, StackWriteError> { self.inner.set_item(host, value) }
    pub fn set_block_state(&self, host: &mut dyn ServerHost, value: BlockState) -> bool { self.inner.set_block_state(host, value) }
}

#[derive(Clone, Copy)]
pub struct TextDisplay(Display);
impl TextDisplay {
    pub fn from_entity(host: &dyn ServerHost, entity: EntityRef) -> Option<Self> {
        let display = Display::from_entity(host, entity)?;
        (display.kind(host) == Some(DisplayKind::Text)).then_some(Self(display))
    }
    pub fn display(&self) -> Display { self.0 }
    pub fn set_text(&self, host: &mut dyn ServerHost, value: Text) -> Result<bool, TextFormError> { self.0.set_text(host, value) }
}

#[derive(Clone, Copy)]
pub struct ItemDisplay(Display);
impl ItemDisplay {
    pub fn from_entity(host: &dyn ServerHost, entity: EntityRef) -> Option<Self> {
        let display = Display::from_entity(host, entity)?;
        (display.kind(host) == Some(DisplayKind::Item)).then_some(Self(display))
    }
    pub fn display(&self) -> Display { self.0 }
    pub fn set_item(&self, host: &mut dyn ServerHost, value: Option<ItemStack>) -> Result<bool, StackWriteError> { self.0.set_item(host, value) }
}

#[derive(Clone, Copy)]
pub struct BlockDisplay(Display);
impl BlockDisplay {
    pub fn from_entity(host: &dyn ServerHost, entity: EntityRef) -> Option<Self> {
        let display = Display::from_entity(host, entity)?;
        (display.kind(host) == Some(DisplayKind::Block)).then_some(Self(display))
    }
    pub fn display(&self) -> Display { self.0 }
    pub fn set_block_state(&self, host: &mut dyn ServerHost, value: BlockState) -> bool { self.0.set_block_state(host, value) }
}
