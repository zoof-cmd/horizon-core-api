//! Multiblock gate interaction from `AbstractBlockGate::toggleGate`.
use mod_api::{BlockPart, BlockState, BlockUpdateFlags, HostBlockStates, InteractionResult, ServerHost};

type Pos = [i32; 3];

fn clockwise(facing: &str) -> Option<Pos> {
    match facing {
        "north" => Some([1, 0, 0]),
        "east" => Some([0, 0, 1]),
        "south" => Some([-1, 0, 0]),
        "west" => Some([0, 0, -1]),
        _ => None,
    }
}

fn shape(facing: &str) -> Vec<[f64; 6]> {
    match facing {
        "east" | "west" => vec![[0.3, 0.0, 0.0, 0.7, 1.0, 1.0]],
        _ => vec![[0.0, 0.0, 0.3, 1.0, 1.0, 0.7]],
    }
}

pub(super) fn configure(block: &mut mod_api::Block) {
    let mut outline = mod_api::BlockShapes {
        properties: vec!["facing".into()],
        values: Default::default(),
        default: None,
    };
    let mut collision = mod_api::BlockShapes {
        properties: vec!["facing".into(), "open".into()],
        values: Default::default(),
        default: None,
    };
    for facing in ["north", "south", "east", "west"] {
        outline.values.insert(facing.into(), shape(facing));
        collision.values.insert(format!("{facing},false"), shape(facing));
        collision.values.insert(format!("{facing},true"), Vec::new());
    }
    block.shapes = Some(outline);
    block.collision_shapes = Some(collision);
}

fn offset(pos: Pos, dir: Pos, count: i32) -> Option<Pos> {
    Some([
        pos[0].checked_add(dir[0].checked_mul(count)?)?,
        pos[1].checked_add(dir[1].checked_mul(count)?)?,
        pos[2].checked_add(dir[2].checked_mul(count)?)?,
    ])
}

fn positions(start: Pos, right: Pos, width: i32, height: i32, mut is_gate: impl FnMut(Pos) -> bool) -> Vec<(Pos, bool)> {
    let down = [0, -1, 0];
    let left = [-right[0], 0, -right[2]];
    let up = [0, 1, 0];
    let mut corner = start;
    for y in 0..height {
        let Some(current) = offset(start, down, y) else { return Vec::new() };
        let Some(below) = offset(current, down, 1) else { return Vec::new() };
        if !is_gate(below) { corner = current; break; }
    }
    for x in 0..width {
        let Some(next) = offset(corner, left, x + 1) else { return Vec::new() };
        if !is_gate(next) {
            let Some(pos) = offset(corner, left, x) else { return Vec::new() };
            corner = pos;
            break;
        }
    }
    let mut result = Vec::new();
    for x in 0..width {
        let Some(base) = offset(corner, right, x) else { break };
        if !is_gate(base) { break; }
        for y in 0..height {
            let Some(pos) = offset(base, up, y) else { break };
            if !is_gate(pos) { break; }
            let top = offset(pos, up, 1).is_none_or(|above| !is_gate(above));
            result.push((pos, top));
        }
    }
    result
}

fn interact(host: &mut dyn ServerHost, state: BlockState, click: &mod_api::BlockClick<'_>, width: i32, height: i32) {
    let Some(level) = host.level(click.dimension.key().id()) else { return };
    let states = host.block_states();
    let Ok(Some(facing)) = state.property(&states, "facing") else { return };
    let Some(right) = clockwise(facing) else { return };
    let Ok(Some(clicked_open)) = state.property(&states, "open") else { return };
    let sound = if clicked_open == "true" { 1005 } else { 1011 };
    drop(states);
    let key = state.block();
    let cells = positions(click.pos, right, width, height, |pos| {
        level.block_state(host, pos).is_some_and(|other| other.block() == key)
    });
    let Some((corner, _)) = cells.first() else { return };
    let Some(corner_state) = level.block_state(host, *corner) else { return };
    let states = host.block_states();
    let Ok(Some(open)) = corner_state.property(&states, "open") else { return };
    let opening = open == "false";
    drop(states);
    for (pos, top) in cells {
        let Some(current) = level.block_state(host, pos) else { continue };
        if current.block() != key { continue; }
        let states = host.block_states();
        let value = if top { if opening { "right" } else { "left" } } else if opening { "true" } else { "false" };
        let Ok(changed) = current.with(&states, if top { "hinge" } else { "open" }, value) else { continue };
        drop(states);
        let _ = level.set_block(host, pos, changed, BlockUpdateFlags::CLIENTS);
    }
    // TODO(Library): level_level_event cannot exclude the clicking player as Java's levelEvent does.
    level.level_event(host, sound, click.pos, 0);
}

struct Gate { height: i32 }

#[mod_api::horizon_part]
impl BlockPart for Gate {
    fn on_destroyed_by_player(&self, host: &mut dyn ServerHost, event: &mut mod_api::OnDestroyedByPlayerEvent<'_>) -> Option<bool> {
        let player = host.player(event.player)?;
        let level = player.entity().level(host)?;
        let states = host.block_states();
        let right = clockwise(event.state.property(&states, "facing").ok()??)?;
        drop(states);
        let key = event.state.block();
        let cells = positions(event.pos, right, 6, self.height, |pos| {
            level.block_state(host, pos).is_some_and(|state| state.block() == key)
        });
        for (pos, _) in cells {
            if pos != event.pos {
                // TODO(Library): destroy_block cannot preserve Java's clicked-position/player loot context.
                let _ = level.destroy_block(host, pos, true, event.tool, false);
            }
        }
        // Let the ordinary player-break path remove the clicked block once.
        None
    }

    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut mod_api::UseItemOnEvent<'_>) -> Option<InteractionResult> {
        interact(host, event.state, event.click, 6, self.height);
        Some(InteractionResult::Success)
    }
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut mod_api::UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        interact(host, event.state, event.click, 6, self.height);
        Some(InteractionResult::Success)
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    for (id, height) in [("minecolonies:gate_iron", 8), ("minecolonies:gate_wood", 5)] {
        let block = registrar.block_key(id);
        registrar.block_part(block, Gate { height });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn finds_corner_columns_and_distinguishes_tops() {
        let blocks: HashSet<_> = [[0, 0, 0], [0, 1, 0], [1, 0, 0], [1, 1, 0], [1, 2, 0]].into();
        let cells = positions([1, 1, 0], [1, 0, 0], 6, 8, |p| blocks.contains(&p));
        assert_eq!(cells, vec![([0, 0, 0], false), ([0, 1, 0], true), ([1, 0, 0], false), ([1, 1, 0], false), ([1, 2, 0], true)]);
    }

    #[test]
    fn clockwise_direction_matches_java() {
        assert_eq!(clockwise("north"), Some([1, 0, 0]));
        assert_eq!(clockwise("east"), Some([0, 0, 1]));
        assert_eq!(clockwise("south"), Some([-1, 0, 0]));
        assert_eq!(clockwise("west"), Some([0, 0, -1]));
        assert_eq!(clockwise("up"), None);
    }

    #[test]
    fn shapes_match_gate_facing_and_open_collision() {
        let mut block = mod_api::Block::new("minecolonies:gate_wood", "minecraft:oak_door");
        configure(&mut block);
        let outline = block.shapes.unwrap();
        let collision = block.collision_shapes.unwrap();
        assert_eq!(outline.values["east"], vec![[0.3, 0.0, 0.0, 0.7, 1.0, 1.0]]);
        assert_eq!(outline.values["north"], vec![[0.0, 0.0, 0.3, 1.0, 1.0, 0.7]]);
        assert_eq!(collision.values["east,false"], outline.values["east"]);
        assert!(collision.values["east,true"].is_empty());
    }
}
