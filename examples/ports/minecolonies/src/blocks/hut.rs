//! Shared AbstractColonyBlock outline and placement orientation.
use mod_api::{Block, BlockPart, BlockShapes, BlockState, LevelHost, Registrar, StateForPlacementEvent};

pub(super) fn configure(block: &mut Block, graveyard: bool) {
    let shape = BlockShapes {
        properties: Vec::new(),
        values: Default::default(),
        default: Some(vec![[0.1, 0.1, 0.1, 0.9, if graveyard { 1.9 } else { 0.9 }, 0.9]]),
    };
    block.shapes = Some(shape.clone());
    block.collision_shapes = Some(shape);
    block.default_state.insert("facing".into(), "north".into());
}

struct Hut;

#[mod_api::horizon_part]
impl BlockPart for Hut {
    fn state_for_placement(&self, level: &dyn LevelHost, event: &mut StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        // TODO(Library) state_for_placement.rs::state_for_placement: the context
        // does not identify a playerless placer, for which Java uses north.
        let facing = super::gates::facing_from_yaw(event.context.yaw)?;
        Some(level.state_with_property(event.state, "facing", facing))
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    for name in crate::items::hut::HUTS {
        if matches!(*name, "blockpostbox" | "blockstash") { continue; }
        let block = registrar.block_key(&format!("minecolonies:{name}"));
        registrar.block_part(block, Hut);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hut_and_graveyard_shapes_and_default_facing() {
        let mut block = Block::new("minecolonies:blockhutbuilder", "minecraft:barrel");
        configure(&mut block, false);
        let shape = Some(vec![[0.1, 0.1, 0.1, 0.9, 0.9, 0.9]]);
        assert_eq!(block.shapes.as_ref().unwrap().default, shape);
        assert_eq!(block.collision_shapes.as_ref().unwrap().default, shape);
        assert_eq!(block.default_state.get("facing").map(String::as_str), Some("north"));
        configure(&mut block, true);
        assert_eq!(block.shapes.unwrap().default.unwrap()[0][4], 1.9);
    }
}
