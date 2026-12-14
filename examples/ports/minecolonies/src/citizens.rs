//! Initial settlers. The mob type itself comes from the villager content template.
use std::collections::HashMap;
use std::sync::Mutex;

use minecolonies_colony::citizen::{CitizenData, NewCitizen};
use minecolonies_data::rand::{JavaRandom, Rand};
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, HostBlockStates, LevelRef, ServerHost, Tag};

const INITIAL_COUNT: usize = 4;

#[derive(Clone, Default)]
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

/// Called every server level tick; Java processes settlers on the 500-tick colony pass.
pub(crate) fn tick(host: &mut dyn ServerHost, level: LevelRef, timers: &Mutex<HashMap<(LevelRef, i32), i32>>) {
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
        let Some(identities) = citizens.iter().map(crate::citizen::identity::Identity::read)
            .collect::<Option<Vec<_>>>() else { continue };
        if citizens.len() >= INITIAL_COUNT { continue; }
        let Some(level_value) = crate::citizen::schedule::townhall_level(colony) else { continue };
        let interval = timers.entry((level, id)).or_insert(600);
        if !crate::citizen::schedule::initial_settler_due(interval, level_value) { continue; }
        let Some(spawn) = spawn_position(host, level, pos) else { *interval = 1200; continue };
        let Some(citizen_id) = (1..=i32::MAX).find(|n| !identities.iter().any(|c| c.id == *n))
            else { continue };
        let Some(dimension) = level.dimension().id(host) else { continue };
        let uuid = crate::citizen::uuid::citizen_uuid(citizen_id, id, &dimension);
        // Do not replace an already-loaded entity: it may have been saved
        // before the colony attachment was committed.
        if host.entity_by_uuid(mod_api::EntityUuid(uuid)).is_some() { continue; }
        let entity_nbt: Compound = [("UUID".into(), crate::citizen::uuid::nbt_uuid(uuid))].into();
        let Some(entity_id) = host.summon(&dimension, "minecolonies:citizen",
            [f64::from(spawn[0]) + 0.5, f64::from(spawn[1]) + 0.1, f64::from(spawn[2]) + 0.5],
            entity_nbt) else { continue };
        let Some(entity) = host.entity(entity_id) else { continue };
        if entity.known_uuid(host) != Some(uuid) { let _ = entity.discard(host); continue; }
        let Some(mob) = host.mob(entity) else { let _ = entity.discard(host); continue };
        if !mob.set_persistence_required(host) { let _ = entity.discard(host); continue; }
        let Some(names) = crate::citizen::names::for_colony(colony) else {
            let _ = entity.discard(host); continue;
        };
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
        let Some(data) = crate::citizen::new_citizen_nbt(&citizen) else {
            let _ = entity.discard(host); continue;
        };
        let link = CitizenLink { colony: id, citizen: citizen_id };
        if CITIZEN.set(host, Holder::Entity(entity.id()), link).is_err() {
            let _ = entity.discard(host); continue;
        }
        let _ = entity.set_custom_name(host, Some(mod_api::Text::literal(citizen.name.clone())));
        citizens.push(data);
        crate::colony_manager::ColonyManager::set_citizens(&mut manager.colonies[i], citizens);
        if let Err(error) = crate::colony_manager::write_level(host, manager.clone()) {
            eprintln!("minecolonies: cannot save citizen: {error:?}");
            let _ = entity.discard(host);
            return;
        }
        *interval = 1200;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn link_roundtrips_java_keys() {
        let link = CitizenLink { colony: 2, citizen: 3 };
        let tag = encode(&link).unwrap();
        assert_eq!(tag.get(&"colony".into()), Some(&Tag::Int(2)));
        assert_eq!(decode(&tag).unwrap().citizen, 3);
    }
}
