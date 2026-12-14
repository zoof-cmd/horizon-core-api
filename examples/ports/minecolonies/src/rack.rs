//! Deferred neighbour reconciliation for MineColonies double racks.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use mod_api::{HostBlockStates, HostTransaction};

#[derive(Default)]
struct Queue {
    ticks: HashMap<String, u64>,
    pending: Vec<Pending>,
    block: Option<mod_api::BlockKey>,
}

#[derive(Clone, Copy)]
struct Pending {
    dimension: &'static str,
    pos: [i32; 3],
    neighbour: [i32; 3],
    due: u64,
}

#[derive(Clone, Default)]
pub(crate) struct RackQueue(Arc<Mutex<Queue>>);

pub(crate) struct RackShape {
    pub queue: RackQueue,
}

#[mod_api::horizon_part]
impl mod_api::BlockPart for RackShape {
    fn contents_changed(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::ContentsChangedEvent) {
        refresh_contents(host, event.level, [event.pos.x, event.pos.y, event.pos.z]);
    }

    fn update_shape(
        &self,
        _: &mut dyn mod_api::LevelTicksHost,
        event: &mut mod_api::UpdateShapeEvent,
    ) -> Option<mod_api::BlockState> {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let neighbour = [event.neighbour_pos.x, event.neighbour_pos.y, event.neighbour_pos.z];
        if direction(pos, neighbour).is_none() {
            return None;
        }
        self.queue.enqueue(event.dimension.key().id(), pos, neighbour);
        None
    }
}

fn visible_variant(variant: &str, is_empty: bool) -> Option<&'static str> {
    match variant {
        "blockrackemptysingle" | "blockrackfullsingle" =>
            Some(if is_empty { "blockrackemptysingle" } else { "blockrackfullsingle" }),
        "blockrackempty" | "blockrackfull" =>
            Some(if is_empty { "blockrackempty" } else { "blockrackfull" }),
        _ => None,
    }
}

fn neighbour_pos(pos: [i32; 3], facing: &str) -> Option<[i32; 3]> {
    let (dx, dz) = match facing {
        "east" => (1, 0), "west" => (-1, 0), "south" => (0, 1), "north" => (0, -1),
        _ => return None,
    };
    Some([pos[0].checked_add(dx)?, pos[1], pos[2].checked_add(dz)?])
}

fn refresh_contents(host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef, pos: [i32; 3]) {
    let Some(state) = level.block_state(host, pos) else { return };
    let states = host.block_states();
    let Ok(Some(variant)) = state.property(&states, "variant") else { return };
    let Ok(Some(facing)) = state.property(&states, "facing") else { return };
    let variant = variant.to_owned();
    let facing = facing.to_owned();
    drop(states);
    let Some(here_empty) = empty(host, level, pos) else { return };
    let (visible_pos, visible_state, all_empty) = if double(&variant) {
        let Some(other_pos) = neighbour_pos(pos, &facing) else { return };
        if !level.is_loaded(host, other_pos) { return; }
        let Some(other) = level.block_state(host, other_pos) else { return };
        if other.block() != state.block() { return; }
        let states = host.block_states();
        let Ok(Some(other_variant)) = other.property(&states, "variant") else { return };
        let Ok(Some(other_facing)) = other.property(&states, "facing") else { return };
        let Some((_, opposite)) = direction(pos, other_pos) else { return };
        if !double(other_variant) || other_facing != opposite { return; }
        let other_variant = other_variant.to_owned();
        drop(states);
        let Some(other_empty) = empty(host, level, other_pos) else { return };
        if variant == "blockrackair" {
            if other_variant == "blockrackair" { return; }
            (other_pos, other, here_empty && other_empty)
        } else {
            (pos, state, here_empty && other_empty)
        }
    } else {
        (pos, state, here_empty)
    };
    let states = host.block_states();
    let Ok(Some(current)) = visible_state.property(&states, "variant") else { return };
    let Some(variant) = visible_variant(current, all_empty) else { return };
    let Ok(new_state) = visible_state.with(&states, "variant", variant) else { return };
    drop(states);
    if new_state != visible_state && level.block_state(host, visible_pos) == Some(visible_state) {
        let _ = level.set_block(host, visible_pos, new_state, mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS);
    }
}

/// Route mod-owned block-entity payload writes through this boundary so an
/// `Items` replacement refreshes the rack even when the engine sends no notice.
pub(crate) fn merge_data(
    host: &mut dyn mod_api::ServerHost,
    entity: mod_api::BlockEntityRef,
    data: mod_api::Compound,
) -> Result<bool, mod_api::BlockEntityError> {
    let inventory_changed = data.contains_key(&"Items".into());
    let location = if inventory_changed {
        entity.level(host).zip(entity.position(host))
    } else { None };
    let changed = entity.merge_data(host, data)?;
    if changed {
        if let Some((level, pos)) = location {
            let is_rack = level.block_state(host, pos)
                .and_then(|state| host.block_state_string(state))
                .is_some_and(|state| state.split('[').next() == Some("minecolonies:blockminecoloniesrack"));
            if is_rack { refresh_contents(host, level, pos); }
        }
    }
    Ok(changed)
}

fn direction(pos: [i32; 3], neighbour: [i32; 3]) -> Option<(&'static str, &'static str)> {
    match (i64::from(neighbour[0]) - i64::from(pos[0]), i64::from(neighbour[1]) - i64::from(pos[1]), i64::from(neighbour[2]) - i64::from(pos[2])) {
        (1, 0, 0) => Some(("east", "west")),
        (-1, 0, 0) => Some(("west", "east")),
        (0, 0, 1) => Some(("south", "north")),
        (0, 0, -1) => Some(("north", "south")),
        _ => None,
    }
}

fn double(variant: &str) -> bool {
    matches!(variant, "blockrackempty" | "blockrackfull" | "blockrackair")
}

#[derive(Debug, PartialEq, Eq)]
enum Action { Connect(bool), Single(bool), Hide }

fn decide(
    variant: &str,
    facing: &str,
    toward: &str,
    away: &str,
    other: Option<(&str, &str)>,
    here_empty: bool,
    other_empty: Option<bool>,
) -> Option<Action> {
    match other {
        Some((other_variant, _)) if !double(variant) && !double(other_variant) => {
            let other_empty = other_empty?;
            Some(Action::Connect(here_empty && other_empty))
        }
        Some((other_variant, other_facing)) if double(variant) && facing == toward => {
            if !double(other_variant) || other_facing != away {
                Some(Action::Single(here_empty))
            } else if variant != "blockrackair" && other_variant != "blockrackair" {
                Some(Action::Hide)
            } else { None }
        }
        None if double(variant) && facing == toward => Some(Action::Single(here_empty)),
        _ => None,
    }
}

fn empty(host: &dyn mod_api::ServerHost, level: mod_api::LevelRef, pos: [i32; 3]) -> Option<bool> {
    let data = host.block_entity(level, pos)?.data(host)?;
    match data.get(&"Items".into()) {
        None => Some(true),
        Some(mod_api::Tag::List(items)) => Some(items.is_empty()),
        _ => None,
    }
}

fn reconcile(host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef, block: mod_api::BlockKey, p: Pending) {
    if !level.is_loaded(host, p.pos) || !level.is_loaded(host, p.neighbour) { return; }
    let Some(here) = level.block_state(host, p.pos) else { return };
    let Some(other) = level.block_state(host, p.neighbour) else { return };
    if here.block() != block { return; }
    let Some((toward, away)) = direction(p.pos, p.neighbour) else { return };
    let states = host.block_states();
    let Ok(Some(variant)) = here.property(&states, "variant") else { return };
    let Ok(Some(facing)) = here.property(&states, "facing") else { return };
    let variant = variant.to_owned();
    let facing = facing.to_owned();
    let other_variant = if other.block() == block {
        match other.property(&states, "variant") {
            Ok(Some(v)) => Some(v.to_owned()),
            _ => return,
        }
    } else { None };
    let other_facing = if other_variant.is_some() {
        match other.property(&states, "facing") {
            Ok(Some(v)) => Some(v.to_owned()),
            _ => return,
        }
    } else { None };
    drop(states);

    let Some(here_empty) = empty(host, level, p.pos) else { return };
    let other_empty = if !double(&variant) && other_variant.as_deref().is_some_and(|v| !double(v)) {
        empty(host, level, p.neighbour)
    } else { None };
    let Some(action) = decide(
        &variant, &facing, toward, away,
        other_variant.as_deref().zip(other_facing.as_deref()), here_empty, other_empty,
    ) else { return };
    let (new_variant, new_facing, neighbour) = match action {
        Action::Connect(empty) => (if empty { "blockrackempty" } else { "blockrackfull" }, toward, Some(("blockrackair", away))),
        Action::Single(empty) => (if empty { "blockrackemptysingle" } else { "blockrackfullsingle" }, facing.as_str(), None),
        Action::Hide => ("blockrackair", facing.as_str(), None),
    };
    let states = host.block_states();
    let Ok(new_here) = here.with(&states, "variant", new_variant).and_then(|s| s.with(&states, "facing", new_facing)) else { return };
    let new_other = if let Some((variant, facing)) = neighbour {
        let Ok(state) = other.with(&states, "variant", variant).and_then(|s| s.with(&states, "facing", facing)) else { return };
        Some(state)
    } else { None };
    drop(states);
    let flags = mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS;
    let _result: Result<(), ()> = host.transaction(|host, _| {
        if level.block_state(host, p.pos) != Some(here)
            || level.block_state(host, p.neighbour) != Some(other) {
            return Err(());
        }
        if let Some(new_other) = new_other {
            if !matches!(level.set_block(host, p.neighbour, new_other, flags), Ok(true)) { return Err(()); }
            if level.block_state(host, p.pos) != Some(here) { return Err(()); }
        }
        if !matches!(level.set_block(host, p.pos, new_here, flags), Ok(true)) { return Err(()); }
        Ok(())
    });
}

impl RackQueue {
    fn enqueue(&self, dimension: &'static str, pos: [i32; 3], neighbour: [i32; 3]) {
        let mut queue = self.0.lock().unwrap();
        let due = queue.ticks.get(dimension).copied().unwrap_or(0).saturating_add(1);
        if !queue.pending.iter().any(|p| p.dimension == dimension && p.pos == pos && p.neighbour == neighbour) {
            queue.pending.push(Pending { dimension, pos, neighbour, due });
        }
    }
    fn take_due(&self, dimension: &str) -> (Vec<Pending>, Option<mod_api::BlockKey>) {
        let mut queue = self.0.lock().unwrap();
        let tick = queue.ticks.get(dimension).copied().unwrap_or(0);
        let mut due = Vec::new();
        queue.pending.retain(|p| {
            if p.dimension == dimension && p.due <= tick { due.push(*p); false } else { true }
        });
        (due, queue.block)
    }
    pub(crate) fn register(&self, r: &mut dyn mod_api::Registrar) {
        let block = r.block_key("minecolonies:blockminecoloniesrack");
        self.0.lock().unwrap().block = Some(block);
        r.block_part(block, RackShape { queue: self.clone() });
    }
    pub(crate) fn pre(&self, dimension: &str) {
        let mut queue = self.0.lock().unwrap();
        let tick = queue.ticks.entry(dimension.to_owned()).or_default();
        *tick = tick.saturating_add(1);
    }
    pub(crate) fn post(&self, host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef) {
        let Some(id) = level.dimension().id(host) else { return };
        let (pending, block) = self.take_due(&id);
        if let Some(block) = block {
            for p in pending { reconcile(host, level, block, p); }
        }
    }
    pub(crate) fn unload(&self, dimension: &str) {
        let mut queue = self.0.lock().unwrap();
        queue.pending.retain(|p| p.dimension != dimension);
        queue.ticks.remove(dimension);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_horizontal_adjacent_positions_form_a_pair() {
        assert_eq!(direction([0, 4, 0], [1, 4, 0]), Some(("east", "west")));
        assert_eq!(direction([0, 4, 0], [0, 5, 0]), None);
        assert_eq!(direction([i32::MIN, 0, 0], [i32::MAX, 0, 0]), None);
        assert!(double("blockrackair"));
        assert!(!double("blockrackfullsingle"));
    }
    #[test]
    fn queued_updates_wait_one_tick_deduplicate_and_respect_dimensions() {
        let queue = RackQueue::default();
        queue.pre("minecraft:overworld");
        queue.enqueue("minecraft:overworld", [1, 2, 3], [2, 2, 3]);
        queue.enqueue("minecraft:overworld", [1, 2, 3], [2, 2, 3]);
        assert!(queue.take_due("minecraft:overworld").0.is_empty());
        queue.pre("minecraft:the_nether");
        assert!(queue.take_due("minecraft:the_nether").0.is_empty());
        queue.pre("minecraft:overworld");
        assert_eq!(queue.take_due("minecraft:overworld").0.len(), 1);
        assert!(queue.take_due("minecraft:overworld").0.is_empty());
    }
    #[test]
    fn java_pairing_and_unpairing_recheck_current_states() {
        assert_eq!(decide("blockrackemptysingle", "north", "east", "west", Some(("blockrackfullsingle", "south")), true, Some(false)), Some(Action::Connect(false)));
        assert_eq!(decide("blockrackemptysingle", "north", "east", "west", Some(("blockrackemptysingle", "south")), true, Some(true)), Some(Action::Connect(true)));
        assert_eq!(decide("blockrackempty", "east", "east", "west", None, true, None), Some(Action::Single(true)));
        assert_eq!(decide("blockrackfull", "east", "east", "west", Some(("blockrackfull", "west")), false, None), Some(Action::Hide));
        assert_eq!(decide("blockrackempty", "east", "west", "east", None, true, None), None);
        assert_eq!(decide("blockrackemptysingle", "north", "east", "west", Some(("blockrackemptysingle", "south")), true, None), None);
    }
    #[test]
    fn inventory_changes_choose_java_visible_variants() {
        assert_eq!(visible_variant("blockrackempty", false), Some("blockrackfull"));
        assert_eq!(visible_variant("blockrackfull", true), Some("blockrackempty"));
        assert_eq!(visible_variant("blockrackemptysingle", false), Some("blockrackfullsingle"));
        assert_eq!(visible_variant("blockrackair", false), None);
        assert_eq!(neighbour_pos([i32::MAX, 0, 0], "east"), None);
    }
}
