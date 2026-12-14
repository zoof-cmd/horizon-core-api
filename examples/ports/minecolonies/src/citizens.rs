//! Initial settlers. The mob type itself comes from the villager content template.
use std::collections::HashMap;
use std::sync::Mutex;

use minecolonies_colony::citizen::{CitizenData, NewCitizen};
use minecolonies_data::names::NameStyle;
use minecolonies_data::rand::{JavaRandom, Rand};
use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, HostBlockStates, LevelRef, ServerHost, Tag};

const INITIAL_COUNT: usize = 4;

#[derive(Clone, Default)]
struct CitizenLink {
    colony: i32,
    citizen: i32,
    data: String,
}

fn encode(link: &CitizenLink) -> Result<Compound, AttachmentError> {
    Ok([("colony".into(), Tag::Int(link.colony)),
        ("citizen".into(), Tag::Int(link.citizen)),
        ("data".into(), Tag::String(link.data.as_str().into()))].into())
}
fn decode(tag: &Compound) -> Result<CitizenLink, AttachmentError> {
    match (tag.get(&"colony".into()), tag.get(&"citizen".into()), tag.get(&"data".into())) {
        (Some(Tag::Int(colony)), Some(Tag::Int(citizen)), Some(Tag::String(data))) =>
            Ok(CitizenLink { colony: *colony, citizen: *citizen, data: data.to_string_lossy() }),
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
        let mut citizens = match colony.get(&"citizens".into()) {
            Some(Tag::List(list)) => list.clone(),
            None => Vec::new(),
            _ => continue,
        };
        if citizens.len() >= INITIAL_COUNT { continue; }
        let interval = timers.entry((level, id)).or_insert(600);
        *interval -= 500;
        if *interval > 0 { continue; }
        let Some(spawn) = spawn_position(host, level, pos) else { *interval = 1200; continue };
        let Some(entity) = level.spawn_mob(host, "minecolonies:citizen",
            [f64::from(spawn[0]) + 0.5, f64::from(spawn[1]) + 0.1, f64::from(spawn[2]) + 0.5],
            mod_api::SpawnReason::Event) else { *interval = 1200; continue };
        let Some(uuid) = entity.known_uuid(host) else { let _ = entity.discard(host); continue };
        let Some(mob) = host.mob(entity) else { let _ = entity.discard(host); continue };
        if !mob.set_persistence_required(host) { let _ = entity.discard(host); continue; }
        let Ok(names_json) = serde_json::from_str(include_str!("../data/minecolonies/citizennames/english.json")) else {
            let _ = entity.discard(host); continue;
        };
        let Ok(names) = NameStyle::parse(&names_json) else { let _ = entity.discard(host); continue };
        let taken: Vec<String> = citizens.iter().filter_map(|t| match t {
            Tag::Compound(c) => match c.get(&"name".into()) {
                Some(Tag::String(s)) => Some(s.to_string_lossy()), _ => None,
            }, _ => None,
        }).collect();
        let female_count = citizens.iter().filter(|t| matches!(t, Tag::Compound(c)
            if matches!(c.get(&"female".into()), Some(Tag::Byte(1))))).count();
        let citizen_id = (1..=i32::MAX).find(|n| !citizens.iter().any(|c| matches!(c,
            Tag::Compound(c) if matches!(c.get(&"id".into()), Some(Tag::Int(id)) if id == n)))).unwrap_or(1);
        let mut rand = JavaRandom::new(time ^ i64::from(id) ^ uuid as i64);
        let mut citizen = CitizenData::new_civilian(&NewCitizen {
            id: citizen_id, names: &names, name_taken: &|s| taken.iter().any(|n| n == s),
            overall_happiness: 5.0, citizen_count: citizens.len(), initial_citizens: INITIAL_COUNT,
        }, &mut rand);
        citizen.female = if citizens.is_empty() { rand.next_bool() }
            else { (female_count as f64) < (citizens.len() as f64 / 2.0) };
        citizen.name = names.generate(&mut rand, citizen.female, &|s| taken.iter().any(|n| n == s));
        citizen.last_position = spawn;
        let data = citizen.to_json().to_string();
        let link = CitizenLink { colony: id, citizen: citizen_id, data: data.clone() };
        if CITIZEN.set(host, Holder::Entity(entity.id()), link).is_err() {
            let _ = entity.discard(host); continue;
        }
        let _ = entity.set_custom_name(host, Some(mod_api::Text::literal(citizen.name.clone())));
        let record: Compound = [
            ("id".into(), Tag::Int(citizen_id)), ("name".into(), Tag::String(citizen.name.as_str().into())),
            ("female".into(), Tag::Byte(i8::from(citizen.female))),
            ("uuid".into(), Tag::String(crate::colony_manager::uuid_string(uuid).as_str().into())),
            ("data".into(), Tag::String(data.as_str().into())),
        ].into();
        citizens.push(Tag::Compound(record));
        manager.colonies[i].insert("citizens".into(), Tag::List(citizens));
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
        let link = CitizenLink { colony: 2, citizen: 3, data: "{}".into() };
        let tag = encode(&link).unwrap();
        assert_eq!(tag.get(&"colony".into()), Some(&Tag::Int(2)));
        assert_eq!(decode(&tag).unwrap().citizen, 3);
    }
}
