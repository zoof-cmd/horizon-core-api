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

fn is_hut_block(id: &str) -> bool {
    id.strip_prefix("minecolonies:")
        .is_some_and(|name| crate::items::hut::HUTS.contains(&name)
            && !matches!(name, "blockpostbox" | "blockstash"))
}

fn is_hut(id: &str) -> bool {
    is_hut_block(id) && id != "minecolonies:blockhuttownhall"
}

fn normal_break_speed(id: &str) -> Option<f32> {
    is_hut_block(id.split('[').next().unwrap_or_default()).then_some(1.0)
}

pub(super) fn break_speed(host: mod_api::HostSide<'_>, event: &mut mod_api::PlayerBreakSpeedEvent) -> mod_api::Flow {
    let state = match host {
        mod_api::HostSide::Client(host) => host.local_player()
            .and_then(|player| player.entity().level(host))
            .and_then(|level| level.block_state(host, event.pos))
            .and_then(|state| host.block_state_string(state)),
        mod_api::HostSide::Server(host) => {
            let state = host.level(host.dimension())
                .and_then(|level| level.block_state(host, event.pos))
                .and_then(|state| host.block_state_string(state));
            if state.as_deref().and_then(normal_break_speed).is_some() {
                let player = host.entity(event.player)
                    .and_then(|entity| entity.known_uuid(host))
                    .and_then(|uuid| host.player(uuid));
                if !player.is_some_and(|player| crate::permissions::permit(
                    host, player, event.pos, minecolonies_colony::permissions::Action::BreakHuts,
                )) {
                    event.new_speed = 0.0;
                    return mod_api::Flow::Continue;
                }
            }
            state
        }
    };
    if let Some(speed) = state.as_deref().and_then(normal_break_speed) {
        // getDestroyProgress returns 1 / hardness / 30, independently of tool,
        // effects, water and whether the player is on the ground.
        // TODO(Port) group 4: pvp_mode scales hut progress and town-hall siege progress.
        event.new_speed = speed;
    }
    mod_api::Flow::Continue
}

pub(super) fn reject_offhand(host: &dyn mod_api::ClientHost, event: &mod_api::RightClickBlockEvent<'_>) -> bool {
    if event.click.hand != mod_api::Hand::Off { return false; }
    host.local_player()
        .and_then(|player| player.entity().level(host))
        .and_then(|level| level.block_state(host, event.click.pos))
        .and_then(|state| host.block_state_string(state))
        .is_some_and(|state| is_hut(state.split('[').next().unwrap_or_default()))
}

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

    #[test]
    fn offhand_rule_only_applies_to_hut_blocks() {
        // BlockHutTownHall overrides use and accepts either hand.
        assert!(!is_hut("minecolonies:blockhuttownhall"));
        assert!(is_hut("minecolonies:simplequarry"));
        assert!(!is_hut("minecolonies:blockstash"));
        assert!(!is_hut("minecraft:barrel"));
        assert!(is_hut_block("minecolonies:blockhuttownhall"));
    }

    #[test]
    fn normal_hut_progress_ignores_tool_speed() {
        assert_eq!(normal_break_speed("minecolonies:blockhutbuilder[facing=north]"), Some(1.0));
        assert_eq!(normal_break_speed("minecolonies:blockhuttownhall"), Some(1.0));
        assert_eq!(normal_break_speed("minecolonies:blockstash"), None);
        assert_eq!(normal_break_speed("minecraft:barrel"), None);
    }
}
