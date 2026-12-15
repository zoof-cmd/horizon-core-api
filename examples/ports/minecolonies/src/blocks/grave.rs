//! Shape and placement of `BlockMinecoloniesGrave`.
use mod_api::{HostBlockStates, ItemPart, ServerHost};

pub(super) fn configure(block: &mut mod_api::Block) {
    block.shapes = Some(mod_api::BlockShapes {
        properties: Vec::new(),
        values: Default::default(),
        default: Some(vec![[0.1, 0.1, 0.1, 0.9, 0.9, 0.9]]),
    });
    block.collision_shapes = Some(mod_api::BlockShapes {
        properties: Vec::new(),
        values: Default::default(),
        default: Some(Vec::new()),
    });
}

struct GraveItem;

#[mod_api::horizon_part]
impl ItemPart for GraveItem {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut mod_api::OnBlockPlacedByEvent<'_>) {
        let Some(player) = event.placer else { return };
        let Some(level) = player.entity().level(host) else { return };
        let Some([yaw, _]) = player.entity().rotation(host) else { return };
        let Some(facing) = super::gates::facing_from_yaw(yaw) else { return };
        let opposite = match facing {
            "north" => "south", "south" => "north", "east" => "west", _ => "east",
        };
        let states = host.block_states();
        let Ok(state) = event.state.with(&states, "variant", "blockgravedefault") else { return };
        let Ok(state) = state.with(&states, "facing", opposite) else { return };
        drop(states);
        let _ = level.set_block(host, event.pos, state, mod_api::BlockUpdateFlags::CLIENTS);
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    let item = registrar.item_key("minecolonies:blockminecoloniesgrave");
    registrar.item_part(item, GraveItem);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_is_inset_and_collision_is_empty() {
        let mut block = mod_api::Block::new("minecolonies:blockminecoloniesgrave", "minecraft:barrel");
        configure(&mut block);
        assert_eq!(block.shapes.unwrap().default, Some(vec![[0.1, 0.1, 0.1, 0.9, 0.9, 0.9]]));
        assert_eq!(block.collision_shapes.unwrap().default, Some(Vec::new()));
    }
}
