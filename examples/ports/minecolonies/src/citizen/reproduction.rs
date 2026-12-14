//! Conditions from Java `ReproductionManager` and `CitizenManager`.
//! World integration, parent selection and home assignment are still pending.
use minecolonies_data::rand::Rand;
use mod_api::{Compound, Tag};

const MIN_TIME: i32 = 20 * 60 * 5;
const INTERVAL: u32 = 20 * 60 * 10;

fn move_in(colony: &Compound) -> Option<bool> {
    let Some(settings) = colony.get(&"townhall_settings".into()) else { return Some(true) };
    let Tag::Compound(settings) = settings else { return None };
    let settings = match settings.get(&"settings".into()) {
        Some(Tag::Compound(nested)) => nested, Some(_) => return None, None => settings,
    };
    let Some(list) = settings.get(&"settingslist".into()) else { return Some(true) };
    let Tag::List(list) = list else { return None };
    for entry in list {
        let Tag::Compound(entry) = entry else { return None };
        if matches!(entry.get(&"key".into()), Some(Tag::String(key)) if key.to_string_lossy() == "minecolonies:kidspawn") {
            let Some(Tag::Compound(wrapper)) = entry.get(&"value".into()) else { return None };
            let Some(Tag::Compound(data)) = wrapper.get(&"Data".into()) else { return None };
            return match data.get(&"value".into()) { Some(Tag::Byte(value)) => Some(*value != 0), _ => None };
        }
    }
    Some(true)
}

/// Rehydrate only the fields used by the pure population model. All changes
/// are applied back to the original NBT in `housing::link_birth`.
pub(crate) fn birth(colony: &mut Compound, timer: &mut i32, rand: &mut dyn Rand, citizen_cap: Option<f64>) -> Option<(i32, String, [i32; 3])> {
    use minecolonies_colony::buildings::{Building, BuildingManager, BuildingRegistry, HiringMode};
    use minecolonies_colony::population::{living_module, Population, PopulationContext};
    use minecolonies_data::colony::Diseases;
    let names = super::names::for_colony(colony)?;
    let saved = crate::colony_manager::ColonyManager::citizens(colony).ok()?;
    let mut population = Population::new(rand);
    for data in &saved {
        let loaded = super::decode::read(data, &Diseases::default(), rand, &mut |rng, female|
            names.generate(rng, female, &|_| false))?;
        if population.citizens.insert(loaded.model.id, loaded.model).is_some() { return None; }
    }
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { return None };
    let Some(Tag::List(entries)) = manager.get(&"buildings".into()) else { return None };
    let registry = BuildingRegistry::minecolonies();
    let mut buildings = BuildingManager::default();
    let mut indexes = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let Tag::Compound(data) = entry else { return None };
        let Some(Tag::String(kind)) = data.get(&"type".into()) else { return None };
        let Some(Tag::Compound(position)) = data.get(&"location".into()) else { return None };
        let pos = match (position.get(&"x".into()), position.get(&"y".into()), position.get(&"z".into())) {
            (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) => [*x, *y, *z], _ => return None,
        };
        let mut b = Building::new(&kind.to_string_lossy(), pos, "", "");
        b.level = match data.get(&"schematicLevel".into()) { Some(Tag::Int(v)) => *v, None => 0, _ => return None };
        if let Some(key) = living_module(&registry, &b) {
            let living = super::housing::read(data, key)?;
            b.assigned.insert(key.to_owned(), living.residents);
            b.hiring_modes.insert(key.to_owned(), *HiringMode::ALL.get(living.hiring_mode as usize)?);
        }
        if buildings.buildings.insert(pos, b).is_some() { return None; }
        indexes.push((pos, index));
    }
    population.calculate_max(&registry, &buildings);
    if !child_attempt_due(timer, saved.len() as i32, population.max(citizen_cap), rand) { return None; }
    let visitors = match colony.get(&"visitManager".into()) {
        None => Vec::new(),
        Some(Tag::Compound(manager)) => match manager.get(&"visitors".into()) {
            None => Vec::new(),
            Some(Tag::List(visitors)) => visitors.iter().map(|visitor| {
                let Tag::Compound(visitor) = visitor else { return None };
                match visitor.get(&"female".into()) {
                    Some(Tag::Byte(female)) => Some(*female != 0),
                    None => Some(false),
                    _ => None,
                }
            }).collect::<Option<Vec<_>>>()?,
            _ => return None,
        },
        _ => return None,
    };
    let mut ctx = PopulationContext { names: &names, move_in: move_in(colony)?, auto_housing: true,
        overall_happiness: 5.0, initial_citizens: 4, rand };
    let id = population.try_spawn_child_with_visitors(&registry, &mut buildings, &mut ctx, citizen_cap, &visitors)?;
    let child = population.citizens.get(&id)?;
    let find_parent = |name: &str| if name.is_empty() { None } else {
        population.citizens.values().find(|c| c.id != id && c.name == name && c.children.contains(&id))
            .map(|c| c.id)
    };
    let parents = [find_parent(&child.parents.0), find_parent(&child.parents.1)];
    let (pos, building) = buildings.buildings.iter().find(|(_, b)| {
        living_module(&registry, b).is_some_and(|key| b.assigned.get(key).is_some_and(|ids| ids.contains(&id)))
    })?;
    let key = living_module(&registry, building)?;
    let index = indexes.iter().find(|(p, _)| p == pos)?.1;
    let name = child.name.clone();
    let mut child_nbt = super::new_citizen_nbt(child)?;
    // Position is set after a spawn location is selected by the server tick.
    child_nbt.insert("child".into(), Tag::Byte(1));
    super::housing::link_birth(colony, index, key, child_nbt, parents)?;
    Some((id, name, *pos))
}

/// Java `ReproductionManager.trySpawnChild` and `checkForBioParents`.
/// The sex flags include visitors as well as citizens.
pub(crate) fn can_try_birth(
    move_in: bool, current: i32, max: i32, initial: i32,
    has_male: bool, has_female: bool, has_spare_home: bool,
) -> bool {
    move_in && current < max && current >= 2.min(initial)
        && has_male && has_female && has_spare_home
}

/// Java `ReproductionManager.onColonyTick`, including its integer division:
/// when population is below `max(4, maxCitizens)`, the reset is zero.
pub(crate) fn child_attempt_due(
    timer: &mut i32, current: i32, max: i32, rand: &mut dyn Rand,
) -> bool {
    *timer = timer.wrapping_sub(500);
    if *timer > 0 { return false; }
    *timer = (MIN_TIME + rand.next_int(INTERVAL) as i32)
        .wrapping_mul(current / max.max(4));
    true
}

/// Java only sends a warning here; it does not prevent creation. Initial
/// citizens are forced and existing citizen data does not take this branch.
pub(crate) fn spawn_warning(
    is_new: bool, force: bool, max: i32, current_after_create: i32, research_max: f64,
) -> Option<&'static str> {
    if !is_new || force || max < current_after_create { return None; }
    if research_max <= f64::from(current_after_create) {
        Some("block.blockhuttownhall.messagemaxsize.research")
    } else {
        Some("block.blockhuttownhall.messagemaxsize.config")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;

    #[test]
    fn tick_birth_persists_residents_and_family() {
        use minecolonies_colony::citizen::{CitizenData, NewCitizen};
        let names = super::super::names::for_colony(&Compound::default()).unwrap();
        let mut rng = JavaRandom::new(42);
        let mut people = Vec::new();
        for id in 1..=2 {
            let mut c = CitizenData::new_civilian(&NewCitizen { id, names: &names,
                name_taken: &|_| false, overall_happiness: 5.0, citizen_count: (id - 1) as usize,
                initial_citizens: 4 }, &mut rng);
            c.name = format!("Parent {id}");
            c.female = id == 1;
            people.push(Tag::Compound(super::super::new_citizen_nbt(&c).unwrap()));
        }
        let home: Compound = [
            ("type".into(), Tag::String("minecolonies:residence".into())),
            ("location".into(), Tag::Compound([("x".into(), Tag::Int(4)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(5))].into())),
            ("schematicLevel".into(), Tag::Int(4)),
            ("residents".into(), Tag::IntArray(vec![1, 2])),
            ("unrelated".into(), Tag::Long(4)),
        ].into();
        let mut colony: Compound = [
            ("citizens".into(), Tag::List(people)),
            ("buildingManager".into(), Tag::Compound([("buildings".into(), Tag::List(vec![Tag::Compound(home)]))].into())),
        ].into();
        let mut timer = 500;
        let (id, _, pos) = birth(&mut colony, &mut timer, &mut rng, None).unwrap();
        assert_eq!((id, pos), (3, [4, 64, 5]));
        let people = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
        assert_eq!(people[2].get(&"child".into()), Some(&Tag::Byte(1)));
        let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { panic!() };
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else { panic!() };
        let Tag::Compound(home) = &buildings[0] else { panic!() };
        assert_eq!(super::super::housing::read(home, "living").unwrap().residents, vec![1, 2, 3]);
        assert_eq!(home.get(&"unrelated".into()), Some(&Tag::Long(4)));
    }

    #[test]
    fn disabled_move_in_is_respected() {
        let setting: Compound = [("key".into(), Tag::String("minecolonies:kidspawn".into())),
            ("value".into(), Tag::Compound([("Data".into(), Tag::Compound([
                ("value".into(), Tag::Byte(0))].into()))].into()))].into();
        let colony: Compound = [("townhall_settings".into(), Tag::Compound([
            ("settingslist".into(), Tag::List(vec![Tag::Compound(setting)]))].into()))].into();
        assert_eq!(move_in(&colony), Some(false));
    }

    #[test]
    fn visitor_gender_allows_birth_when_citizens_have_one_gender() {
        use minecolonies_colony::citizen::{CitizenData, NewCitizen};
        let names = super::super::names::for_colony(&Compound::default()).unwrap();
        let mut rng = JavaRandom::new(4);
        let mut people = Vec::new();
        for id in 1..=2 {
            let mut citizen = CitizenData::new_civilian(&NewCitizen {
                id, names: &names, name_taken: &|_| false, overall_happiness: 5.0,
                citizen_count: (id - 1) as usize, initial_citizens: 4,
            }, &mut rng);
            citizen.name = format!("Parent {id}");
            citizen.female = true;
            people.push(Tag::Compound(super::super::new_citizen_nbt(&citizen).unwrap()));
        }
        let mut colony: Compound = [
            ("citizens".into(), Tag::List(people)),
            ("visitManager".into(), Tag::Compound([("visitors".into(), Tag::List(vec![
                Tag::Compound([("female".into(), Tag::Byte(0))].into())
            ]))].into())),
            ("buildingManager".into(), Tag::Compound([("buildings".into(), Tag::List(vec![
                Tag::Compound([
                    ("type".into(), Tag::String("minecolonies:residence".into())),
                    ("location".into(), Tag::Compound([("x".into(), Tag::Int(4)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(5))].into())),
                    ("schematicLevel".into(), Tag::Int(4)),
                    ("residents".into(), Tag::IntArray(vec![1, 2])),
                ].into())
            ]))].into())),
        ].into();
        assert!(birth(&mut colony, &mut 500, &mut rng, None).is_some());
    }

    #[test]
    fn birth_requires_capacity_parents_home_and_move_in() {
        assert!(can_try_birth(true, 2, 3, 4, true, true, true));
        assert!(!can_try_birth(true, 3, 3, 4, true, true, true));
        assert!(!can_try_birth(false, 2, 3, 4, true, true, true));
        assert!(!can_try_birth(true, 2, 3, 4, false, true, true));
        assert!(!can_try_birth(true, 2, 3, 4, true, true, false));
        assert!(!can_try_birth(true, 1, 3, 4, true, true, true));
    }

    #[test]
    fn child_timer_uses_java_integer_division_and_zero_boundary() {
        let mut rand = JavaRandom::new(1);
        let mut timer = 500;
        assert!(child_attempt_due(&mut timer, 2, 5, &mut rand));
        assert_eq!(timer, 0);
        assert!(child_attempt_due(&mut timer, 2, 5, &mut rand));
        timer = 501;
        assert!(!child_attempt_due(&mut timer, 2, 5, &mut rand));
        assert_eq!(timer, 1);
    }

    #[test]
    fn warning_does_not_apply_to_forced_or_existing_citizens() {
        assert_eq!(spawn_warning(true, false, 4, 4, 4.0),
            Some("block.blockhuttownhall.messagemaxsize.research"));
        assert_eq!(spawn_warning(true, false, 4, 4, 25.0),
            Some("block.blockhuttownhall.messagemaxsize.config"));
        assert_eq!(spawn_warning(true, true, 4, 4, 4.0), None);
        assert_eq!(spawn_warning(false, false, 4, 4, 4.0), None);
        assert_eq!(spawn_warning(true, false, 4, 5, 4.0), None);
    }
}
