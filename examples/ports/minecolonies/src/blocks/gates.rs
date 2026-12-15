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

pub(super) fn facing_from_yaw(yaw: f32) -> Option<&'static str> {
    if !yaw.is_finite() { return None; }
    Some(match ((yaw / 90.0 + 0.5).floor() as i32).rem_euclid(4) {
        0 => "south", 1 => "west", 2 => "north", _ => "east",
    })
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

fn air(host: &dyn ServerHost, level: mod_api::LevelRef, pos: Pos) -> bool {
    level.block_state(host, pos)
        .and_then(|state| host.block_state_string(state))
        .is_some_and(|id| matches!(id.as_str(), "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"))
}

fn place_part(host: &mut dyn ServerHost, level: mod_api::LevelRef, living: mod_api::LivingRef,
              hand: mod_api::Hand, stack: &mut mod_api::ItemStack, pos: Pos, state: BlockState) -> bool {
    if stack.count() <= 1 { return false; }
    let mut remaining = stack.clone();
    if remaining.set_count(stack.count() - 1).is_err() { return false; }
    if !matches!(living.set_hand_item(host, hand, Some(remaining.clone())), Ok(true)) { return false; }
    *stack = remaining;
    let _ = level.set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
    true
}

fn fill_column(host: &mut dyn ServerHost, level: mod_api::LevelRef, living: mod_api::LivingRef,
               hand: mod_api::Hand, stack: &mut mod_api::ItemStack, base: Pos, state: BlockState, height: i32) {
    for y in 1..height {
        let Some(pos) = offset(base, [0, 1, 0], y) else { break };
        let Some(above) = offset(pos, [0, 1, 0], 1) else { break };
        if !air(host, level, pos) || level.block_state(host, above).is_some_and(|s| s.block() == state.block()) { break; }
        if !place_part(host, level, living, hand, stack, pos, state) { break; }
    }
}

fn placing_hand(main_matches: bool, off_matches: bool) -> Option<mod_api::Hand> {
    match (main_matches, off_matches) {
        (true, false) => Some(mod_api::Hand::Main),
        (false, true) => Some(mod_api::Hand::Off),
        _ => None,
    }
}

struct GateItem { height: i32 }

#[mod_api::horizon_part]
impl mod_api::ItemPart for GateItem {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut mod_api::OnBlockPlacedByEvent<'_>) {
        let Some(player) = event.placer else { return };
        let Some(level) = player.entity().level(host) else { return };
        let Some(living) = host.living(player.entity()) else { return };
        let main = living.hand_item(host, mod_api::Hand::Main);
        let off = living.hand_item(host, mod_api::Hand::Off);
        // The hook omits the placing hand; never take an item from an ambiguous hand.
        let Some(hand) = placing_hand(main.as_ref() == Some(event.stack), off.as_ref() == Some(event.stack)) else { return };
        let states = host.block_states();
        let Ok(Some(facing)) = event.state.property(&states, "facing") else { return };
        let Some(right) = clockwise(facing) else { return };
        drop(states);
        let mut stack = event.stack.clone();
        fill_column(host, level, living, hand, &mut stack, event.pos, event.state, self.height);
        let left = [-right[0], 0, -right[2]];
        let mut remaining = 5;
        for direction in [left, right] {
            for distance in 1..6 {
                if remaining == 0 || stack.count() <= 1 { break; }
                let Some(pos) = offset(event.pos, direction, distance) else { break };
                let Some(next) = offset(pos, direction, 1) else { break };
                if !air(host, level, pos) || level.block_state(host, next).is_some_and(|s| s.block() == event.state.block()) { break; }
                if !place_part(host, level, living, hand, &mut stack, pos, event.state) { break; }
                fill_column(host, level, living, hand, &mut stack, pos, event.state, self.height);
                remaining -= 1;
            }
        }
    }
}

struct Gate { height: i32 }

#[mod_api::horizon_part]
impl BlockPart for Gate {
    fn state_for_placement(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
        let pos = event.context.pos;
        if pos.y >= level.min_y().saturating_add(level.height()) { return Some(None); }
        let above = [pos.x, pos.y.checked_add(1)?, pos.z];
        let state = level.block_state(above)?;
        if !matches!(level.state_block(state)?, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air") {
            // TODO(Library): LevelHost cannot ask canBeReplaced with the placement context.
            return None;
        }
        Some(level.state_with_property(event.state, "facing", facing_from_yaw(event.context.yaw)?))
    }

    fn update_shape(&self, level: &mut dyn mod_api::LevelTicksHost, event: &mut mod_api::UpdateShapeEvent) -> Option<BlockState> {
        level.state_with_property(event.state, "waterlogged", "false")
    }

    fn can_survive(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::CanSurviveEvent) -> Option<bool> {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let Some(check) = offset(pos, [x, y, z], 1) else { return Some(false) };
                    if level.block_state(check).is_some_and(|state| state.block() == event.state.block()) {
                        return Some(false);
                    }
                }
            }
        }
        // TODO(Library): LevelHost does not expose the support block's isFaceSturdy(UP).
        None
    }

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
        let item = registrar.item_key(id);
        registrar.item_part(item, GateItem { height });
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
    fn placement_facing_matches_java_yaw() {
        assert_eq!(facing_from_yaw(0.0), Some("south"));
        assert_eq!(facing_from_yaw(90.0), Some("west"));
        assert_eq!(facing_from_yaw(180.0), Some("north"));
        assert_eq!(facing_from_yaw(-90.0), Some("east"));
        assert_eq!(facing_from_yaw(f32::NAN), None);
    }

    #[test]
    fn placement_never_debits_an_ambiguous_hand() {
        assert_eq!(placing_hand(true, false), Some(mod_api::Hand::Main));
        assert_eq!(placing_hand(false, true), Some(mod_api::Hand::Off));
        assert_eq!(placing_hand(true, true), None);
        assert_eq!(placing_hand(false, false), None);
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
