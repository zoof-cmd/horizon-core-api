//! Event routing for the subsystems ported in later groups.
use crate::state::{self, State};
use horizon_core_api::fabric::{
    ServerLifecycleEvents, ServerPlayConnectionEvents, ServerTickEvents,
};
use horizon_core_api::interaction::UseBlockCallback;
use mod_api::{HostSide, InteractionResult, ServerHost};
use std::collections::{HashMap, HashSet};
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};

static TICK: AtomicU64 = AtomicU64::new(0);
static PLACING: AtomicU64 = AtomicU64::new(0);
static LOADED: Mutex<Option<HashSet<u128>>> = Mutex::new(None);
static SENT_BEDS: Mutex<Option<HashMap<u128, (String, Vec<i64>)>>> = Mutex::new(None);
static BROKEN_FURNACES: Mutex<Option<HashMap<[i32; 3], (u128, i64)>>> = Mutex::new(None);
static PLACEMENTS: Mutex<Vec<(String, [i32; 3], mod_api::BlockState)>> = Mutex::new(Vec::new());

pub fn register() {
    ServerLifecycleEvents::SERVER_STARTED.register(|host| {
        crate::wood::reset_runners();
        crate::mine::reset();
        crate::combat::reset();
        crate::home_guess::reset();
        TICK.store(0, Ordering::Relaxed);
        PLACING.store(0, Ordering::Relaxed);
        LOADED.lock().unwrap_or_else(|e| e.into_inner()).take();
        SENT_BEDS.lock().unwrap_or_else(|e| e.into_inner()).take();
        BROKEN_FURNACES
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        PLACEMENTS.lock().unwrap_or_else(|e| e.into_inner()).clear();
        // TODO(Fork): chunk tickets, crates/horizon-mod-vocab/src/host/levels.rs:
        // OwnLoading.разбудить needs per-dimension wake tickets with radius and TTL.
        let _ = state::read(host, state::OWN_LOADING);
    });
    ServerTickEvents::START_SERVER_TICK.register(|_| {
        PLACING.store(0, Ordering::Relaxed);
    });
    ServerTickEvents::END_SERVER_TICK.register(|host| {
        let tick = TICK.fetch_add(1, Ordering::Relaxed) + 1;
        if tick % 20 == 0 {
            future::bed_sync(host);
        }
        future::watch_tools(host);
    });
    ServerPlayConnectionEvents::DISCONNECT.register(|_, uuid, _| {
        if let Some(players) = LOADED.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            players.remove(&uuid);
        }
        if let Some(players) = SENT_BEDS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            players.remove(&uuid);
        }
    });
    // Borya's JOIN handler is already installed in borya::register.
    UseBlockCallback::EVENT.register(|host, event| future::bed_use(host, event));
    UseBlockCallback::EVENT.register(|host, event| future::craft_use(host, event));
}

pub fn world_loaded(uuid: u128) {
    LOADED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(HashSet::new)
        .insert(uuid);
}
pub fn reset_join(uuid: u128) {
    if let Some(players) = LOADED.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        players.remove(&uuid);
    }
}

fn presence_tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let Some(now) = level.game_time(host) else {
        return;
    };
    let Some(day) = level.day_time(host) else {
        return;
    };
    let seconds = if (13000..23000).contains(&day.rem_euclid(24000)) {
        2.0
    } else {
        1.0
    };
    let Ok(placed) = state::read(host, state::PLACED) else {
        return;
    };
    let mut samples = Vec::new();
    for player in host.players().server_players() {
        if player.is_spectator(host) != Some(false) || player.entity().level(host) != Some(level) {
            continue;
        }
        let Some(pos) = player.entity().position(host) else {
            continue;
        };
        let block = pos.map(|n| n.floor() as i32);
        if !state::nearby(&placed, block, 6, 1).is_empty() {
            samples.push((player.uuid(), block));
        }
    }
    let sweep = (TICK.load(Ordering::Relaxed) + 1) % 1200 == 0;
    if samples.is_empty() && !sweep {
        return;
    }
    let Ok(mut presence) = state::read(host, state::PRESENCE) else {
        return;
    };
    for (uuid, block) in samples {
        state::add_presence(&mut presence, uuid, block, now, seconds);
    }
    if sweep {
        state::sweep_presence(&mut presence, now);
    }
    if let Err(error) = state::write(host, state::PRESENCE, presence) {
        eprintln!("mcfriend: presence save: {error:?}");
    }
}

pub fn level_tick(host: &mut dyn ServerHost, level: mod_api::LevelRef) {
    if host.level(host.dimension()) != Some(level) {
        return;
    }
    commit_placements(host);
    // As in nearby_owned, only loaded companions of present players are ticked.
    for player in host.players().server_players() {
        if player.entity().level(host) != Some(level) {
            continue;
        }
        if let Some(entity) = crate::borya::nearby_owned(host, player) {
            if let Some(uuid) = entity.uuid(host) {
                if (TICK.load(Ordering::Relaxed) + 1) % 200 == 0 {
                    crate::home_guess::tick(host, player, entity, uuid);
                }
                if !crate::combat::tick(host, player, entity, uuid)
                    && !crate::home::sleep_tick(host, entity)
                    && !crate::mine::tick(host, entity, uuid)
                {
                    crate::wood::tick_borya(host, entity, uuid);
                }
            }
        }
    }
    if (TICK.load(Ordering::Relaxed) + 1) % 20 == 0 {
        presence_tick(host);
    }
    // TODO(group mobs): ЗлыеВокругБори.тик requires the custom natural-spawn
    // context and chunk tickets. Do not spawn unbounded hostile mobs as a substitute.
    future::hostile_tick(host);
}

pub fn entity_tick(host: &mut dyn ServerHost, event: &mod_api::EntityTickPostEvent<'_>) {
    if event.kind != "minecraft:cat" || event.dimension != host.dimension() {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    if !crate::borya::marked(host, entity) {
        return;
    }
    crate::skills::BoryaProgress::borya_exists(host);
    let Some(pos) = entity.position(host) else {
        return;
    };
    let Some(uuid) = entity.uuid(host) else {
        return;
    };
    let x = (pos[0].floor() as i32) >> 4;
    let z = (pos[2].floor() as i32) >> 4;
    let Ok(mut state) = state::read(host, state::OWN_LOADING) else {
        return;
    };
    if state::remember_chunk(&mut state, uuid, x, z) {
        if let Err(error) = state::write(host, state::OWN_LOADING, state) {
            eprintln!("mcfriend: own-loading save: {error:?}");
        }
    }
}

pub fn player_destroyed(host: &mut dyn ServerHost, event: &mod_api::PlayerDestroyedBlockEvent) {
    crate::wood::observe_player_chop(host, event);
    if let Ok(mut placed) = state::read(host, state::PLACED) {
        if state::mark(&mut placed, event.pos, false) {
            if let Err(error) = state::write(host, state::PLACED, placed) {
                eprintln!("mcfriend: placed save: {error:?}");
            }
        }
    }
    let Some(name) = host.block_state_string(event.state) else {
        return;
    };
    if name.split('[').next() != Some("minecraft:furnace") {
        return;
    }
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let Some(now) = host
        .level(host.dimension())
        .and_then(|level| level.game_time(host))
    else {
        return;
    };
    let mut table = BROKEN_FURNACES.lock().unwrap_or_else(|e| e.into_inner());
    let table = table.get_or_insert_with(HashMap::new);
    table.retain(|_, (_, when)| now >= *when && now - *when <= 200);
    table.insert(event.pos, (player.uuid(), now));
}

pub fn queue_placement(host: &mut dyn ServerHost, event: &mod_api::EntityPlaceEvent) {
    let Some(placer) = event.placer else { return };
    if !host
        .players()
        .server_players()
        .iter()
        .any(|player| player.entity() == placer)
    {
        return;
    }
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    // This hook is pre-write. End-of-tick state comparison rejects rolled-back
    // placements. TODO(Fork): exact BlockItem.useOn scope, including multi-block
    // and same-tick intermediate writes (entity_place.rs::entity_place).
    PLACEMENTS.lock().unwrap_or_else(|e| e.into_inner()).push((
        host.dimension().to_owned(),
        pos,
        event.state,
    ));
}

fn commit_placements(host: &mut dyn ServerHost) {
    let dimension = host.dimension();
    let selected = {
        let mut pending = PLACEMENTS.lock().unwrap_or_else(|e| e.into_inner());
        let (selected, others): (Vec<_>, Vec<_>) =
            pending.drain(..).partition(|(dim, _, _)| dim == dimension);
        *pending = others;
        selected
    };
    if selected.is_empty() {
        return;
    }
    let Some(level) = host.level(dimension) else {
        return;
    };
    let accepted: Vec<_> = selected
        .into_iter()
        .filter_map(|(_, pos, state)| (level.block_state(host, pos) == Some(state)).then_some(pos))
        .collect();
    if accepted.is_empty() {
        return;
    }
    let Ok(mut placed) = state::read(host, state::PLACED) else {
        return;
    };
    let changed = accepted.into_iter().fold(false, |changed, pos| {
        state::mark(&mut placed, pos, true) || changed
    });
    if changed {
        if let Err(error) = state::write(host, state::PLACED, placed) {
            eprintln!("mcfriend: placed save: {error:?}");
        }
    }
}

#[allow(dead_code)]
pub fn take_furnace_break(pos: [i32; 3], now: i64) -> Option<u128> {
    let mut table = BROKEN_FURNACES.lock().unwrap_or_else(|e| e.into_inner());
    let (uuid, time) = table.as_mut()?.remove(&pos)?;
    (now >= time && now - time <= 200).then_some(uuid)
}

mod future {
    use super::*;
    pub fn bed_sync(host: &mut dyn ServerHost) {
        let dimension = host.dimension().to_owned();
        let Some(level) = host.level(&dimension) else {
            return;
        };
        let players: Vec<_> = host
            .players()
            .server_players()
            .into_iter()
            .filter(|player| player.entity().level(host) == Some(level))
            .collect();
        let mut heads = Vec::new();
        // TODO(Fork): enumerate all loaded Boryas, including ones whose owners
        // are offline or farther than nearby_owned's 128-block search.
        for player in &players {
            let Some(entity) = crate::borya::nearby_owned(host, *player) else {
                continue;
            };
            let Some(pos) = crate::borya::bed_memory(host, entity).and_then(|bed| bed.head) else {
                continue;
            };
            if !level.is_loaded(host, pos) {
                continue;
            }
            let Some(state) = level.block_state(host, pos) else {
                continue;
            };
            let Some(value) = host.block_state_string(state) else {
                continue;
            };
            let Some((name, properties)) = value.split_once('[') else {
                continue;
            };
            let Some(key) = host.block_key(name) else {
                continue;
            };
            if host.block_in_tag(key, "minecraft:beds") == Some(true)
                && properties
                    .trim_end_matches(']')
                    .split(',')
                    .any(|p| p == "part=head")
            {
                heads.push(crate::state::pack(pos));
            }
        }
        heads.sort_unstable();
        heads.dedup();
        if heads.len() > 511 {
            eprintln!("mcfriend: too many beds for BoryaBeds frame");
            return;
        }
        for player in players {
            let unchanged = SENT_BEDS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_ref()
                .and_then(|sent| sent.get(&player.uuid()))
                .is_some_and(|(dim, sent)| dim == &dimension && sent == &heads);
            if !unchanged && crate::packets::send_beds(host, player, &heads).is_ok() {
                SENT_BEDS
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get_or_insert_with(HashMap::new)
                    .insert(player.uuid(), (dimension.clone(), heads.clone()));
            }
        }
    }
    pub fn hostile_tick(_: &mut dyn ServerHost) {}
    pub fn watch_tools(_: &mut dyn ServerHost) { /* TODO(group items): Wand.watchTools */
    }
    pub fn bed_use(
        side: &mut HostSide,
        event: &mut mod_api::RightClickBlockEvent<'_>,
    ) -> InteractionResult {
        let HostSide::Server(host) = side else {
            return InteractionResult::Pass;
        };
        let Some(player) = host.player(event.click.player) else {
            return InteractionResult::Pass;
        };
        let Some(head) = crate::packets::resolve_bed(*host, player, state::pack(event.click.pos))
        else {
            return InteractionResult::Pass;
        };
        let Some(level) = player.entity().level(*host) else {
            return InteractionResult::Pass;
        };
        let min = head.map(|n| f64::from(n) - 2.0);
        let max = head.map(|n| f64::from(n) + 3.0);
        let Some(entities) = level.entities_in(*host, min, max) else {
            return InteractionResult::Pass;
        };
        for entity in entities {
            if crate::borya::marked(*host, entity)
                && crate::borya::sleep_state(*host, entity).and_then(|sleep| sleep.sleeping_pos)
                    == Some(head)
                && crate::home::yield_bed(*host, entity)
            {
                return InteractionResult::Success;
            }
        }
        InteractionResult::Pass
    }
    pub fn craft_use(
        _: &mut HostSide,
        _: &mut mod_api::RightClickBlockEvent<'_>,
    ) -> InteractionResult {
        // TODO(group task): ДелаетВещи.щелчок.
        InteractionResult::Pass
    }
}
