//! Placement and shape of `BlockMinecoloniesNamedGrave`.
use mod_api::{BlockPart, HostBlockStates, ItemPart, ServerHost};

fn valid_ground(id: &str, is_named_grave: bool) -> bool {
    !is_named_grave && !matches!(id, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
}

pub(super) fn configure(block: &mut mod_api::Block) {
    let shape = mod_api::BlockShapes {
        properties: Vec::new(),
        values: Default::default(),
        default: Some(vec![[0.0, 0.0, 0.0, 1.0, 1.1, 1.0]]),
    };
    block.shapes = Some(shape.clone());
    block.collision_shapes = Some(shape);
    block.properties.occludes = Some(false);
    block.default_state.insert("facing".into(), "north".into());
}

struct Grave;

#[mod_api::horizon_part]
impl BlockPart for Grave {
    fn state_for_placement(&self, _: &dyn mod_api::LevelHost, event: &mut mod_api::StateForPlacementEvent<'_>) -> Option<Option<mod_api::BlockState>> {
        // Both Java branches return the default state before setPlacedBy.
        Some(Some(event.state))
    }

    fn can_survive(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::CanSurviveEvent) -> Option<bool> {
        let pos = [event.pos.x, event.pos.y.checked_sub(1)?, event.pos.z];
        let below = level.block_state(pos)?;
        Some(valid_ground(level.state_block(below)?, below.block() == event.state.block()))
    }
}

#[mod_api::horizon_part]
impl ItemPart for Grave {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut mod_api::OnBlockPlacedByEvent<'_>) {
        let Some(player) = event.placer else { return };
        let Some(level) = player.entity().level(host) else { return };
        let Some([yaw, _]) = player.entity().rotation(host) else { return };
        let Some(facing) = super::gates::facing_from_yaw(yaw) else { return };
        let opposite = match facing {
            "north" => "south", "south" => "north", "east" => "west", _ => "east",
        };
        let states = host.block_states();
        let Ok(state) = event.state.with(&states, "facing", opposite) else { return };
        drop(states);
        let _ = level.set_block(host, event.pos, state, mod_api::BlockUpdateFlags::CLIENTS);
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    let block = registrar.block_key("minecolonies:blockminecoloniesnamedgrave");
    registrar.block_part(block, Grave);
    let item = registrar.item_key("minecolonies:blockminecoloniesnamedgrave");
    registrar.item_part(item, Grave);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_grave_requires_non_air_non_grave_ground() {
        assert!(valid_ground("minecraft:dirt", false));
        assert!(!valid_ground("minecraft:cave_air", false));
        assert!(!valid_ground("minecolonies:blockminecoloniesnamedgrave", true));
    }

    #[test]
    fn grave_shape_extends_to_java_height() {
        let mut block = mod_api::Block::new("minecolonies:blockminecoloniesnamedgrave", "minecraft:barrel");
        configure(&mut block);
        let expected = Some(vec![[0.0, 0.0, 0.0, 1.0, 1.1, 1.0]]);
        assert_eq!(block.shapes.unwrap().default, expected);
        assert_eq!(block.collision_shapes.unwrap().default, expected);
        assert_eq!(block.properties.occludes, Some(false));
        assert_eq!(block.default_state.get("facing").map(String::as_str), Some("north"));
    }
}
