//! Server-side close-subscriber tracking for colony notifications.
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use mod_api::{LevelRef, ServerHost};

#[derive(Default)]
struct Subscribers {
    chunks: HashMap<(String, u128), [i32; 2]>,
    members: HashMap<(String, i32), HashSet<u128>>,
}

impl Subscribers {
    fn observe(&mut self, dimension: &str, player: u128, chunk: [i32; 2], owner: Option<i32>) {
        let key = (dimension.to_owned(), player);
        if self.chunks.get(&key) == Some(&chunk) { return; }
        self.chunks.insert(key, chunk);
        if let Some(colony) = owner.filter(|id| *id > 0) {
            self.members.entry((dimension.to_owned(), colony)).or_default().insert(player);
        }
    }

    fn prune(&mut self, dimension: &str, snapshots: &HashMap<u128, Option<i32>>) {
        for ((dim, colony), members) in &mut self.members {
            if dim == dimension {
                members.retain(|uuid| snapshots.get(uuid) == Some(&Some(*colony)));
            }
        }
        self.chunks.retain(|(dim, uuid), _| dim != dimension || snapshots.contains_key(uuid));
    }

    fn has(&self, dimension: &str, colony: i32, player: u128) -> bool {
        self.members.get(&(dimension.to_owned(), colony)).is_some_and(|members| members.contains(&player))
    }
}

static SUBSCRIBERS: OnceLock<Mutex<Subscribers>> = OnceLock::new();
fn state() -> &'static Mutex<Subscribers> { SUBSCRIBERS.get_or_init(|| Mutex::new(Subscribers::default())) }

pub(crate) fn contains(dimension: &str, colony: i32, player: u128) -> bool {
    state().lock().ok().is_some_and(|state| state.has(dimension, colony, player))
}

pub(crate) fn logout(player: u128) {
    if let Ok(mut state) = state().lock() {
        state.chunks.retain(|(_, id), _| *id != player);
        for members in state.members.values_mut() { members.remove(&player); }
    }
}

pub(crate) fn clear() {
    if let Ok(mut state) = state().lock() { *state = Subscribers::default(); }
}

pub(crate) fn unload(dimension: &str) {
    if let Ok(mut state) = state().lock() {
        state.chunks.retain(|(dim, _), _| dim != dimension);
        state.members.retain(|(dim, _), _| dim != dimension);
    }
}

/// Java checks entering chunks every 100 player ticks and prunes close
/// subscribers on colony updates (20 ticks). Explicit subscriptions and exact
/// per-colony scheduling remain TODO(Port).
pub(crate) fn tick(host: &mut dyn ServerHost, level: LevelRef) -> Result<(), String> {
    let time = level.game_time(host).ok_or("level time unavailable")?;
    if time % 20 != 0 { return Ok(()); }
    let dimension = level.dimension().id(host).ok_or("dimension unavailable")?;
    let players = level.online_players(host).ok_or("online players unavailable")?;
    let mut snapshots = HashMap::new();
    let mut positions = Vec::new();
    for player in players {
        let living = host.living(player.entity()).ok_or("player living state unavailable")?;
        let alive = living.alive(host).ok_or("player alive state unavailable")?;
        let position = player.entity().position(host).ok_or("player position unavailable")?;
        if position.iter().any(|n| !n.is_finite() || *n < f64::from(i32::MIN) || *n > f64::from(i32::MAX)) {
            return Err("invalid player position".into());
        }
        let block = [position[0].floor() as i32, position[1].floor() as i32, position[2].floor() as i32];
        let chunk = [block[0].div_euclid(16), block[2].div_euclid(16)];
        let loaded = level.is_loaded(host, block);
        let owner = if alive && loaded {
            crate::colony_manager::read_claim(host, chunk).map_err(|error| format!("{error:?}"))?
        } else { None };
        snapshots.insert(player.uuid(), owner);
        if alive && loaded { positions.push((player.uuid(), chunk, owner)); }
    }
    let mut state = state().lock().map_err(|_| "subscriber lock poisoned")?;
    state.prune(&dimension, &snapshots);
    if time % 100 == 0 {
        for (uuid, chunk, owner) in positions { state.observe(&dimension, uuid, chunk, owner); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn membership_depends_on_chunk_transition_not_current_owner_alone() {
        let mut s = Subscribers::default();
        s.observe("overworld", 1, [0, 0], None);
        s.observe("overworld", 1, [0, 0], Some(3));
        assert!(!s.has("overworld", 3, 1));
        s.observe("overworld", 1, [1, 0], Some(3));
        assert!(s.has("overworld", 3, 1));
        s.prune("overworld", &[(1, Some(4))].into());
        assert!(!s.has("overworld", 3, 1));
        s.observe("overworld", 1, [2, 0], Some(4));
        assert!(s.has("overworld", 4, 1));
    }
    #[test]
    fn prune_is_dimension_scoped_and_drops_offline_players() {
        let mut s = Subscribers::default();
        s.observe("overworld", 1, [0, 0], Some(3));
        s.observe("nether", 2, [0, 0], Some(3));
        s.prune("overworld", &HashMap::new());
        assert!(!s.has("overworld", 3, 1));
        assert!(s.has("nether", 3, 2));
    }
}
