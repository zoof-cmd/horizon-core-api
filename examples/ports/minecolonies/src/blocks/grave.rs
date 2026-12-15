//! Shape and placement of `BlockMinecoloniesGrave`.
use mod_api::{BlockPart, HostBlockStates, InteractionResult, ItemPart, ServerHost};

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
    block.properties.occludes = Some(false);
    block.default_state.insert("facing".into(), "north".into());
    block.default_state.insert("variant".into(), "blockgravedefault".into());
}

fn can_open(has_grave: bool, permitted: bool) -> bool {
    has_grave && permitted
}

struct GraveBlock;

fn interact(host: &mut dyn ServerHost, click: &mod_api::BlockClick<'_>) -> InteractionResult {
    let Some(player) = host.player(click.player) else { return InteractionResult::Fail };
    let Some(level) = player.entity().level(host) else { return InteractionResult::Fail };
    let has_grave = host.block_entity(level, click.pos).is_some();
    let permitted = crate::permissions::permit(host, player, click.pos, minecolonies_colony::permissions::Action::AccessHuts);
    if can_open(has_grave, permitted) {
        // TODO(Port): ContainerGrave and WindowGrave.
        InteractionResult::Success
    } else {
        InteractionResult::Fail
    }
}

#[mod_api::horizon_part]
impl BlockPart for GraveBlock {
    fn state_for_placement(&self, _: &dyn mod_api::LevelHost, event: &mut mod_api::StateForPlacementEvent<'_>) -> Option<Option<mod_api::BlockState>> {
        Some(Some(event.state))
    }
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut mod_api::UseItemOnEvent<'_>) -> Option<InteractionResult> {
        Some(interact(host, event.click))
    }
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut mod_api::UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        Some(interact(host, event.click))
    }
}

struct GraveItem;

#[mod_api::horizon_part]
impl ItemPart for GraveItem {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut mod_api::OnBlockPlacedByEvent<'_>) {
        let level = if let Some(player) = event.placer {
            player.entity().level(host)
        } else {
            host.level(host.dimension())
        };
        let Some(level) = level else { return };
        let facing = event.placer
            .and_then(|player| player.entity().rotation(host))
            .and_then(|rotation| super::gates::facing_from_yaw(rotation[0]))
            .map(|facing| match facing {
                "north" => "south", "south" => "north", "east" => "west", _ => "east",
            });
        let states = host.block_states();
        let Ok(mut state) = event.state.with(&states, "variant", "blockgravedefault") else { return };
        if let Some(facing) = facing {
            let Ok(rotated) = state.with(&states, "facing", facing) else { return };
            state = rotated;
        }
        drop(states);
        let _ = level.set_block(host, event.pos, state, mod_api::BlockUpdateFlags::CLIENTS);
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    let block = registrar.block_key("minecolonies:blockminecoloniesgrave");
    registrar.block_part(block, GraveBlock);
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
        assert_eq!(block.properties.occludes, Some(false));
        assert_eq!(block.default_state.get("variant").map(String::as_str), Some("blockgravedefault"));
    }

    #[test]
    fn opening_requires_a_grave_and_permission() {
        assert!(can_open(true, true));
        assert!(!can_open(false, true));
        assert!(!can_open(true, false));
    }
}
