//! Native declaration drafts and runtime state transitions.
pub use crate::pure::blocks::*;

/// The blocks batch owns both declarations; no duplicate record in `Hooks::items`.
pub fn register_with_item(event: &mut mod_api::BlocksEvent<'_>, id: &str, template: &str) {
    event.blocks.push(mod_api::Block::new(id, template).with_item(true));
}
use mod_api::{Block, BlockKey, BlockMetadata, BlockProperties, BlockState, BlockStateError, BlockStateProperty};

#[allow(non_snake_case)]
pub mod BlockBehaviour {
    use super::*;
    #[derive(Default)]
    pub struct Properties(BlockProperties);
    impl Properties {
        pub fn of() -> Self { Self::default() }
        pub fn strength(mut self, hardness: f32, resistance: f32) -> Self {
            self.0.hardness = Some(hardness);
            self.0.explosion_resistance = Some(resistance.max(0.0));
            self
        }
        pub fn sound(mut self, vanilla_block: &str) -> Self {
            self.0.sounds = Some(vanilla_block.into());
            self
        }
        pub fn light_level(mut self, light: u8) -> Self { self.0.light = Some(light); self }
        pub fn no_occlusion(mut self) -> Self { self.0.occludes = Some(false); self }
        pub fn requires_correct_tool(mut self) -> Self { self.0.requires_tool = Some(true); self }
        pub fn build(self) -> BlockProperties { self.0 }
    }
}

impl StateDefinition {
    pub fn apply_to(&self, block: &mut Block) -> Result<(), PropertyError> {
        if self.entries().any(|(p, _)| block.state_properties.contains_key(p.name) || block.default_state.contains_key(p.name)) {
            return Err(PropertyError::Duplicate);
        }
        for (p, default) in self.entries() {
            let domain = if p.is_boolean() { BlockStateProperty::Boolean }
                else { BlockStateProperty::Enum { values: p.values() } };
            block.state_properties.insert(p.name.into(), domain);
            block.default_state.insert(p.name.into(), default.clone());
        }
        Ok(())
    }
}

pub trait BlockExt {
    fn default_block_state(self, metadata: &dyn BlockMetadata) -> Result<BlockState, BlockStateError>;
}
impl BlockExt for BlockKey {
    fn default_block_state(self, metadata: &dyn BlockMetadata) -> Result<BlockState, BlockStateError> {
        BlockState::of(metadata, self, &[])
    }
}
pub trait BlockStateExt {
    fn set_value(self, metadata: &dyn BlockMetadata, property: Property, value: impl ToString) -> Result<BlockState, BlockStateError>;
}
impl BlockStateExt for BlockState {
    fn set_value(self, metadata: &dyn BlockMetadata, property: Property, value: impl ToString) -> Result<BlockState, BlockStateError> {
        self.with(metadata, property.name, &value.to_string())
    }
}
