//! Initial homeward portion of `EntityAISleep`.
use minecolonies_colony::citizen::needs::{SleepCheck, should_go_sleep};
use minecolonies_colony::state_machine::CitizenAIState;
use mod_api::{Compound, ServerHost, Tag};

fn nbt_pos(data: &Compound, keys: [&str; 3]) -> Option<[i32; 3]> {
    let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) =
        (data.get(&keys[0].into()), data.get(&keys[1].into()), data.get(&keys[2].into())) else { return None };
    Some([*x, *y, *z])
}

/// Java chooses a bed by the resident's position in the assigned list. Java
/// HashSet ordering is not encoded in NBT, so multiple beds are ambiguous.
fn assigned_bed(colony: &Compound, citizen: i32) -> Option<[i32; 3]> {
    let Tag::Compound(manager) = colony.get(&"buildingManager".into())? else { return None };
    let Tag::List(buildings) = manager.get(&"buildings".into())? else { return None };
    let registry = minecolonies_colony::buildings::BuildingRegistry::minecolonies();
    let mut result = None;
    for entry in buildings {
        let Tag::Compound(building) = entry else { return None };
        let Tag::String(kind) = building.get(&"type".into())? else { return None };
        let Tag::Compound(location) = building.get(&"location".into())? else { return None };
        let pos = nbt_pos(location, ["x", "y", "z"])?;
        let model = minecolonies_colony::buildings::Building::new(&kind.to_string_lossy(), pos, "", "");
        let Some(key) = minecolonies_colony::population::living_module(&registry, &model) else { continue };
        let living = super::housing::read(building, key)?;
        if !living.residents.contains(&citizen) { continue; }
        if result.is_some() || living.residents.first() != Some(&citizen) { return None; }
        let source = match building.get(&"building_modules".into()) {
            Some(Tag::Compound(modules)) => match modules.get(&"bed".into()) {
                Some(Tag::Compound(bed)) => bed,
                None => building,
                _ => return None,
            },
            None => building,
            _ => return None,
        };
        let Some(Tag::List(beds)) = source.get(&"beds".into()) else { return None };
        let [Tag::Compound(bed)] = beds.as_slice() else { return None };
        result = Some(nbt_pos(bed, ["X", "Y", "Z"])?);
    }
    result
}

fn staged_sleep(
    manager: &crate::colony_manager::ColonyManager, colony_id: i32, citizen_id: i32,
    bed: Option<[i32; 3]>,
) -> Option<crate::colony_manager::ColonyManager> {
    let mut next = manager.clone();
    let colony = next.colonies.iter_mut().find(|colony|
        colony.get(&"id".into()) == Some(&Tag::Int(colony_id)))?;
    let records = crate::colony_manager::ColonyManager::citizens(colony).ok()?;
    let record = records.iter().find(|record| record.get(&"id".into()) == Some(&Tag::Int(citizen_id)))?;
    let names = super::names::for_colony(colony)?;
    let mut random = minecolonies_data::rand::JavaRandom::new(i64::from(citizen_id));
    let mut loaded = super::decode::read(record, &minecolonies_data::colony::Diseases::default(), &mut random,
        &mut |rng, female| names.generate(rng, female, &|_| false))?;
    loaded.model.asleep = bed.is_some();
    if let Some(pos) = bed {
        loaded.model.bed_pos = pos;
        loaded.model.happiness.reset(minecolonies_colony::citizen::happiness::SLEPTTONIGHT);
    } else {
        loaded.model.bed_pos = [0, 0, 0];
    }
    crate::colony_manager::ColonyManager::save_citizen(colony, &loaded).ok()?;
    Some(next)
}

/// Stage citizen data before changing the live entity; do not persist when the
/// host refuses the action. On save failure, attempt to undo the entity change.
fn set_sleeping(host: &mut dyn ServerHost, entity: mod_api::EntityRef,
    colony_id: i32, citizen_id: i32, bed: Option<[i32; 3]>) -> Option<()> {
    let manager = crate::colony_manager::read_level(host).ok()?;
    let next = staged_sleep(&manager, colony_id, citizen_id, bed)?;
    let living = host.living(entity)?;
    let old_bed = living.sleeping_pos(host);
    if let Some(pos) = bed {
        if !living.start_sleeping(host, pos) { return None; }
    } else if living.is_sleeping(host)? && !living.stop_sleeping(host) {
        return None;
    }
    if crate::colony_manager::write_level(host, next).is_err() {
        if bed.is_some() { let _ = living.stop_sleeping(host); }
        else if let Some(pos) = old_bed { let _ = living.start_sleeping(host, pos); }
        return None;
    }
    Some(())
}

fn wake_transition(day: i64, state: CitizenAIState) -> Option<CitizenAIState> {
    (day % 24_000 <= 10_600 && state == CitizenAIState::Sleep).then_some(CitizenAIState::Idle)
}

pub(crate) fn decide(
    host: &mut dyn ServerHost, entity: mod_api::EntityRef, colony: &Compound,
    citizen: &Compound, colony_id: i32, citizen_id: i32, state: CitizenAIState,
) -> Option<CitizenAIState> {
    let level = entity.level(host)?;
    let day = level.day_time(host)?;
    if day % 24_000 <= 10_600 {
        if matches!(citizen.get(&"asleep".into()), Some(Tag::Byte(v)) if *v != 0) {
            set_sleeping(host, entity, colony_id, citizen_id, None)?;
        }
        return wake_transition(day, state);
    }
    if state == CitizenAIState::Sleep { return None; }
    if matches!(citizen.get(&"asleep".into()), Some(Tag::Byte(v)) if *v != 0) {
        return Some(CitizenAIState::Sleep);
    }
    if !super::wander::eligible(citizen) { return None; }
    let home = super::view::home(colony, citizen_id)?;
    let pos = entity.position(host)?;
    if pos.iter().any(|v| !v.is_finite()) { return None; }
    let citizen_pos = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
    let invisible = entity.is_invisible(host)?;
    let longer = crate::research_effects::strength_or_zero(host, colony_id, "minecolonies:effects/workingdayhaddition").ok()?;
    should_go_sleep(&SleepCheck { home: Some(home), citizen: citizen_pos, invisible,
        deep_miner_work: None, day_time: day, work_longer: longer }).then_some(CitizenAIState::Sleep)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn colony() -> Compound {
        let citizen: Compound = [
            ("id".into(), Tag::Int(7)), ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())), ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())),
            ("future".into(), Tag::Int(13)),
        ].into();
        [
            ("id".into(), Tag::Int(1)),
            ("citizens".into(), Tag::List(vec![Tag::Compound(citizen)])),
            ("buildingManager".into(), Tag::Compound([
                ("buildings".into(), Tag::List(vec![Tag::Compound([
                    ("type".into(), Tag::String("minecolonies:residence".into())),
                    ("location".into(), Tag::Compound([
                        ("x".into(), Tag::Int(1)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(2)),
                    ].into())),
                    ("building_modules".into(), Tag::Compound([
                        ("living".into(), Tag::Compound([("residents".into(), Tag::IntArray(vec![7]))].into())),
                        ("bed".into(), Tag::Compound([("beds".into(), Tag::List(vec![Tag::Compound([
                            ("X".into(), Tag::Int(3)), ("Y".into(), Tag::Int(64)), ("Z".into(), Tag::Int(4)),
                        ].into())]))].into())),
                    ].into())),
                ].into())])),
            ].into())),
        ].into()
    }

    #[test]
    fn waking_transition_occurs_only_in_morning_from_sleep() {
        assert_eq!(wake_transition(24_000, CitizenAIState::Sleep), Some(CitizenAIState::Idle));
        assert_eq!(wake_transition(10_600, CitizenAIState::Sleep), Some(CitizenAIState::Idle));
        assert_eq!(wake_transition(10_601, CitizenAIState::Sleep), None);
        assert_eq!(wake_transition(24_000, CitizenAIState::Idle), None);
    }

    #[test]
    fn finds_unambiguous_assigned_bed_and_rejects_multiple_beds() {
        let mut colony = colony();
        assert_eq!(assigned_bed(&colony, 7), Some([3, 64, 4]));
        assert_eq!(assigned_bed(&colony, 8), None);
        let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else { panic!() };
        let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else { panic!() };
        let Tag::Compound(building) = &mut buildings[0] else { panic!() };
        let Some(Tag::Compound(modules)) = building.get_mut(&"building_modules".into()) else { panic!() };
        let Some(Tag::Compound(bed)) = modules.get_mut(&"bed".into()) else { panic!() };
        let Some(Tag::List(beds)) = bed.get_mut(&"beds".into()) else { panic!() };
        beds.push(beds[0].clone());
        assert_eq!(assigned_bed(&colony, 7), None);
    }

    #[test]
    fn staged_sleep_and_wake_preserve_unrelated_citizen_data() {
        let manager = crate::colony_manager::ColonyManager { colonies: vec![colony()], ..Default::default() };
        let asleep = staged_sleep(&manager, 1, 7, Some([3, 64, 4])).unwrap();
        let citizens = crate::colony_manager::ColonyManager::citizens(&asleep.colonies[0]).unwrap();
        assert_eq!(citizens[0].get(&"asleep".into()), Some(&Tag::Byte(1)));
        assert_eq!(citizens[0].get(&"future".into()), Some(&Tag::Int(13)));
        let awake = staged_sleep(&asleep, 1, 7, None).unwrap();
        let citizens = crate::colony_manager::ColonyManager::citizens(&awake.colonies[0]).unwrap();
        assert_eq!(citizens[0].get(&"asleep".into()), Some(&Tag::Byte(0)));
        assert_eq!(citizens[0].get(&"beds".into()), Some(&Tag::Compound([
            ("x".into(), Tag::Int(0)), ("y".into(), Tag::Int(0)), ("z".into(), Tag::Int(0)),
        ].into())));
        assert_eq!(citizens[0].get(&"future".into()), Some(&Tag::Int(13)));
    }
}

pub(crate) fn walk_home(host: &mut dyn ServerHost, entity: mod_api::EntityRef, colony: &Compound, colony_id: i32, citizen_id: i32) {
    let Some(home) = super::view::home(colony, citizen_id) else { return };
    let Some(level) = entity.level(host) else { return };
    if !level.is_loaded(host, home) { return; }
    if host.living(entity).and_then(|living| living.is_sleeping(host)) != Some(false) { return; }
    let Some(mob) = host.mob(entity) else { return };
    let Some(bed) = assigned_bed(colony, citizen_id) else { return };
    if !level.is_loaded(host, bed) { return; }
    let Some(pos) = entity.position(host) else { return };
    let distance = pos.iter().zip(bed).map(|(a, b)| (a - f64::from(b)).powi(2)).sum::<f64>();
    if distance <= 9.0 {
        let _ = set_sleeping(host, entity, colony_id, citizen_id, Some(bed));
    } else if mob.is_done(host) == Some(true) {
        // TODO(Library) EntityNavigationUtils.java::walkToPos: building-aware
        // pathing and arrival differ from the native point target.
        mob.move_to(host, [f64::from(bed[0]) + 0.5, f64::from(bed[1]), f64::from(bed[2]) + 0.5], 0.6);
    }
}
