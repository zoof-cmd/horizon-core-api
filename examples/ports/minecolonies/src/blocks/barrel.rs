//! Shape and placement rules from `BlockBarrel`.
use mod_api::{BlockPart, BlockState};

fn valid_ground(id: &str, same_block: bool) -> bool {
    !same_block && !matches!(id, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
}

pub(super) fn configure(block: &mut mod_api::Block) {
    let shape = mod_api::BlockShapes {
        properties: Vec::new(),
        values: Default::default(),
        default: Some(vec![[0.0, 0.0, 0.0, 1.0, 1.5, 1.0]]),
    };
    block.shapes = Some(shape.clone());
    block.collision_shapes = Some(shape);
}

struct Barrel;

#[mod_api::horizon_part]
impl BlockPart for Barrel {
    fn use_item_on(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::UseItemOnEvent<'_>) -> Option<mod_api::InteractionResult> {
        Some(super::barrel_be::interact(host, event.click))
    }

    fn use_without_item(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::UseWithoutItemEvent<'_>) -> Option<mod_api::InteractionResult> {
        Some(super::barrel_be::interact(host, event.click))
    }

    fn can_survive(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::CanSurviveEvent) -> Option<bool> {
        let below = level.block_state([event.pos.x, event.pos.y.checked_sub(1)?, event.pos.z])?;
        Some(valid_ground(level.state_block(below)?, below.block() == event.state.block()))
    }

    fn state_for_placement(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let facing = super::gates::facing_from_yaw(event.context.yaw)?;
        Some(level.state_with_property(event.state, "facing", facing))
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    let block = registrar.block_key("minecolonies:barrel_block");
    registrar.block_part(block, Barrel);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_non_air_ground_other_than_another_barrel() {
        assert!(valid_ground("minecraft:dirt", false));
        assert!(!valid_ground("minecraft:air", false));
        assert!(!valid_ground("minecolonies:barrel_block", true));
    }

    #[test]
    fn shape_is_one_and_a_half_blocks_high() {
        let mut block = mod_api::Block::new("minecolonies:barrel_block", "minecraft:barrel");
        configure(&mut block);
        let expected = Some(vec![[0.0, 0.0, 0.0, 1.0, 1.5, 1.0]]);
        assert_eq!(block.shapes.unwrap().default, expected);
        assert_eq!(block.collision_shapes.unwrap().default, expected);
    }
}
