//! Conservative live adapter for the base structure-worker scheduler.
use minecolonies_colony::buildings::BuildingRegistry;
use minecolonies_colony::worker_ai::{WorkerState, WorkerWorld};
use mod_api::{Compound, Tag};

pub(crate) fn allowed(host: &dyn mod_api::ServerHost, entity: mod_api::EntityRef, citizen: &Compound) -> bool {
    let Some(level) = entity.level(host) else { return false };
    if !matches!(level.day_time(host), Some(day) if day.rem_euclid(24_000) <= 10_000)
        || level.is_raining(host) != Some(false) { return false; }
    if !matches!(citizen.get(&"saturation".into()), Some(Tag::Double(value)) if f64::from_bits(*value) >= 60.0) {
        return false;
    }
    if !matches!(citizen.get(&"disease".into()), None | Some(Tag::Compound(_))) { return false; }
    if matches!(citizen.get(&"disease".into()), Some(Tag::Compound(value)) if value.contains_key(&"disease_id".into())) {
        return false;
    }
    host.living(entity).and_then(|living| living.health(host)).is_some_and(|health| health >= 20.0)
}

/// Only enable the first builder slice when its job, workplace and claimed
/// order agree. Incomplete or ambiguous NBT must not start an AI.
pub(crate) fn builder(colony: &Compound, citizen: &Compound) -> Option<BuilderWorld> {
    let Some(Tag::Int(id)) = citizen.get(&"id".into()) else { return None };
    let Some(Tag::Compound(job)) = citizen.get(&"job".into()) else { return None };
    if !matches!(job.get(&"type".into()), Some(Tag::String(value)) if value.to_string_lossy() == "minecolonies:builder") {
        return None;
    }
    for key in ["paused", "child", "asleep", "mourning"] {
        match citizen.get(&key.into()) { None | Some(Tag::Byte(0)) => {}, _ => return None }
    }
    match citizen.get(&"leisureSites".into()) {
        None | Some(Tag::Int(0)) => {}, Some(Tag::Int(value)) if *value < 0 => {}, _ => return None,
    }
    match job.get(&"asyncRequests".into()) {
        None => {}, Some(Tag::List(values)) if values.is_empty() => {}, _ => return None,
    }
    let actions = match job.get(&"actionsDone".into()) {
        None => 0, Some(Tag::Int(value)) if *value >= 0 => *value, _ => return None,
    };
    let inventory = super::inventory::Inventory::read(citizen)?;
    // Inventory dumping is not wired up yet; never claim it was performed.
    if !inventory.main.is_empty() || actions >= 32 { return None; }
    let registry = BuildingRegistry::minecolonies();
    let positions = super::work::assigned_positions(colony, *id, &registry)?;
    let [pos] = positions.as_slice() else { return None };
    let Some(Tag::Compound(buildings)) = colony.get(&"buildingManager".into()) else { return None };
    let Some(Tag::List(buildings)) = buildings.get(&"buildings".into()) else { return None };
    let mut matching = buildings.iter().filter_map(|entry| match entry {
        Tag::Compound(value) if super::work::position(value) == Some(*pos) => Some(value), _ => None,
    });
    let building = matching.next()?;
    if matching.next().is_some()
        || !matches!(building.get(&"type".into()), Some(Tag::String(value)) if value.to_string_lossy() == "minecolonies:builder") {
        return None;
    }
    let Some(Tag::Int(order_id)) = building.get(&"workorder".into()) else { return None };
    let Some(Tag::Compound(work)) = colony.get(&"work".into()) else { return None };
    let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else { return None };
    let mut matches = orders.iter().filter_map(|entry| match entry {
        Tag::Compound(order) if order.get(&"id".into()) == Some(&Tag::Int(*order_id)) => Some(order),
        _ => None,
    });
    let order = crate::work_order_nbt::read(matches.next()?, &|_| None).ok()?;
    if matches.next().is_some() || order.claimed_by != *pos { return None; }
    let Some(Tag::Compound(token)) = building.get(&"DataStoreToken".into()) else { return None };
    let store = crate::request_nbt::read_token(token)?;
    let Some(Tag::Compound(manager)) = colony.get(&"requestManager".into()) else { return None };
    let (open, completed) = crate::request_nbt::RequestNbt::read(manager)?.building_requests(store, *id).ok()?;
    if !open.is_empty() || !completed.is_empty() { return None; }
    Some(BuilderWorld { actions })
}

pub(crate) struct BuilderWorld { actions: i32 }
impl WorkerWorld for BuilderWorld {
    fn ready(&self) -> bool { true }
    fn job_and_building_match(&self) -> bool { true }
    fn clear_invalid_job(&mut self) {}
    fn update_visuals(&mut self) {}
    fn inventory_full(&self) -> bool { false }
    fn actions_done(&self) -> i32 { self.actions }
    fn open_sync_requests(&self) -> bool { false }
    fn completed_requests_to_pickup(&self) -> bool { false }
    fn any_completed_requests(&self) -> bool { false }
    fn dump_step(&mut self) -> WorkerState { WorkerState::InventoryFull }
    fn collect_requests(&mut self) -> Option<WorkerState> { None }
    fn work_step(&mut self, state: WorkerState) -> Option<WorkerState> {
        match state {
            WorkerState::Idle => Some(WorkerState::StartWorking),
            // TODO(Port) EntityAIStructureBuilder.java::startWorkingAtOwnBuilding:
            // navigate and load the assigned structure.
            WorkerState::StartWorking => Some(WorkerState::StartWorking),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_colony::workorders::{WorkOrder, WorkOrderType};

    fn fixture() -> (Compound, Compound) {
        let token = |id: i64| Tag::Compound([
            ("NType".into(), Tag::Short(0)),
            ("Data".into(), Tag::Compound([
                ("Id_MSB".into(), Tag::Long(0)), ("Id_LSB".into(), Tag::Long(id)),
            ].into())),
        ].into());
        let factory = |id, data| Tag::Compound([("NType".into(), Tag::Short(id)), ("Data".into(), Tag::Compound(data))].into());
        let mut order = WorkOrder::decoration(WorkOrderType::Build, "pack", "house.blueprint", "house", [4, 64, 4], 0, false, 0);
        order.id = 5;
        order.claimed_by = [1, 64, 2];
        let colony: Compound = [
            ("buildingManager".into(), Tag::Compound([("buildings".into(), Tag::List(vec![Tag::Compound([
                ("type".into(), Tag::String("minecolonies:builder".into())),
                ("location".into(), Tag::Compound([
                    ("x".into(), Tag::Int(1)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(2)),
                ].into())),
                ("workorder".into(), Tag::Int(5)), ("DataStoreToken".into(), token(4)),
                ("building_modules".into(), Tag::Compound([
                    ("builder_work".into(), Tag::Compound([("residents".into(), Tag::IntArray(vec![7]))].into())),
                ].into())),
            ].into())]))].into())),
            ("work".into(), Tag::Compound([
                ("workOrders".into(), Tag::List(vec![Tag::Compound(crate::work_order_nbt::write(&order).unwrap())])),
            ].into())),
            ("requestManager".into(), Tag::Compound([
                ("DataStores".into(), factory(40, [("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(4)), ("Value".into(), factory(37, [
                        ("OpenRequestByCitizen".into(), Tag::List(vec![])),
                        ("CompletedRequestByCitizen".into(), Tag::List(vec![])),
                    ].into())),
                ].into())]))].into())),
            ].into())),
        ].into();
        let citizen: Compound = [
            ("id".into(), Tag::Int(7)),
            ("job".into(), Tag::Compound([("type".into(), Tag::String("minecolonies:builder".into()))].into())),
        ].into();
        (colony, citizen)
    }

    #[test]
    fn assigned_builder_ticks_idle_to_start_without_faking_placement() {
        let (colony, citizen) = fixture();
        let mut world = builder(&colony, &citizen).unwrap();
        let mut ai = minecolonies_colony::worker_ai::WorkerAi::new(10, 20);
        for _ in 0..100 { ai.tick(&mut world); }
        assert_eq!(ai.state(), WorkerState::StartWorking);
    }

    #[test]
    fn builder_refuses_foreign_or_ambiguous_job() {
        let (colony, mut citizen) = fixture();
        citizen.insert("id".into(), Tag::Int(8));
        assert!(builder(&colony, &citizen).is_none());
        citizen.insert("id".into(), Tag::Int(7));
        citizen.insert("paused".into(), Tag::Byte(1));
        assert!(builder(&colony, &citizen).is_none());
    }
}
