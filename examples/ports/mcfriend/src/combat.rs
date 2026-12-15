//! Perception memory and the current server-side combat slice.
use std::collections::HashMap;

#[derive(Default)]
pub struct Enemies {
    seen: HashMap<u128, i64>,
    heard: HashMap<u128, i64>,
    first: HashMap<u128, i64>,
    now: i64,
}

impl Enemies {
    pub fn tick(&mut self, now: i64) {
        self.now = now;
        self.seen.retain(|_, time| now.saturating_sub(*time) <= 600);
        self.heard
            .retain(|_, time| now.saturating_sub(*time) <= 600);
        self.first
            .retain(|id, _| self.seen.contains_key(id) || self.heard.contains_key(id));
    }

    pub fn observe(&mut self, id: u128, seen: bool, heard: bool) {
        let was_known = self.immediate(id);
        if seen {
            self.seen.insert(id, self.now);
        }
        if heard {
            self.heard.insert(id, self.now);
        }
        if !was_known && self.immediate(id) {
            self.first.insert(id, self.now.saturating_sub(2));
        }
    }

    fn immediate(&self, id: u128) -> bool {
        [self.seen.get(&id), self.heard.get(&id)]
            .into_iter()
            .flatten()
            .any(|time| self.now.saturating_sub(*time) <= 200)
    }

    fn reacted(&self, id: u128) -> bool {
        self.first
            .get(&id)
            .is_none_or(|time| self.now.saturating_sub(*time) >= 4)
    }

    pub fn knows(&self, id: u128) -> bool {
        self.immediate(id) && self.reacted(id)
    }

    pub fn visible(&self, id: u128) -> bool {
        self.seen
            .get(&id)
            .is_some_and(|time| self.now.saturating_sub(*time) <= 5)
            && self.reacted(id)
    }

    pub fn nearest_visible(&self, candidates: &[(u128, f64)], radius: f64) -> Option<u128> {
        if !radius.is_finite() || radius < 0.0 {
            return None;
        }
        let mut closest = None;
        let mut best = radius * radius;
        for &(id, squared_distance) in candidates {
            if squared_distance.is_finite()
                && squared_distance >= 0.0
                && squared_distance <= best
                && self.visible(id)
            {
                best = squared_distance;
                closest = Some(id);
            }
        }
        closest
    }
}

#[derive(Default)]
struct Runtime {
    enemies: Enemies,
    attack_ready: i64,
    last_navigation: i64,
}

static COMBAT: std::sync::Mutex<Option<HashMap<u128, Runtime>>> = std::sync::Mutex::new(None);
struct TrackedHit {
    victim: u128,
    attacker: u128,
    kind: String,
}
static HIT_BY: std::sync::Mutex<Option<HashMap<u32, TrackedHit>>> = std::sync::Mutex::new(None);

pub fn reset() {
    COMBAT.lock().unwrap_or_else(|e| e.into_inner()).take();
    HIT_BY.lock().unwrap_or_else(|e| e.into_inner()).take();
}

/// A conservative subset of Уверенность.вес: unfamiliar and ranged mobs
/// cause retreat rather than an unsafe assumption that they are weak.
fn enemy_weight(kind: &str) -> f64 {
    match kind {
        "minecraft:zombie"
        | "minecraft:husk"
        | "minecraft:drowned"
        | "minecraft:zombie_villager" => 6.0,
        "minecraft:spider" | "minecraft:cave_spider" => 4.0,
        "minecraft:creeper"
        | "minecraft:skeleton"
        | "minecraft:stray"
        | "minecraft:wither_skeleton"
        | "minecraft:bogged" => 1000.0,
        _ => 50.0,
    }
}

struct ThreatCandidate {
    entity: mod_api::EntityRef,
    uuid: u128,
    kind: String,
    pos: [f64; 3],
    distance: f64,
    weight: f64,
    on_player: bool,
}

/// Returns true when combat or flight owns movement for this tick.
pub fn tick(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
    borya: mod_api::EntityRef,
    uuid: u128,
) -> bool {
    let Some(level) = borya.level(host) else {
        return false;
    };
    let Some(now) = level.game_time(host) else {
        return false;
    };
    let Some(pos) = borya.position(host) else {
        return false;
    };
    let Some(living) = host.living(borya) else {
        return false;
    };
    let Some(mob) = host.mob(borya) else {
        return false;
    };
    let Some(health) = living.health(host) else {
        return false;
    };
    let Some(max_health) = living.max_health(host) else {
        return false;
    };
    if health <= 0.0 || max_health <= 0.0 {
        return false;
    }
    let players: Vec<_> = host
        .players()
        .server_players()
        .into_iter()
        .map(|p| p.entity())
        .collect();
    let Some(entities) = level.entities_in(host, pos.map(|v| v - 16.0), pos.map(|v| v + 16.0))
    else {
        return false;
    };
    let mut guard = COMBAT.lock().unwrap_or_else(|e| e.into_inner());
    let runtime = guard
        .get_or_insert_with(HashMap::new)
        .entry(uuid)
        .or_default();
    runtime.enemies.tick(now);
    let mut candidates = Vec::new();
    for entity in entities {
        if entity == borya || entity == player.entity() {
            continue;
        }
        let Some(kind) = entity.kind(host).map(|key| key.id(host)) else {
            continue;
        };
        if !host.entity_type_is_enemy(&kind) {
            continue;
        }
        let Some(enemy) = host.mob(entity) else {
            continue;
        };
        let Some(target) = enemy.target(host).map(|target| target.entity()) else {
            continue;
        };
        let on_player = players.contains(&target);
        if target != borya && !on_player {
            continue;
        }
        let Some(enemy_living) = host.living(entity) else {
            continue;
        };
        if enemy_living.health(host).is_none_or(|hp| hp <= 0.0) {
            continue;
        }
        let Some(enemy_pos) = entity.position(host) else {
            continue;
        };
        let distance = (0..3).map(|i| (pos[i] - enemy_pos[i]).powi(2)).sum::<f64>();
        if distance > 256.0 {
            continue;
        }
        let Some(enemy_uuid) = entity.uuid(host) else {
            continue;
        };
        let visible = living.has_line_of_sight(host, entity) == Some(true);
        runtime.enemies.observe(enemy_uuid, visible, false);
        candidates.push(ThreatCandidate {
            entity,
            uuid: enemy_uuid,
            kind: kind.to_owned(),
            pos: enemy_pos,
            distance,
            weight: enemy_weight(&kind),
            on_player,
        });
    }
    let visible: Vec<_> = candidates.iter().map(|c| (c.uuid, c.distance)).collect();
    let chosen = runtime
        .enemies
        .nearest_visible(&visible, 16.0)
        .and_then(|id| candidates.iter().find(|c| c.uuid == id));
    let Some(target) = chosen else {
        if crate::borya::combat_active(host, borya) {
            let _ = mob.stop(host);
            if let Err(error) = crate::borya::set_combat_active(host, borya, false) {
                eprintln!("mcfriend: clear combat state: {error}");
            }
        }
        return false;
    };
    if crate::borya::sleep_state(host, borya).is_some_and(|state| state.sleeping())
        && !crate::home::yield_bed(host, borya)
    {
        return false;
    }
    if let Err(error) = crate::borya::set_combat_active(host, borya, true) {
        eprintln!("mcfriend: combat state: {error}");
        return false;
    }
    let danger = candidates
        .iter()
        .filter(|c| runtime.enemies.knows(c.uuid))
        .map(|c| {
            if c.on_player && c.weight < 50.0 {
                c.weight / 5.0
            } else {
                c.weight
            }
        })
        .sum::<f64>();
    let ratio = f64::from(health / max_health);
    let reserve = 10.0 * if ratio > 0.75 { 1.0 } else { ratio };
    let should_flee = !crate::skills::OpenSkills::fight() || danger > reserve;
    if should_flee {
        let dx = pos[0] - target.pos[0];
        let dz = pos[2] - target.pos[2];
        let length = dx.hypot(dz);
        let (dx, dz) = if length < 0.001 {
            (1.0, 0.0)
        } else {
            (dx / length, dz / length)
        };
        if now.saturating_sub(runtime.last_navigation) >= 10 {
            let _ = mob.move_to(host, [pos[0] + dx * 8.0, pos[1], pos[2] + dz * 8.0], 1.2);
            runtime.last_navigation = now;
        }
        return true;
    }
    if target.distance > 4.0 {
        if now.saturating_sub(runtime.last_navigation) >= 10 {
            let _ = mob.move_to(host, target.pos, 1.0);
            runtime.last_navigation = now;
        }
        return true;
    }
    let _ = mob.stop(host);
    if now >= runtime.attack_ready {
        // Fight.java deals 2 damage unarmed and waits 12 ticks. The damage
        // source keeps both direct and causing entity as Borya.
        runtime.attack_ready = now.saturating_add(12);
        {
            let mut hits = HIT_BY.lock().unwrap_or_else(|e| e.into_inner());
            let hits = hits.get_or_insert_with(HashMap::new);
            if hits.len() >= 4096 {
                hits.clear();
            }
            hits.insert(
                target.entity.id(),
                TrackedHit {
                    victim: target.uuid,
                    attacker: uuid,
                    kind: target.kind.clone(),
                },
            );
        }
        if target
            .entity
            .hurt(host, "minecraft:mob_attack", 2.0, Some(borya), Some(borya))
            == Some(true)
        {
            println!("mcfriend: combat hit");
        }
    }
    true
}

pub fn register() {
    horizon_core_api::entity_events::AFTER_DEATH.register(|host, event| {
        let Some(hit) = HIT_BY
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_mut()
            .and_then(|hits| hits.remove(&event.entity))
        else {
            return;
        };
        // The dying mob can be temporarily out of world lookup in this hook.
        if let Some(victim) = host.entity(event.entity) {
            if victim.uuid(host) != Some(hit.victim) {
                return;
            }
        }
        let Some(attacker) = host.entity_by_uuid(mod_api::EntityUuid(hit.attacker)) else {
            return;
        };
        if !crate::borya::marked(host, attacker)
            || host
                .living(attacker)
                .and_then(|living| living.health(host))
                .is_none_or(|health| health <= 0.0)
        {
            return;
        }
        if !host.entity_type_is_enemy(&hit.kind) {
            return;
        }
        let xp = enemy_weight(&hit.kind).min(50.0) as i32;
        crate::skills::FightProgress::add_xp(xp);
    });
    horizon_core_api::entity_events::ENTITY_UNLOAD.register(|_, _, id, _| {
        if let Some(hits) = HIT_BY.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            hits.remove(&id);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn danger_defaults_to_retreat_for_unknown_or_ranged_enemies() {
        assert_eq!(enemy_weight("minecraft:zombie"), 6.0);
        assert!(enemy_weight("minecraft:creeper") > 10.0);
        assert!(enemy_weight("example:unknown") > 10.0);
    }
    #[test]
    fn sight_has_reaction_delay_and_expires_before_memory() {
        let mut enemies = Enemies::default();
        enemies.tick(100);
        enemies.observe(1, true, false);
        assert!(!enemies.knows(1));
        enemies.tick(102);
        assert!(enemies.knows(1));
        assert!(enemies.visible(1));
        enemies.tick(106);
        assert!(!enemies.visible(1));
        assert!(enemies.knows(1));
        enemies.tick(301);
        assert!(!enemies.knows(1));
        assert!(enemies.seen.contains_key(&1));
        enemies.tick(701);
        assert!(!enemies.seen.contains_key(&1));
    }

    #[test]
    fn nearest_uses_visible_targets_and_radius() {
        let mut enemies = Enemies::default();
        enemies.tick(100);
        enemies.observe(1, true, false);
        enemies.observe(2, false, true);
        enemies.observe(3, true, false);
        enemies.tick(102);
        assert_eq!(
            enemies.nearest_visible(&[(1, 25.0), (2, 1.0), (3, 4.0)], 5.0),
            Some(3)
        );
        assert_eq!(enemies.nearest_visible(&[(1, 25.0)], 4.0), None);
    }
}
