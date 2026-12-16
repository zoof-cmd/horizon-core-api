//! Atomic NBT updates for `WorkerBuildingModule` assignments.
use minecolonies_colony::buildings::{Building, BuildingRegistry};
use minecolonies_colony::jobs::Hiring;
use mod_api::{Compound, Tag};

pub(super) fn position(data: &Compound) -> Option<[i32; 3]> {
    let Tag::Compound(pos) = data.get(&"location".into())? else { return None };
    match (pos.get(&"x".into()), pos.get(&"y".into()), pos.get(&"z".into())) {
        (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) => Some([*x, *y, *z]),
        _ => None,
    }
}

fn building(data: &Compound) -> Option<Building> {
    let Tag::String(kind) = data.get(&"type".into())? else { return None };
    let mut b = Building::new(&kind.to_string_lossy(), position(data)?, "", "");
    b.level = match data.get(&"schematicLevel".into()) {
        None => 0, Some(Tag::Int(level)) => *level, _ => return None,
    };
    Some(b)
}

fn requests_clear(colony: &Compound, building: &Compound, citizen: i32) -> Option<bool> {
    let token = match building.get(&"DataStoreToken".into()) {
        None => return Some(true),
        Some(Tag::Compound(token)) => crate::request_nbt::read_token(token)?,
        _ => return None,
    };
    let Some(Tag::Compound(manager)) = colony.get(&"requestManager".into()) else { return None };
    let manager = crate::request_nbt::RequestNbt::read(manager)?;
    let (open, completed) = manager.building_requests(token, citizen).ok()?;
    Some(open.is_empty() && completed.is_empty())
}

fn cleanup_job(colony: &mut Compound, citizen: &Compound) -> Option<()> {
    // TODO(Port) group 5: route workplace reassignment (assign), direct remove,
    // and hut_removal::release_assigned through the cached job-request
    // transaction before cleaning up this store.
    let job = match citizen.get(&"job".into()) {
        None => return Some(()),
        Some(Tag::Compound(job)) => job,
        _ => return None,
    };
    match job.get(&"asyncRequests".into()) {
        None => {}
        Some(Tag::List(tokens)) if tokens.is_empty() => {}
        _ => return None,
    }
    let Some(Tag::String(kind)) = job.get(&"type".into()) else { return None };
    let entry = super::job_registry::get(&kind.to_string_lossy())?;
    if let Some(store_kind) = entry.store_kind() {
        let Some(Tag::Compound(token)) = job.get(&"DataStoreToken".into()) else { return None };
        crate::request_nbt::cleanup_job_store(colony, token, store_kind)?;
    }
    Some(())
}

pub(super) fn assigned_positions(colony: &Compound, id: i32, registry: &BuildingRegistry) -> Option<Vec<[i32; 3]>> {
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { return None };
    let Some(Tag::List(entries)) = manager.get(&"buildings".into()) else { return None };
    let mut positions = Vec::new();
    for entry in entries {
        let Tag::Compound(data) = entry else { return None };
        let b = building(data)?;
        for (module, _) in registry.workers(&b.type_id) {
            if super::housing::read(data, &module.key)?.residents.contains(&id) && !positions.contains(&b.pos) {
                positions.push(b.pos);
            }
        }
    }
    Some(positions)
}

pub(crate) fn apply_message(colony: &mut Compound, pos: [i32; 3], module_id: i32, id: i32, hire: bool, random: &mut mod_api::LegacyRandom) -> Option<bool> {
    let registry = BuildingRegistry::minecolonies();
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { return None };
    let Some(Tag::List(entries)) = manager.get(&"buildings".into()) else { return None };
    let data = entries.iter().find_map(|entry| match entry {
        Tag::Compound(data) if position(data) == Some(pos) => Some(data), _ => None,
    })?;
    let b = building(data)?;
    let definition = registry.get(&b.type_id)?;
    let key = definition.modules.get(usize::try_from(module_id).ok()?)?;
    if !registry.workers(&b.type_id).any(|(module, _)| &module.key == key) { return None; }
    let already_assigned = super::housing::read(data, key)?.residents.contains(&id);
    let mut next = colony.clone();
    let changed = if hire && !already_assigned {
        for old in assigned_positions(&next, id, &registry)? {
            crate::request_nbt::cancel_citizen_requests(&mut next, old, id).ok()?;
        }
        assign(&mut next, pos, key, id, random)?
    } else if hire { false }
        else { remove(&mut next, id)? };
    let mut citizens = crate::colony_manager::ColonyManager::citizens(&next).ok()?;
    let citizen = citizens.iter_mut().find(|c| c.get(&"id".into()) == Some(&Tag::Int(id)))?;
    let was_paused = matches!(citizen.get(&"paused".into()), Some(Tag::Byte(value)) if *value != 0);
    citizen.insert("paused".into(), Tag::Byte(0));
    crate::colony_manager::ColonyManager::set_citizens(&mut next, citizens);
    *colony = next;
    Some(changed || was_paused)
}

/// Assign one citizen, changing the worker modules and the job in a private
/// copy first. Unknown citizen, job, building and module tags are preserved.
pub(crate) fn assign(colony: &mut Compound, pos: [i32; 3], key: &str, id: i32, random: &mut mod_api::LegacyRandom) -> Option<bool> {
    let registry = BuildingRegistry::minecolonies();
    let mut next = colony.clone();
    let mut citizens = crate::colony_manager::ColonyManager::citizens(&next).ok()?;
    let citizen = citizens.iter().position(|c| c.get(&"id".into()) == Some(&Tag::Int(id)))?;
    let child = match citizens[citizen].get(&"child".into()) {
        None => false, Some(Tag::Byte(child)) => *child != 0, _ => return None,
    };
    let Some(Tag::Compound(manager)) = next.get_mut(&"buildingManager".into()) else { return None };
    let Some(Tag::List(entries)) = manager.get_mut(&"buildings".into()) else { return None };
    let target = entries.iter().position(|entry| match entry {
        Tag::Compound(b) => position(b) == Some(pos), _ => false,
    })?;
    let Tag::Compound(target_data) = &entries[target] else { return None };
    let mut target_building = building(target_data)?;
    let (module, worker) = registry.workers(&target_building.type_id).find(|(module, _)| module.key == key)?;
    if child != (module.kind == "ChildrenBuildingModule") { return Some(false); }
    let job_entry = super::job_registry::get(&worker.job)?;
    let living = super::housing::read(target_data, key)?;
    if living.residents.contains(&id) { return Some(false); }
    for (module, _) in registry.workers(&target_building.type_id) {
        target_building.assigned.insert(module.key.clone(), super::housing::read(target_data, &module.key)?.residents);
    }
    if Hiring::new(&registry).is_full(&target_building, key) { return Some(false); }
    let job_id = worker.job.clone();
    let mut new_fields = Compound::default();
    let can_create = job_entry.init_new_nbt(&mut new_fields);
    if !can_create && !matches!(citizens[citizen].get(&"job".into()),
        Some(Tag::Compound(job)) if job.get(&"type".into()) == Some(&Tag::String(job_id.as_str().into()))) {
        return None;
    }

    // The old work module is left before the new one is assigned.
    let mut had_assignment = false;
    for entry in entries.iter_mut() {
        let Tag::Compound(data) = entry else { return None };
        let b = building(data)?;
        for (module, _) in registry.workers(&b.type_id) {
            let mut residents = super::housing::read(data, &module.key)?.residents;
            if residents.contains(&id) {
                if requests_clear(colony, data, id) != Some(true) { return None; }
                had_assignment = true;
                residents.retain(|old| *old != id);
                super::housing::write_residents(data, &module.key, &residents)?;
            }
        }
    }
    if had_assignment {
        match citizens[citizen].get(&"job".into()) {
            None => {}
            Some(Tag::Compound(job)) => match job.get(&"asyncRequests".into()) {
                None => {}
                Some(Tag::List(tokens)) if tokens.is_empty() => {}
                _ => return None,
            },
            _ => return None,
        }
    }
    if had_assignment && !can_create { return None; }
    let Tag::Compound(target_data) = &mut entries[target] else { return None };
    let mut residents = super::housing::read(target_data, key)?.residents;
    residents.push(id);
    super::housing::write_residents(target_data, key, &residents)?;

    let mut job = match citizens[citizen].get(&"job".into()) {
        // An unbound job of the same type is reused on loading.
        Some(Tag::Compound(job)) if !had_assignment
            && job.get(&"type".into()) == Some(&Tag::String(job_id.as_str().into())) => job.clone(),
        Some(Tag::Compound(_)) | None => {
            if !can_create { return None; }
            new_fields.insert("type".into(), Tag::String(job_id.as_str().into()));
            new_fields.insert("asyncRequests".into(), Tag::List(Vec::new()));
            new_fields.insert("actionsDone".into(), Tag::Int(0));
            new_fields
        }
        _ => return None,
    };
    job.insert("workPos".into(), Tag::Compound([
        ("x".into(), Tag::Int(pos[0])), ("y".into(), Tag::Int(pos[1])), ("z".into(), Tag::Int(pos[2])),
    ].into()));
    let reused = !had_assignment && matches!(citizens[citizen].get(&"job".into()),
        Some(Tag::Compound(existing)) if existing.get(&"type".into()) == Some(&Tag::String(job_id.as_str().into())));
    if !reused {
        cleanup_job(&mut next, &citizens[citizen])?;
        if let Some(store_kind) = job_entry.store_kind() {
            let token = crate::request_nbt::allocate_job_store(&mut next, store_kind, random)?;
            job.insert("DataStoreToken".into(), token);
        }
    } else if let Some(store_kind) = job_entry.store_kind() {
        match job.get(&"DataStoreToken".into()) {
            Some(Tag::Compound(token)) => crate::request_nbt::valid_job_store(&next, token, store_kind)?,
            None => {
                let token = crate::request_nbt::allocate_job_store(&mut next, store_kind, random)?;
                job.insert("DataStoreToken".into(), token);
            }
            _ => return None,
        }
    }
    if matches!(job_entry.java_class,
        "JobBaker" | "JobSawmill" | "JobBlacksmith" | "JobStoneSmeltery" |
        "JobStonemason" | "JobCrusher" | "JobSifter" | "JobConcreteMixer" |
        "JobGlassblower" | "JobDyer" | "JobFletcher" | "JobMechanic" |
        "JobPlanter" | "JobFarmer" | "JobUndertaker" | "JobAlchemist" |
        "JobChef" | "JobLumberjack" | "JobEnchanter" | "JobNetherWorker") {
        job = super::job_registry::CrafterJobNbt::read(&job)?.write()?;
    } else if job_entry.java_class == "JobDeliveryman" {
        job = super::job_registry::DeliveryJobNbt::read(&job)?.write()?;
    }
    citizens[citizen].insert("job".into(), Tag::Compound(job));
    crate::colony_manager::ColonyManager::set_citizens(&mut next, citizens);
    *colony = next;
    Some(true)
}

/// Remove a citizen from every worker module, then clear their job atomically.
pub(crate) fn remove(colony: &mut Compound, id: i32) -> Option<bool> {
    let registry = BuildingRegistry::minecolonies();
    let mut next = colony.clone();
    for pos in assigned_positions(&next, id, &registry)? {
        crate::request_nbt::cancel_citizen_requests(&mut next, pos, id).ok()?;
    }
    let mut citizens = crate::colony_manager::ColonyManager::citizens(&next).ok()?;
    let citizen = citizens.iter().position(|c| c.get(&"id".into()) == Some(&Tag::Int(id)))?;
    match citizens[citizen].get(&"job".into()) {
        None => {}
        Some(Tag::Compound(job)) => match job.get(&"asyncRequests".into()) {
            None => {}
            Some(Tag::List(tokens)) if tokens.is_empty() => {}
            // TODO(Port) group 5: cancel these through RequestManager first.
            _ => return None,
        },
        _ => return None,
    }
    let Some(Tag::Compound(manager)) = next.get_mut(&"buildingManager".into()) else { return None };
    let Some(Tag::List(entries)) = manager.get_mut(&"buildings".into()) else { return None };
    let mut removed = false;
    for entry in entries.iter_mut() {
        let Tag::Compound(data) = entry else { return None };
        let b = building(data)?;
        for (module, _) in registry.workers(&b.type_id) {
            let mut residents = super::housing::read(data, &module.key)?.residents;
            if residents.contains(&id) {
                removed = true;
                residents.retain(|old| *old != id);
                super::housing::write_residents(data, &module.key, &residents)?;
            }
        }
    }
    cleanup_job(&mut next, &citizens[citizen])?;
    let had_job = citizens[citizen].remove(&"job".into()).is_some();
    crate::colony_manager::ColonyManager::set_citizens(&mut next, citizens);
    *colony = next;
    // TODO(Port) group 5: cancel citizen requests and move equipment on removal.
    Some(removed || had_job)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assign(colony: &mut Compound, pos: [i32; 3], key: &str, id: i32) -> Option<bool> {
        super::assign(colony, pos, key, id, &mut mod_api::LegacyRandom::new(1))
    }

    fn apply_message(colony: &mut Compound, pos: [i32; 3], module_id: i32, id: i32, hire: bool) -> Option<bool> {
        super::apply_message(colony, pos, module_id, id, hire, &mut mod_api::LegacyRandom::new(1))
    }

    fn fixture() -> Compound {
        [
            ("citizens".into(), Tag::List(vec![Tag::Compound([
                ("id".into(), Tag::Int(7)),
                ("child".into(), Tag::Byte(0)),
                ("opaque".into(), Tag::Long(8)),
                ("job".into(), Tag::Compound([
                    ("type".into(), Tag::String("minecolonies:builder".into())),
                    ("actionsDone".into(), Tag::Int(3)),
                    ("future".into(), Tag::LongArray(vec![1, -2])),
                ].into())),
            ].into())])),
            ("buildingManager".into(), Tag::Compound([("buildings".into(), Tag::List(vec![
                Tag::Compound([
                    ("type".into(), Tag::String("minecolonies:builder".into())),
                    ("location".into(), Tag::Compound([
                        ("x".into(), Tag::Int(1)), ("y".into(), Tag::Int(2)), ("z".into(), Tag::Int(3)),
                    ].into())),
                    ("schematicLevel".into(), Tag::Int(1)),
                    ("opaque".into(), Tag::Long(9)),
                ].into()),
            ]))].into())),
        ].into()
    }

    #[test]
    fn loads_unbound_job_and_persists_worker_without_losing_tags() {
        let mut colony = fixture();
        assert_eq!(assign(&mut colony, [1, 2, 3], "builder_work", 7), Some(true));
        assert_eq!(assign(&mut colony, [1, 2, 3], "builder_work", 7), Some(false));
        let citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
        let Some(Tag::Compound(job)) = citizens[0].get(&"job".into()) else { panic!() };
        assert_eq!(job.get(&"actionsDone".into()), Some(&Tag::Int(3)));
        assert_eq!(job.get(&"future".into()), Some(&Tag::LongArray(vec![1, -2])));
        assert!(matches!(job.get(&"workPos".into()), Some(Tag::Compound(_))));
        let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { panic!() };
        let Some(Tag::List(entries)) = manager.get(&"buildings".into()) else { panic!() };
        let Tag::Compound(b) = &entries[0] else { panic!() };
        assert_eq!(super::super::housing::read(b, "builder_work").unwrap().residents, vec![7]);
        assert_eq!(b.get(&"opaque".into()), Some(&Tag::Long(9)));
        assert_eq!(remove(&mut colony, 7), Some(true));
        assert!(crate::colony_manager::ColonyManager::citizens(&colony).unwrap()[0].get(&"job".into()).is_none());
        assert_eq!(remove(&mut colony, 7), Some(false));
    }

    #[test]
    fn invalid_assignment_does_not_change_colony() {
        let mut colony = fixture();
        let old = colony.clone();
        assert_eq!(assign(&mut colony, [1, 2, 3], "unknown", 7), None);
        assert_eq!(colony, old);
    }

    #[test]
    fn creates_miner_job_with_base_java_fields() {
        let mut colony = fixture();
        let mut citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
        citizens[0].remove(&"job".into());
        crate::colony_manager::ColonyManager::set_citizens(&mut colony, citizens);
        let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else { panic!() };
        let Some(Tag::List(entries)) = manager.get_mut(&"buildings".into()) else { panic!() };
        let Tag::Compound(building) = &mut entries[0] else { panic!() };
        building.insert("type".into(), Tag::String("minecolonies:miner".into()));
        assert_eq!(assign(&mut colony, [1, 2, 3], "miner_work", 7), Some(true));
        let citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
        let Some(Tag::Compound(job)) = citizens[0].get(&"job".into()) else { panic!() };
        assert_eq!(job.get(&"type".into()), Some(&Tag::String("minecolonies:miner".into())));
        assert_eq!(job.get(&"asyncRequests".into()), Some(&Tag::List(vec![])));
        assert_eq!(job.get(&"actionsDone".into()), Some(&Tag::Int(0)));
        assert_eq!(remove(&mut colony, 7), Some(true));
    }

    #[test]
    fn creates_fisher_job_with_empty_pond_list() {
        let mut colony = fixture();
        let mut citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
        citizens[0].remove(&"job".into());
        crate::colony_manager::ColonyManager::set_citizens(&mut colony, citizens);
        let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else { panic!() };
        let Some(Tag::List(entries)) = manager.get_mut(&"buildings".into()) else { panic!() };
        let Tag::Compound(building) = &mut entries[0] else { panic!() };
        building.insert("type".into(), Tag::String("minecolonies:fisherman".into()));
        assert_eq!(assign(&mut colony, [1, 2, 3], "fisher_work", 7), Some(true));
        let citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
        let Some(Tag::Compound(job)) = citizens[0].get(&"job".into()) else { panic!() };
        assert_eq!(job.get(&"type".into()), Some(&Tag::String("minecolonies:fisherman".into())));
        assert_eq!(job.get(&"newPonds".into()), Some(&Tag::List(vec![])));
    }

    #[test]
    fn hires_and_fires_crafter_and_deliveryman_with_colony_stores() {
        for (building_type, worker_key, job_type) in [
            ("minecolonies:baker", "baker_work", "minecolonies:baker"),
            ("minecolonies:deliveryman", "courier_work", "minecolonies:deliveryman"),
        ] {
            let mut colony = fixture();
            let mut citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
            citizens[0].remove(&"job".into());
            crate::colony_manager::ColonyManager::set_citizens(&mut colony, citizens);
            let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else { panic!() };
            let Some(Tag::List(entries)) = manager.get_mut(&"buildings".into()) else { panic!() };
            let Tag::Compound(building) = &mut entries[0] else { panic!() };
            building.insert("type".into(), Tag::String(building_type.into()));
            colony.insert("requestManager".into(), Tag::Compound([
                ("DataStores".into(), Tag::Compound([
                    ("NType".into(), Tag::Short(40)),
                    ("Data".into(), Tag::Compound([("List".into(), Tag::List(vec![]))].into())),
                ].into())),
            ].into()));
            assert_eq!(assign(&mut colony, [1, 2, 3], worker_key, 7), Some(true));
            let citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
            let Some(Tag::Compound(job)) = citizens[0].get(&"job".into()) else { panic!() };
            assert_eq!(job.get(&"type".into()), Some(&Tag::String(job_type.into())));
            let Some(Tag::Compound(token)) = job.get(&"DataStoreToken".into()) else { panic!() };
            assert!(crate::request_nbt::read_token(token).is_some());
            if job_type == "minecolonies:baker" {
                let Some(Tag::Compound(manager)) = colony.get_mut(&"requestManager".into()) else { panic!() };
                let Some(Tag::Compound(stores)) = manager.get_mut(&"DataStores".into()) else { panic!() };
                let Some(Tag::Compound(data)) = stores.get_mut(&"Data".into()) else { panic!() };
                let Some(Tag::List(stores)) = data.get_mut(&"List".into()) else { panic!() };
                let Tag::Compound(entry) = &mut stores[0] else { panic!() };
                let Some(Tag::Compound(value)) = entry.get_mut(&"Value".into()) else { panic!() };
                let Some(Tag::Compound(data)) = value.get_mut(&"Data".into()) else { panic!() };
                data.insert("AssignedList".into(), Tag::List(vec![Tag::Int(123)]));
                let before = colony.clone();
                assert_eq!(remove(&mut colony, 7), None);
                assert_eq!(colony, before);
                let Some(Tag::Compound(manager)) = colony.get_mut(&"requestManager".into()) else { panic!() };
                let Some(Tag::Compound(stores)) = manager.get_mut(&"DataStores".into()) else { panic!() };
                let Some(Tag::Compound(data)) = stores.get_mut(&"Data".into()) else { panic!() };
                let Some(Tag::List(stores)) = data.get_mut(&"List".into()) else { panic!() };
                let Tag::Compound(entry) = &mut stores[0] else { panic!() };
                let Some(Tag::Compound(value)) = entry.get_mut(&"Value".into()) else { panic!() };
                let Some(Tag::Compound(data)) = value.get_mut(&"Data".into()) else { panic!() };
                data.insert("AssignedList".into(), Tag::List(vec![]));
            }
            assert_eq!(remove(&mut colony, 7), Some(true));
            let Some(Tag::Compound(manager)) = colony.get(&"requestManager".into()) else { panic!() };
            let Some(Tag::Compound(stores)) = manager.get(&"DataStores".into()) else { panic!() };
            let Some(Tag::Compound(data)) = stores.get(&"Data".into()) else { panic!() };
            assert_eq!(data.get(&"List".into()), Some(&Tag::List(vec![])));
        }
    }

    #[test]
    fn crafter_and_deliveryman_allocate_missing_job_store_by_default() {
        for (building_type, worker_key, job_type, store_kind) in [
            ("minecolonies:baker", "baker_work", "minecolonies:baker", crate::request_nbt::JobStoreKind::Crafter),
            ("minecolonies:deliveryman", "courier_work", "minecolonies:deliveryman", crate::request_nbt::JobStoreKind::Delivery),
        ] {
            let mut colony = fixture();
            let mut citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
            citizens[0].insert("job".into(), Tag::Compound([
                ("type".into(), Tag::String(job_type.into())), ("future".into(), Tag::Long(17)),
            ].into()));
            crate::colony_manager::ColonyManager::set_citizens(&mut colony, citizens);
            let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else { panic!() };
            let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else { panic!() };
            let Tag::Compound(building) = &mut buildings[0] else { panic!() };
            building.insert("type".into(), Tag::String(building_type.into()));
            colony.insert("requestManager".into(), Tag::Compound([
                ("DataStores".into(), Tag::Compound([
                    ("NType".into(), Tag::Short(40)),
                    ("Data".into(), Tag::Compound([("List".into(), Tag::List(vec![]))].into())),
                ].into())),
            ].into()));
            assert_eq!(assign(&mut colony, [1, 2, 3], worker_key, 7), Some(true));
            let citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
            let Some(Tag::Compound(job)) = citizens[0].get(&"job".into()) else { panic!() };
            let Some(Tag::Compound(token)) = job.get(&"DataStoreToken".into()) else { panic!() };
            assert!(crate::request_nbt::valid_job_store(&colony, token, store_kind).is_some());
            assert_eq!(job.get(&"future".into()), Some(&Tag::Long(17)));
        }
    }

    #[test]
    fn message_uses_registry_module_index_and_unpauses() {
        let mut colony = fixture();
        let mut citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
        citizens[0].insert("paused".into(), Tag::Byte(1));
        crate::colony_manager::ColonyManager::set_citizens(&mut colony, citizens);
        assert_eq!(apply_message(&mut colony, [1, 2, 3], 0, 7, true), Some(true));
        assert_eq!(crate::colony_manager::ColonyManager::citizens(&colony).unwrap()[0].get(&"paused".into()), Some(&Tag::Byte(0)));
        assert_eq!(apply_message(&mut colony, [1, 2, 3], 0, 7, false), Some(true));
    }

    #[test]
    fn refuses_to_fire_when_requests_cannot_be_cancelled() {
        let mut colony = fixture();
        assert_eq!(assign(&mut colony, [1, 2, 3], "builder_work", 7), Some(true));
        let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else { panic!() };
        let Some(Tag::List(entries)) = manager.get_mut(&"buildings".into()) else { panic!() };
        let Tag::Compound(building) = &mut entries[0] else { panic!() };
        building.insert("DataStoreToken".into(), Tag::Compound(Compound::default()));
        let before = colony.clone();
        assert_eq!(remove(&mut colony, 7), None);
        assert_eq!(colony, before);
    }
}
