//! Initial settlers. The mob type itself comes from the villager content template.
use std::collections::HashMap;
use std::sync::Mutex;

use minecolonies_colony::citizen::{CitizenData, NewCitizen};
use minecolonies_data::rand::{JavaRandom, Rand};
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, HostBlockStates, LevelRef, RandomSource, ServerHost, Tag};

const INITIAL_COUNT: usize = 4;

pub(crate) struct CitizenTimers {
    initial: i32,
    entity_check: i32,
    child: Option<i32>,
    is_day: bool,
    raid_pending: bool,
}

impl Default for CitizenTimers {
    fn default() -> Self {
        Self { initial: 600, entity_check: 6000, child: None, is_day: true, raid_pending: false }
    }
}

#[derive(Clone, Default, PartialEq, Eq)]
struct CitizenLink {
    colony: i32,
    citizen: i32,
}

fn encode(link: &CitizenLink) -> Result<Compound, AttachmentError> {
    Ok([("colony".into(), Tag::Int(link.colony)),
        ("citizen".into(), Tag::Int(link.citizen))].into())
}
fn decode(tag: &Compound) -> Result<CitizenLink, AttachmentError> {
    match (tag.get(&"colony".into()), tag.get(&"citizen".into())) {
        (Some(Tag::Int(colony)), Some(Tag::Int(citizen))) =>
            Ok(CitizenLink { colony: *colony, citizen: *citizen }),
        _ => Err(AttachmentError::Decode),
    }
}
static CITIZEN: AttachmentType<CitizenLink> = AttachmentType {
    namespace: "minecolonies", name: "citizen", default: CitizenLink::default,
    codec: Some(AttachmentCodec { encode, decode }), copy_on_death: false, sync: false,
};

#[derive(Debug, PartialEq, Eq)]
enum LinkDisposition { Existing, Attach, Conflict }

fn link_disposition(existing: Option<&CitizenLink>, expected: &CitizenLink) -> LinkDisposition {
    match existing {
        None => LinkDisposition::Attach,
        Some(existing) if existing == expected => LinkDisposition::Existing,
        Some(_) => LinkDisposition::Conflict,
    }
}

/// Reattach a loaded citizen only when its type and dimension match. Never
/// overwrite an existing attachment belonging to another citizen.
fn restore_link(host: &mut dyn ServerHost, level: LevelRef, entity: mod_api::EntityRef, colony: i32, citizen: i32) -> bool {
    if entity.level(host) != Some(level)
        || entity.kind(host).map(|kind| kind.id(host)).as_deref() != Some("minecolonies:citizen") {
        return false;
    }
    let expected = CitizenLink { colony, citizen };
    match CITIZEN.get_existing(host, Holder::Entity(entity.id())) {
        Ok(existing) => match link_disposition(existing.as_ref(), &expected) {
            LinkDisposition::Existing => true,
            LinkDisposition::Attach => CITIZEN.set(host, Holder::Entity(entity.id()), expected).is_ok(),
            LinkDisposition::Conflict => false,
        },
        Err(_) => false,
    }
}

fn find_saved_link(manager: &crate::colony_manager::ColonyManager, dimension: &str, uuid: u128) -> Option<CitizenLink> {
    let mut found = None;
    for colony in &manager.colonies {
        let Some(Tag::Int(colony_id)) = colony.get(&"id".into()) else { return None };
        if *colony_id <= 0 { return None; }
        for citizen in crate::colony_manager::ColonyManager::citizens(colony).ok()? {
            let Some(Tag::Int(citizen_id)) = citizen.get(&"id".into()) else { return None };
            if *citizen_id <= 0 { return None; }
            if crate::citizen::uuid::citizen_uuid(*citizen_id, *colony_id, dimension) == uuid {
                if found.is_some() { return None; }
                found = Some(CitizenLink { colony: *colony_id, citizen: *citizen_id });
            }
        }
    }
    found
}

/// Reconnect an entity loaded from disk as soon as it joins its server level.
pub(crate) fn entity_join(host: &mut dyn ServerHost, event: &mod_api::EntityJoinLevelEvent<'_>) {
    if !event.loaded_from_disk || event.kind != "minecolonies:citizen"
        || event.dimension != host.dimension() { return; }
    let Some(entity) = host.entity(event.entity) else { return };
    let Some(uuid) = entity.known_uuid(host) else { return };
    let Some(level) = entity.level(host) else { return };
    let Ok(manager) = crate::colony_manager::read_level(host) else { return };
    let Some(link) = find_saved_link(&manager, event.dimension, uuid) else { return };
    if !restore_link(host, level, entity, link.colony, link.citizen) {
        eprintln!("minecolonies: conflicting citizen entity for colony {}, citizen {}", link.colony, link.citizen);
    } else if let Some(colony) = manager.colonies.iter().find(|c|
        c.get(&"id".into()) == Some(&Tag::Int(link.colony))) {
        if let Ok(effects) = crate::research_effects::for_colony(colony) {
            let _ = crate::citizen::research_attributes::apply(host, entity, &effects);
        }
    }
}

/// Reapply modifiers to loaded, correctly linked entities after a research pass.
pub(crate) fn apply_colony_research(host: &mut dyn ServerHost, dimension: &str, colony: &Compound) {
    let Some(Tag::Int(id)) = colony.get(&"id".into()) else { return };
    let Ok(citizens) = crate::colony_manager::ColonyManager::citizens(colony) else { return };
    let Ok(effects) = crate::research_effects::for_colony(colony) else { return };
    for citizen in citizens {
        let Some(Tag::Int(citizen_id)) = citizen.get(&"id".into()) else { continue };
        let uuid = crate::citizen::uuid::citizen_uuid(*citizen_id, *id, dimension);
        let Some(entity) = host.entity_by_uuid(mod_api::EntityUuid(uuid)) else { continue };
        if quest_identity(host, entity) != Some((*id, *citizen_id)) { continue; }
        let _ = crate::citizen::research_attributes::apply(host, entity, &effects);
    }
}

pub(crate) fn tick_ai(
    host: &mut dyn ServerHost,
    event: &mod_api::EntityTickPostEvent<'_>,
    runtimes: &Mutex<HashMap<(String, u32), crate::citizen::ai_runtime::CitizenAi>>,
) {
    if event.kind != "minecolonies:citizen" || event.dimension != host.dimension() { return; }
    let key = (event.dimension.to_owned(), event.entity);
    let Ok(mut runtimes) = runtimes.lock() else { return };
    if !runtimes.contains_key(&key) {
        let Some(entity) = host.entity(event.entity) else { return };
        let Some(uuid) = entity.known_uuid(host) else { return };
        let Ok(Some(link)) = CITIZEN.get_existing(host, Holder::Entity(entity.id())) else { return };
        let Ok(manager) = crate::colony_manager::read_level(host) else { return };
        if find_saved_link(&manager, event.dimension, uuid).as_ref() != Some(&link) { return; }
        runtimes.insert(key.clone(), crate::citizen::ai_runtime::CitizenAi::new());
    }
    if let Some(ai) = runtimes.get_mut(&key) {
        ai.tick(|task, _, state, progress, worker| {
            let entity = host.entity(event.entity)?;
            let (colony_id, citizen_id) = quest_identity(host, entity)?;
            let manager = crate::colony_manager::read_level(host).ok()?;
            let colony = manager.colonies.iter().find(|colony|
                colony.get(&"id".into()) == Some(&Tag::Int(colony_id)))?;
            let records = crate::colony_manager::ColonyManager::citizens(colony).ok()?;
            let citizen = records.iter().find(|citizen|
                citizen.get(&"id".into()) == Some(&Tag::Int(citizen_id)))?;
            match task {
                crate::citizen::ai_runtime::Task::Decide => {
                    use minecolonies_colony::state_machine::CitizenAIState;
                    crate::citizen::sleep::decide(host, entity, colony, citizen, colony_id, citizen_id, state)
                        .or_else(|| crate::citizen::eat::start(host, entity, colony, citizen, state))
                        .or_else(|| {
                            let eligible = crate::citizen::worker_runtime::allowed(host, entity, colony, citizen)
                                && crate::citizen::worker_runtime::builder(colony, citizen).is_some();
                            if eligible && state == CitizenAIState::Idle { Some(CitizenAIState::Work) }
                            else if !eligible && matches!(state, CitizenAIState::Work | CitizenAIState::Working) {
                                *worker = None;
                                Some(CitizenAIState::Idle)
                            } else { None }
                        })
                }
                crate::citizen::ai_runtime::Task::Idle => {
                    crate::citizen::wander::tick(host, entity, citizen);
                    Some(minecolonies_colony::state_machine::CitizenAIState::Idle)
                }
                crate::citizen::ai_runtime::Task::Sleep => {
                    crate::citizen::sleep::walk_home(host, entity, colony, colony_id, citizen_id);
                    Some(minecolonies_colony::state_machine::CitizenAIState::Sleep)
                }
                crate::citizen::ai_runtime::Task::Eat =>
                    crate::citizen::eat::tick(host, &manager, colony, citizen, colony_id, citizen_id, progress),
                crate::citizen::ai_runtime::Task::Work => {
                    *worker = Some(crate::citizen::worker_runtime::BuilderRuntime::new());
                    Some(minecolonies_colony::state_machine::CitizenAIState::Working)
                }
                crate::citizen::ai_runtime::Task::Working => {
                    let mut world = crate::citizen::worker_runtime::builder(colony, citizen)?;
                    worker.as_mut()?.tick(host, entity, &mut world);
                    Some(minecolonies_colony::state_machine::CitizenAIState::Working)
                }
            }
        });
        if ai.healing_due() {
            let _ = heal_linked(host, event.entity);
        }
    }
}

fn heal_linked(host: &mut dyn ServerHost, id: u32) -> Option<()> {
    let entity = host.entity(id)?;
    let (colony_id, citizen_id) = quest_identity(host, entity)?;
    let manager = crate::colony_manager::read_level(host).ok()?;
    let colony = manager.colonies.iter().find(|colony|
        colony.get(&"id".into()) == Some(&Tag::Int(colony_id)))?;
    let citizens = crate::colony_manager::ColonyManager::citizens(colony).ok()?;
    let citizen = citizens.iter().find(|citizen| citizen.get(&"id".into()) == Some(&Tag::Int(citizen_id)))?;
    crate::citizen::healing::tick(host, entity, colony, citizen)
}

pub(crate) fn quest_identity(host: &mut dyn ServerHost, entity: mod_api::EntityRef) -> Option<(i32, i32)> {
    let link = CITIZEN.get_existing(host, Holder::Entity(entity.id())).ok()??;
    (link.colony > 0 && link.citizen > 0).then_some((link.colony, link.citizen))
}

fn center(colony: &Compound) -> Option<[i32; 3]> {
    let Tag::Compound(pos) = colony.get(&"center".into())? else { return None };
    let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) =
        (pos.get(&"x".into()), pos.get(&"y".into()), pos.get(&"z".into())) else { return None };
    Some([*x, *y, *z])
}

fn empty(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    level.block_state(host, pos)
        .and_then(|s| host.block_state_string(s))
        .is_some_and(|s| matches!(s.as_str(), "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"))
}
fn valid(host: &dyn ServerHost, level: LevelRef, p: [i32; 3]) -> bool {
    let Some(y1) = p[1].checked_add(1) else { return false };
    let Some(ym) = p[1].checked_sub(1) else { return false };
    empty(host, level, p) && empty(host, level, [p[0], y1, p[2]])
        && level.block_state(host, [p[0], ym, p[2]])
            .and_then(|s| host.block_states().is_solid_render(s)) == Some(true)
}
fn spawn_position(host: &dyn ServerHost, level: LevelRef, p: [i32; 3]) -> Option<[i32; 3]> {
    for radius in 0_i32..=5 {
        for x in -radius..=radius {
            for z in -radius..=radius {
                for y in -5_i32..=5 {
                    let (Some(x), Some(y), Some(z)) =
                        (p[0].checked_add(x), p[1].checked_add(y), p[2].checked_add(z)) else { continue };
                    let here = [x, y, z];
                    if valid(host, level, here) && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter().any(|(dx, dz)| valid(host, level, [x + dx, y, z + dz])) {
                        return Some(here);
                    }
                }
            }
        }
    }
    None
}

fn saved_position(citizen: &Compound, key: &str) -> Option<[i32; 3]> {
    let Tag::Compound(pos) = citizen.get(&key.into())? else { return None };
    let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) =
        (pos.get(&"x".into()), pos.get(&"y".into()), pos.get(&"z".into())) else { return None };
    Some([*x, *y, *z])
}

fn spawn_linked(
    host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3], colony: i32, citizen: i32, name: &str,
) -> Option<mod_api::EntityRef> {
    let uuid = crate::citizen::uuid::citizen_uuid(citizen, colony, dimension);
    if host.entity_by_uuid(mod_api::EntityUuid(uuid)).is_some() { return None; }
    let nbt: Compound = [("UUID".into(), crate::citizen::uuid::nbt_uuid(uuid))].into();
    let id = host.summon(dimension, "minecolonies:citizen",
        [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.1, f64::from(pos[2]) + 0.5], nbt)?;
    let entity = host.entity(id)?;
    if entity.known_uuid(host) != Some(uuid) {
        let _ = entity.discard(host);
        return None;
    }
    let Some(mob) = host.mob(entity) else { let _ = entity.discard(host); return None };
    if !mob.set_persistence_required(host)
        || CITIZEN.set(host, Holder::Entity(entity.id()), CitizenLink { colony, citizen }).is_err()
    {
        let _ = entity.discard(host);
        return None;
    }
    let _ = entity.set_custom_name(host, Some(mod_api::Text::literal(name.to_owned())));
    if let Ok(manager) = crate::colony_manager::read_level(host) {
        if let Some(data) = manager.colonies.iter().find(|c|
            c.get(&"id".into()) == Some(&Tag::Int(colony))) {
            if let Ok(effects) = crate::research_effects::for_colony(data) {
                let _ = crate::citizen::research_attributes::apply(host, entity, &effects);
            }
        }
    }
    Some(entity)
}

fn migrate_default_legacy(citizens: &mut [Compound], time: i64, colony: i32) -> bool {
    let mut changed = false;
    for citizen in citizens {
        if citizen.contains_key(&"newhappinesshandler".into()) { continue; }
        let id = match citizen.get(&"id".into()) { Some(Tag::Int(id)) => *id, _ => continue };
        let mut rand = JavaRandom::new(time ^ i64::from(colony) ^ i64::from(id));
        if crate::citizen::legacy_skills::migrate(citizen, 0, &mut rand) == Some(true) { changed = true; }
    }
    changed
}

fn has_close_subscriber(host: &mut dyn ServerHost, level: LevelRef, colony: i32) -> Option<bool> {
    for player in level.online_players(host)? {
        let Some(pos) = player.entity().position(host) else { continue };
        let block = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
        if !level.is_loaded(host, block) { continue; }
        let chunk = [block[0].div_euclid(16), block[2].div_euclid(16)];
        if crate::colony_manager::read_claim(host, chunk).ok()? == Some(colony) {
            return Some(true);
        }
    }
    Some(false)
}

/// Called every server level tick; Java processes settlers on the 500-tick colony pass.
pub(crate) fn tick(host: &mut dyn ServerHost, level: LevelRef, timers: &Mutex<HashMap<(LevelRef, i32), CitizenTimers>>) {
    if level.dimension().id(host).as_deref() != Some(host.dimension()) { return; }
    let Some(time) = level.game_time(host) else { return };
    if time % 500 != 0 { return; }
    let Ok(mut manager) = crate::colony_manager::read_level(host) else { return };
    let Ok(mut timers) = timers.lock() else { return };
    for i in 0..manager.colonies.len() {
        let colony = &manager.colonies[i];
        let Some(Tag::Int(id)) = colony.get(&"id".into()) else { continue };
        let id = *id;
        let Some(pos) = center(colony) else { continue };
        if host.block_entity(level, pos).is_none() { continue; }
        let Ok(mut citizens) = crate::colony_manager::ColonyManager::citizens(colony) else { continue };
        // Java loads all citizens before putAll, so the citizen collection is
        // empty while legacy skills are migrated. With the default happiness
        // handler social happiness is 0/0 (NaN); Java's `(int) NaN` is zero.
        // Saved custom happiness modifiers require the full live context.
        if migrate_default_legacy(&mut citizens, time, id) {
            crate::colony_manager::ColonyManager::set_citizens(&mut manager.colonies[i], citizens.clone());
            if let Err(error) = crate::colony_manager::write_level(host, manager.clone()) {
                eprintln!("minecolonies: cannot save migrated citizen skills: {error:?}");
                return;
            }
        }
        if let Some(day_time) = level.day_time(host) {
            let timer = timers.entry((level, id)).or_default();
            let mut is_day = timer.is_day;
            if crate::citizen::schedule::nightfall(&mut is_day, day_time) {
                let mut candidate = manager.colonies[i].clone();
                let raid_changed = match crate::raid_nbt::advance_unraided_night(&mut candidate, time) {
                    Ok(changed) => changed,
                    Err(error) => { eprintln!("minecolonies: raid night deferred: {error}"); false }
                };
                let mut changed = raid_changed;
                if has_close_subscriber(host, level, id) == Some(true) {
                    if crate::citizen::happiness_runtime::daily(&mut candidate, time).is_some() {
                        let Ok(updated) = crate::colony_manager::ColonyManager::citizens(&candidate) else { continue };
                        citizens = updated;
                        changed = true;
                    } else {
                        eprintln!("minecolonies: cannot reconstruct daily happiness for colony {id}");
                        continue;
                    }
                }
                if changed {
                    manager.colonies[i] = candidate;
                    if let Err(error) = crate::colony_manager::write_level(host, manager.clone()) {
                        eprintln!("minecolonies: cannot save night transition: {error:?}");
                        return;
                    }
                }
                if raid_changed {
                    let eligible = level.difficulty(host).is_some_and(|d| d != "peaceful")
                        && crate::permissions::read(&manager.colonies[i]).ok().is_some_and(|permissions|
                            host.players().server_players().into_iter().any(|player| {
                                let rank = permissions.rank_of(&crate::colony_manager::uuid_string(player.uuid()));
                                permissions.rank(rank).is_some_and(|rank| rank.colony_manager)
                            }));
                    if let Ok(raid) = crate::raid_nbt::load(&manager.colonies[i]) {
                        let config = minecolonies_colony::raids::RaidConfig::default();
                        if let Some(pending) = level.with_random(host, |random|
                            crate::raid_nbt::schedule_raid(&raid, timer.raid_pending, eligible, &config,
                                || random.next_double())) {
                            timer.raid_pending = pending;
                        }
                    }
                }
            }
            timer.is_day = is_day;
        }
        let Some(identities) = citizens.iter().map(crate::citizen::identity::Identity::read)
            .collect::<Option<Vec<_>>>() else { continue };
        let Some(level_value) = crate::citizen::schedule::townhall_level(&manager.colonies[i]) else { continue };
        let timer = timers.entry((level, id)).or_default();
        let Some(dimension) = level.dimension().id(host) else { continue };
        if crate::citizen::schedule::entity_check_due(&mut timer.entity_check) {
            for (index, identity) in identities.iter().enumerate() {
                let uuid = crate::citizen::uuid::citizen_uuid(identity.id, id, &dimension);
                if let Some(entity) = host.entity_by_uuid(mod_api::EntityUuid(uuid)) {
                    if !restore_link(host, level, entity, id, identity.id) {
                        eprintln!("minecolonies: conflicting citizen entity for colony {id}, citizen {}", identity.id);
                    }
                    continue;
                }
                // A missing loaded entity is not evidence that its saved chunk
                // has been loaded. Avoid replacing it while that chunk is away.
                if let Some(last) = saved_position(&citizens[index], "pos") {
                    if last != [0, 0, 0] && !level.is_loaded(host, last) { continue; }
                }
                let candidates = [saved_position(&citizens[index], "nextrespawnpos"),
                    saved_position(&citizens[index], "pos"), Some(pos)];
                let Some(spawn) = candidates.into_iter().flatten().filter(|p| *p != [0, 0, 0])
                    .find_map(|p| spawn_position(host, level, p)) else { continue };
                let Some(entity) = spawn_linked(host, &dimension, spawn, id, identity.id, &identity.name) else { continue };
                let position: Compound = [("x".into(), Tag::Int(spawn[0])), ("y".into(), Tag::Int(spawn[1])),
                    ("z".into(), Tag::Int(spawn[2]))].into();
                citizens[index].insert("pos".into(), Tag::Compound(position));
                citizens[index].remove(&"nextrespawnpos".into());
                crate::colony_manager::ColonyManager::set_citizens(&mut manager.colonies[i], citizens.clone());
                if let Err(error) = crate::colony_manager::write_level(host, manager.clone()) {
                    eprintln!("minecolonies: cannot save respawned citizen: {error:?}");
                    let _ = entity.discard(host);
                    return;
                }
            }
        }
        let mut rand = JavaRandom::new(time ^ i64::from(id));
        let child_timer = timer.child.get_or_insert_with(|| 6000 + rand.next_int(12000) as i32);
        let mut candidate = manager.colonies[i].clone();
        let cap = crate::research_effects::strength(host, id, "minecolonies:effects/citizencapaddition");
        let birth = cap.ok().and_then(|cap| crate::citizen::reproduction::birth(&mut candidate, child_timer, &mut rand, cap));
        if let Some((new_id, name, home)) = birth {
            let spawned = spawn_position(host, level, home)
                .and_then(|spawn| spawn_linked(host, &dimension, spawn, id, new_id, &name).map(|entity| (entity, spawn)));
            if let Some((_, spawn)) = &spawned {
                if let Ok(mut records) = crate::colony_manager::ColonyManager::citizens(&candidate) {
                    if let Some(record) = records.iter_mut().find(|c| c.get(&"id".into()) == Some(&Tag::Int(new_id))) {
                        record.insert("pos".into(), Tag::Compound([
                            ("x".into(), Tag::Int(spawn[0])), ("y".into(), Tag::Int(spawn[1])),
                            ("z".into(), Tag::Int(spawn[2])),
                        ].into()));
                    }
                    crate::colony_manager::ColonyManager::set_citizens(&mut candidate, records);
                }
            }
            manager.colonies[i] = candidate;
            if let Err(error) = crate::colony_manager::write_level(host, manager.clone()) {
                eprintln!("minecolonies: cannot save newborn: {error:?}");
                if let Some((entity, _)) = spawned { let _ = entity.discard(host); }
                return;
            }
            // Continue with fresh records on the next colony pass.
            continue;
        }
        if citizens.len() >= INITIAL_COUNT { continue; }
        if !crate::citizen::schedule::initial_settler_due(&mut timer.initial, level_value) { continue; }
        let Some(spawn) = spawn_position(host, level, pos) else { continue };
        let Some(citizen_id) = (1..=i32::MAX).find(|n| !identities.iter().any(|c| c.id == *n))
            else { continue };
        let uuid = crate::citizen::uuid::citizen_uuid(citizen_id, id, &dimension);
        let Some(names) = crate::citizen::names::for_colony(&manager.colonies[i]) else { continue };
        let taken: Vec<String> = identities.iter().map(|c| c.name.clone()).collect();
        let female_count = identities.iter().filter(|c| c.female).count();
        let mut rand = JavaRandom::new(time ^ i64::from(id) ^ uuid as i64);
        let mut citizen = CitizenData::new_civilian(&NewCitizen {
            id: citizen_id, names: &names, name_taken: &|s| taken.iter().any(|n| n == s),
            overall_happiness: 5.0, citizen_count: citizens.len(), initial_citizens: INITIAL_COUNT,
        }, &mut rand);
        citizen.female = if citizens.is_empty() { rand.next_bool() }
            else { (female_count as f64) < (citizens.len() as f64 / 2.0) };
        citizen.name = names.generate(&mut rand, citizen.female, &|s| taken.iter().any(|n| n == s));
        citizen.last_position = spawn;
        let Some(data) = crate::citizen::new_citizen_nbt(&citizen) else { continue };
        let Some(entity) = spawn_linked(host, &dimension, spawn, id, citizen_id, &citizen.name) else { continue };
        citizens.push(data);
        crate::colony_manager::ColonyManager::set_citizens(&mut manager.colonies[i], citizens);
        if let Err(error) = crate::colony_manager::write_level(host, manager.clone()) {
            eprintln!("minecolonies: cannot save citizen: {error:?}");
            let _ = entity.discard(host);
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loaded_entity_uuid_must_match_one_unambiguous_saved_citizen() {
        let citizen: Compound = [("id".into(), Tag::Int(3))].into();
        let colony: Compound = [
            ("id".into(), Tag::Int(2)),
            ("citizens".into(), Tag::List(vec![Tag::Compound(citizen.clone())])),
        ].into();
        let mut manager = crate::colony_manager::ColonyManager {
            colonies: vec![colony], ..Default::default()
        };
        let uuid = crate::citizen::uuid::citizen_uuid(3, 2, "minecraft:overworld");
        let link = find_saved_link(&manager, "minecraft:overworld", uuid).unwrap();
        assert_eq!((link.colony, link.citizen), (2, 3));
        assert!(find_saved_link(&manager, "minecraft:the_nether", uuid).is_none());
        crate::colony_manager::ColonyManager::set_citizens(&mut manager.colonies[0], vec![citizen.clone(), citizen]);
        assert!(find_saved_link(&manager, "minecraft:overworld", uuid).is_none());
    }
    #[test]
    fn restoring_a_link_never_replaces_a_different_citizen() {
        let expected = CitizenLink { colony: 2, citizen: 3 };
        assert_eq!(link_disposition(None, &expected), LinkDisposition::Attach);
        assert_eq!(link_disposition(Some(&expected), &expected), LinkDisposition::Existing);
        assert_eq!(link_disposition(Some(&CitizenLink { colony: 2, citizen: 4 }), &expected), LinkDisposition::Conflict);
        assert_eq!(link_disposition(Some(&CitizenLink { colony: 5, citizen: 3 }), &expected), LinkDisposition::Conflict);
    }
    #[test]
    fn migrates_default_legacy_skills_but_preserves_custom_happiness() {
        let legacy: Compound = [
            ("id".into(), Tag::Int(1)),
            ("levelMap".into(), Tag::List(vec![Tag::Compound([
                ("name".into(), Tag::String("builder".into())), ("level".into(), Tag::Int(20)),
            ].into())])),
        ].into();
        let mut custom = legacy.clone();
        custom.insert("id".into(), Tag::Int(2));
        custom.insert("newhappinesshandler".into(), Tag::List(vec![]));
        let mut citizens = vec![legacy, custom.clone()];
        assert!(migrate_default_legacy(&mut citizens, 100, 4));
        assert!(matches!(citizens[0].get(&"newSkills".into()), Some(Tag::Compound(_))));
        assert_eq!(citizens[1], custom);
        assert!(!migrate_default_legacy(&mut citizens, 100, 4));
    }

    #[test]
    fn link_roundtrips_java_keys() {
        let link = CitizenLink { colony: 2, citizen: 3 };
        let tag = encode(&link).unwrap();
        assert_eq!(tag.get(&"colony".into()), Some(&Tag::Int(2)));
        assert_eq!(decode(&tag).unwrap().citizen, 3);
    }

    #[test]
    fn saved_position_uses_java_compound_and_rejects_malformed() {
        let data: Compound = [
            ("nextrespawnpos".into(), Tag::Compound([
                ("x".into(), Tag::Int(-12)), ("y".into(), Tag::Int(64)),
                ("z".into(), Tag::Int(32)),
            ].into())),
            ("pos".into(), Tag::Compound([("x".into(), Tag::Int(1))].into())),
        ].into();
        assert_eq!(saved_position(&data, "nextrespawnpos"), Some([-12, 64, 32]));
        assert_eq!(saved_position(&data, "pos"), None);
        assert_eq!(saved_position(&data, "missing"), None);
    }
}
