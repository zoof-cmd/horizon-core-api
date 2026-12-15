//! Conservative live adapter for HomeGuess's placed-block zones and scoring.
//! TODO: port its full enclosure/exit search, contents, presence and natural
//! material accounting. Unknown or unloaded world reads refuse a candidate.
use crate::home::{Home, HomeFeatures, HomeMemory, HomeStage};
use mod_api::{BlockShapeKind, HostBlockStates, LevelRef, PlayerRef, ServerHost};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

static PENDING: Mutex<Option<HashMap<u128, Home>>> = Mutex::new(None);

pub fn reset() {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).take();
}

fn solid(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    if !level.is_loaded(host, pos) {
        return None;
    }
    let state = level.block_state(host, pos)?;
    Some(
        !level
            .block_shape(host, state, pos, BlockShapeKind::Collision)?
            .is_empty(),
    )
}

/// A conservative subset of HomeGuess's enclosure and roof evidence.
fn sheltered(
    mut solid: impl FnMut([i32; 3]) -> Option<bool>,
    center: [i32; 3],
    top: i32,
) -> Option<bool> {
    if solid(center)? {
        return Some(false);
    }
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let mut wall = false;
        for step in 1..=12 {
            let pos = [
                center[0].checked_add(dx * step)?,
                center[1],
                center[2].checked_add(dz * step)?,
            ];
            if solid(pos)? {
                wall = true;
                break;
            }
        }
        if !wall {
            return Some(false);
        }
    }
    let limit = top
        .max(center[1].checked_add(3)?)
        .min(center[1].checked_add(24)?);
    for y in center[1].checked_add(1)?..=limit {
        if solid([center[0], y, center[2]])? {
            return Some(true);
        }
    }
    Some(false)
}

fn stage_name(stage: HomeStage) -> &'static str {
    match stage {
        HomeStage::Building => "ПОСТРОЙКА",
        HomeStage::Shelter => "ВРЕМЯНКА",
        HomeStage::AlmostHome => "ПОЧТИ_ДОМ",
        HomeStage::Home => "ДОМ",
    }
}

fn candidate(
    host: &dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    placed: &HashSet<[i32; 3]>,
    zone: &crate::home_zones::Zone,
    now: i64,
) -> Option<Home> {
    let polygon = &zone.polygon;
    if polygon.len() < 3 || polygon.len() > 256 {
        return None;
    }
    let mut home = Home {
        x: polygon.iter().map(|p| p[0]).sum::<f64>() / polygon.len() as f64,
        z: polygon.iter().map(|p| p[1]).sum::<f64>() / polygon.len() as f64,
        low: zone.low,
        high: zone.high,
        corners_x: polygon.iter().map(|p| p[0] as f32).collect(),
        corners_z: polygon.iter().map(|p| p[1] as f32).collect(),
        owner: Some(player.uuid()),
        since: now,
        ..Home::default()
    };
    let mut features = HomeFeatures {
        clues: 1,
        ..HomeFeatures::default()
    };
    let mut material = [0u32; 4];
    let mut beds = Vec::new();
    for &pos in placed {
        if pos[1] < zone.low || pos[1] >= zone.high || !home.contains_bed(pos) {
            continue;
        }
        if !level.is_loaded(host, pos) {
            return None;
        }
        let state = level.block_state(host, pos)?;
        let value = host.block_state_string(state)?;
        let name = value.split('[').next()?;
        let key = host.block_key(name)?;
        let has = |tag| host.block_in_tag(key, tag) == Some(true);
        if has("minecraft:doors") {
            features.clues |= 1 << 3;
        } else if has("minecraft:beds") {
            features.clues |= 1 << 5;
            beds.push(pos);
        } else if matches!(
            name,
            "minecraft:chest" | "minecraft:trapped_chest" | "minecraft:barrel"
        ) {
            features.clues |= 1 << 6;
        } else if matches!(
            name,
            "minecraft:furnace" | "minecraft:blast_furnace" | "minecraft:smoker"
        ) {
            features.clues |= 1 << 9;
        } else if name == "minecraft:crafting_table" {
            features.clues |= 1 << 8;
        } else if host.block_states().light_emission(state)? > 0 {
            features.clues |= 1 << 10;
        } else if name.contains("glass") {
            features.clues |= 1 << 4;
        } else if solid(host, level, pos)? {
            let class = if has("minecraft:dirt") || name == "minecraft:cobblestone" {
                0
            } else if has("minecraft:base_stone_overworld") || name == "minecraft:stone" {
                1
            } else if has("minecraft:logs") || has("minecraft:planks") || name.ends_with("_wood") {
                2
            } else {
                3
            };
            material[class] += 1;
        }
    }
    if beds.is_empty() || beds.len() > 64 {
        return None;
    }
    // Require two distinct sheltered cells near a bed before calling this a
    // box with a roof. This fails closed for unsupported/open-sided structures.
    let mut sheltered_cells = HashSet::new();
    for bed in &beds {
        for dx in -1i32..=1 {
            for dz in -1i32..=1 {
                let sample = [
                    bed[0].checked_add(dx)?,
                    bed[1].checked_add(1)?,
                    bed[2].checked_add(dz)?,
                ];
                if home.contains_bed([sample[0], bed[1], sample[2]])
                    && sheltered(|pos| solid(host, level, pos), sample, zone.high)?
                {
                    sheltered_cells.insert(sample);
                }
            }
        }
    }
    if sheltered_cells.len() < 2 {
        return None;
    }
    features.clues |= (1 << 1) | (1 << 2);
    if sheltered_cells.len() <= 3 {
        features.clues |= 1 << 12;
    }
    if features.clues & (1 << 3) == 0 {
        features.clues |= 1 << 13;
    }
    let total: u32 = material.iter().sum();
    if total > 0 {
        for (fraction, count) in features.materials.iter_mut().zip(material) {
            *fraction = count as f32 / total as f32;
        }
    }
    if let Some(Some(respawn)) = player.respawn_config(host) {
        if respawn.position.dimension().to_string() == host.dimension() {
            let pos = respawn.position.pos();
            if home.contains_bed([pos.x, pos.y, pos.z]) {
                features.clues |= 1 << 14;
                home.sleeping = true;
            }
        }
    }
    home.probability = features.probability();
    let stage = HomeStage::from_probability(home.probability);
    if matches!(stage, HomeStage::Building | HomeStage::Shelter) {
        return None;
    }
    home.stage = stage_name(stage).into();
    Some(home)
}

/// Original BoryaBed chooses a second player-placed head in the main home,
/// excluding every player's saved respawn bed.
fn choose_bed(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    entity: mod_api::EntityRef,
    home: &Home,
    placed: &HashSet<[i32; 3]>,
) {
    if crate::borya::bed_memory(host, entity)
        .and_then(|bed| bed.head)
        .is_some()
    {
        return;
    }
    let mut player_beds = HashSet::new();
    for other in host.players().server_players() {
        if let Some(Some(respawn)) = other.respawn_config(host) {
            if respawn.position.dimension().to_string() == host.dimension() {
                let pos = respawn.position.pos();
                player_beds.insert([pos.x, pos.y, pos.z]);
            }
        }
    }
    let mut beds: Vec<_> = placed
        .iter()
        .filter_map(|pos| {
            let head = crate::home::bed_head(host, level, *pos)?;
            (home.contains_bed(head) && crate::home::bed_available(host, level, head) == Some(true))
                .then_some(head)
        })
        .collect();
    beds.sort_unstable();
    beds.dedup();
    if beds.len() < 2 {
        return;
    }
    let from = player
        .respawn_config(host)
        .flatten()
        .filter(|config| config.position.dimension().to_string() == host.dimension())
        .map(|config| {
            let pos = config.position.pos();
            [f64::from(pos.x), f64::from(pos.y), f64::from(pos.z)]
        })
        .unwrap_or([home.x, f64::from(home.low), home.z]);
    beds.sort_by(|a, b| {
        let distance = |p: &[i32; 3]| {
            (0..3)
                .map(|i| (f64::from(p[i]) - from[i]).powi(2))
                .sum::<f64>()
        };
        distance(a).total_cmp(&distance(b)).then(a.cmp(b))
    });
    if let Some(head) = beds.into_iter().find(|pos| !player_beds.contains(pos)) {
        if let Err(error) = crate::borya::set_bed_memory(
            host,
            entity,
            crate::home::BedMemory {
                head: Some(head),
                assigned: false,
            },
        ) {
            eprintln!("mcfriend: bed save: {error}");
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, player: PlayerRef, entity: mod_api::EntityRef, uuid: u128) {
    let Some(level) = entity.level(host) else {
        return;
    };
    let Some(center) = player
        .entity()
        .position(host)
        .map(|p| p.map(|v| v.floor() as i32))
    else {
        return;
    };
    let Some(now) = level.game_time(host) else {
        return;
    };
    let Ok(state) = crate::state::read(host, crate::state::PLACED) else {
        return;
    };
    let all: HashSet<_> = crate::state::cells(&state)
        .into_iter()
        .map(crate::state::unpack)
        .collect();
    let mut placed: HashSet<_> = all
        .iter()
        .copied()
        .filter(|p| (0..3).all(|i| (i64::from(p[i]) - i64::from(center[i])).abs() <= 48))
        .collect();
    // Grow structures crossing the 48-block scan edge as in HomeGuess.клетки.
    let mut queue: Vec<_> = placed
        .iter()
        .copied()
        .filter(|p| (0..3).any(|i| (i64::from(p[i]) - i64::from(center[i])).abs() == 48))
        .collect();
    while let Some(p) = queue.pop() {
        if placed.len() >= 32768 {
            return;
        }
        for dx in -1i32..=1 {
            for dy in -1i32..=1 {
                for dz in -1i32..=1 {
                    let (Some(x), Some(y), Some(z)) = (
                        p[0].checked_add(dx),
                        p[1].checked_add(dy),
                        p[2].checked_add(dz),
                    ) else {
                        continue;
                    };
                    let next = [x, y, z];
                    if all.contains(&next) && placed.insert(next) {
                        queue.push(next)
                    }
                }
            }
        }
    }
    // Zones currently use a quadratic overlap merge. Refuse oversized scans
    // rather than risking a long server tick; the original allows 32768.
    if placed.len() > 2048 {
        return;
    }
    let mut candidates: Vec<_> = crate::home_zones::zones(placed.iter().copied())
        .into_iter()
        .filter_map(|zone| candidate(host, level, player, &placed, &zone, now))
        .collect();
    candidates.sort_by(|a, b| b.probability.total_cmp(&a.probability));
    let proposal = candidates.into_iter().next();
    if let Some(home) = crate::borya::home_memory(host, entity).and_then(|memory| memory.home) {
        choose_bed(host, level, player, entity, &home, &placed);
    }
    let Ok(mut pending) = PENDING.lock() else {
        return;
    };
    let pending = pending.get_or_insert_with(HashMap::new);
    let Some(proposal) = proposal else {
        pending.remove(&uuid);
        return;
    };
    let Some(mut memory) = crate::borya::home_memory(host, entity) else {
        return;
    };
    if let Some(existing) = &memory.home {
        // Avoid changing an established home on partial evidence.
        if !existing.same_place(&proposal) {
            return;
        }
        pending.remove(&uuid);
        return;
    }
    let confirmed = pending
        .get(&uuid)
        .is_some_and(|p| p.same_place(&proposal) && p.stage == proposal.stage);
    if !confirmed {
        pending.insert(uuid, proposal);
        return;
    }
    pending.remove(&uuid);
    memory.assign(proposal);
    if let Err(error) = crate::borya::set_home_memory(host, entity, &memory) {
        eprintln!("mcfriend: home save: {error}");
    } else if let Some(home) = &memory.home {
        choose_bed(host, level, player, entity, home, &placed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enclosure_requires_four_walls_and_a_roof() {
        let world = |[x, y, z]: [i32; 3]| Some(y == 3 || x.abs() == 3 || z.abs() == 3);
        assert_eq!(sheltered(world, [0, 1, 0], 4), Some(true));
        let open = |[x, y, z]: [i32; 3]| Some(y == 3 || x == -3 || z.abs() == 3);
        assert_eq!(sheltered(open, [0, 1, 0], 4), Some(false));
        assert_eq!(sheltered(|_| None, [0, 1, 0], 4), None);
    }
}
