//! Conservative live adapter for the base structure-worker scheduler.
use minecolonies_colony::buildings::BuildingRegistry;
use minecolonies_colony::worker_ai::{WorkerState, WorkerWorld};
use mod_api::{Compound, Tag};

fn rain_allows_work(raining: Option<bool>, effect: Option<f64>) -> bool {
    match raining {
        Some(false) => true,
        Some(true) => effect.is_some_and(|value| value > 0.0),
        None => false,
    }
}

pub(crate) fn allowed(host: &dyn mod_api::ServerHost, entity: mod_api::EntityRef, colony: &Compound, citizen: &Compound) -> bool {
    let Some(level) = entity.level(host) else { return false };
    // TODO(Port) group 5: configuration and per-building rain exemptions.
    // TODO(Port) group 5: replace this conservative daylight restriction with
    // CitizenAI's sleep priority so WORK_LONGER can extend the working day.
    if !matches!(level.day_time(host), Some(day) if day.rem_euclid(24_000) <= 10_000)
        || !rain_allows_work(level.is_raining(host), crate::research_runtime::effect_strength(
            colony, "minecolonies:effects/workinginrainunlock")) { return false; }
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
    let asynchronous = match job.get(&"asyncRequests".into()) {
        None => Vec::new(),
        Some(Tag::List(values)) => values.iter().map(|value| match value {
            Tag::Compound(token) => crate::request_nbt::read_token(token), _ => None,
        }).collect::<Option<Vec<_>>>()?,
        _ => return None,
    };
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
    let requests = crate::request_nbt::RequestNbt::read(manager)?;
    let (open, completed) = requests.building_requests(store, *id).ok()?;
    let mut sync_open = false;
    for token in open {
        if !asynchronous.contains(&token) && requests.request(token).ok()?.is_some() {
            sync_open = true;
        }
    }
    let sync_completed = completed.iter().any(|token| !asynchronous.contains(token));
    Some(BuilderWorld { actions, workplace: *pos, order, sync_open, sync_completed,
        any_completed: !completed.is_empty() })
}

pub(crate) struct BuilderWorld {
    actions: i32,
    workplace: [i32; 3],
    order: minecolonies_colony::workorders::WorkOrder,
    sync_open: bool,
    sync_completed: bool,
    any_completed: bool,
}

pub(crate) struct BuilderRuntime {
    ai: minecolonies_colony::worker_ai::WorkerAi,
    order: Option<minecolonies_colony::workorders::WorkOrder>,
    blueprint: Option<structurize::structurize_blueprint::Blueprint>,
    requirements: Option<Vec<structurize::structurize_placement::ItemStack>>,
}

impl BuilderRuntime {
    pub(crate) fn new() -> Self {
        Self { ai: minecolonies_colony::worker_ai::WorkerAi::new(10, 20), order: None, blueprint: None, requirements: None }
    }

    fn bind(&mut self, order: &minecolonies_colony::workorders::WorkOrder) {
        if self.order.as_ref() != Some(order) {
            self.ai = minecolonies_colony::worker_ai::WorkerAi::new(10, 20);
            self.order = Some(order.clone());
            self.blueprint = None;
            self.requirements = None;
        }
    }

    fn load_with(&mut self, load: impl FnOnce(&str, &str) -> Result<structurize::structurize_blueprint::Blueprint, String>) -> Result<(), String> {
        if self.blueprint.is_none() {
            let order = self.order.as_ref().ok_or("work order missing")?;
            self.blueprint = Some(load(&order.pack, &order.path)?);
        }
        Ok(())
    }

    fn requirements_with(&mut self, scan: impl FnOnce(&minecolonies_colony::workorders::WorkOrder)
        -> Result<Vec<structurize::structurize_placement::ItemStack>, String>) -> Result<(), String> {
        if self.requirements.is_none() {
            let blueprint = self.blueprint.as_ref().ok_or("blueprint missing")?;
            // The available API scans synchronously in a single tick.
            // Do not perform a potentially 100,000-block scan in a server tick.
            if blueprint.volume() > 64 { return Err("incremental resource scan unavailable".into()); }
            self.requirements = Some(scan(self.order.as_ref().ok_or("work order missing")?)?);
        }
        Ok(())
    }

    pub(crate) fn tick(&mut self, host: &mut dyn mod_api::ServerHost, entity: mod_api::EntityRef, world: &mut BuilderWorld) {
        self.bind(&world.order);
        self.ai.tick(world);
        if self.ai.state() != WorkerState::StartWorking || self.requirements.is_some() { return; }
        let Some(level) = entity.level(host) else { return };
        if !level.is_loaded(host, world.workplace) { return; }
        let Some(position) = entity.position(host) else { return };
        if position.iter().any(|value| !value.is_finite()) { return; }
        let Some(mob) = host.mob(entity) else { return };
        let distance = position.iter().zip(world.workplace).map(|(a, b)| (a - f64::from(b)).powi(2)).sum::<f64>();
        if distance > 9.0 {
            if mob.is_done(host) == Some(true) {
                // TODO(Library) host/mobs.rs::mob_move_to:
                // native pathing has no MineColonies building-aware arrival.
                mob.move_to(host, [f64::from(world.workplace[0]) + 0.5, f64::from(world.workplace[1]), f64::from(world.workplace[2]) + 0.5], 0.6);
            }
            return;
        }
        if self.load_with(|pack, path| structurize::build_tool::load_blueprint(host, pack, path)).is_err() { return; }
        let _ = self.requirements_with(|order| {
            let message = structurize::build_tool::BuildToolPlacementMessage {
                kind: 2, handler_id: String::new(), pack: order.pack.clone(), path: order.path.clone(),
                position: 0, rotation: order.rotation, mirror: if order.mirrored { 2 } else { 0 },
            };
            let orientation = message.orientation().ok_or("invalid blueprint orientation")?;
            structurize::build_tool::blueprint_requirements(host, level, &order.pack, &order.path, order.location, orientation)
        });
    }
}

impl WorkerWorld for BuilderWorld {
    fn ready(&self) -> bool { true }
    fn job_and_building_match(&self) -> bool { true }
    fn clear_invalid_job(&mut self) {}
    fn update_visuals(&mut self) {}
    fn inventory_full(&self) -> bool { false }
    fn actions_done(&self) -> i32 { self.actions }
    fn open_sync_requests(&self) -> bool { self.sync_open }
    fn completed_requests_to_pickup(&self) -> bool { self.sync_completed }
    fn any_completed_requests(&self) -> bool { self.any_completed }
    fn dump_step(&mut self) -> WorkerState { WorkerState::InventoryFull }
    fn collect_requests(&mut self) -> Option<WorkerState> { None }
    fn work_step(&mut self, state: WorkerState) -> Option<WorkerState> {
        match state {
            WorkerState::Idle => Some(WorkerState::StartWorking),
            // Placement is not connected; keep the order active.
            WorkerState::StartWorking => Some(WorkerState::StartWorking),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn rain_research_unlocks_work_without_assuming_missing_weather() {
        assert!(super::rain_allows_work(Some(false), None));
        assert!(!super::rain_allows_work(Some(true), None));
        assert!(!super::rain_allows_work(Some(true), Some(0.0)));
        assert!(super::rain_allows_work(Some(true), Some(0.5)));
        assert!(!super::rain_allows_work(None, Some(1.0)));
    }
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

    #[test]
    fn builder_waits_for_synchronous_request_without_losing_its_work_state() {
        let (mut colony, citizen) = fixture();
        let token = |id: i64| -> Tag { Tag::Compound([
            ("NType".into(), Tag::Short(0)), ("Data".into(), Tag::Compound([
                ("Id_MSB".into(), Tag::Long(0)), ("Id_LSB".into(), Tag::Long(id)),
            ].into())),
        ].into()) };
        let Some(Tag::Compound(manager)) = colony.get_mut(&"requestManager".into()) else { panic!() };
        manager.insert("RequestIdentitiesStoreId".into(), token(1));
        let Some(Tag::Compound(stores)) = manager.get_mut(&"DataStores".into()) else { panic!() };
        let Some(Tag::Compound(stores)) = stores.get_mut(&"Data".into()) else { panic!() };
        let Some(Tag::List(stores)) = stores.get_mut(&"List".into()) else { panic!() };
        let Tag::Compound(building) = &mut stores[0] else { panic!() };
        let Some(Tag::Compound(store)) = building.get_mut(&"Value".into()) else { panic!() };
        let Some(Tag::Compound(data)) = store.get_mut(&"Data".into()) else { panic!() };
        data.insert("OpenRequestByCitizen".into(), Tag::List(vec![Tag::Compound([
            ("Token".into(), Tag::Compound([
                ("NType".into(), Tag::Short(30)), ("Data".into(), Tag::Compound([
                    ("Value".into(), Tag::Int(7)),
                ].into())),
            ].into())),
            ("List".into(), Tag::List(vec![token(123)])),
        ].into())]));
        stores.push(Tag::Compound([
            ("Token".into(), token(1)),
            ("Value".into(), Tag::Compound([
                ("NType".into(), Tag::Short(32)),
                ("Data".into(), Tag::Compound([("List".into(), Tag::List(vec![Tag::Compound([
                    ("Token".into(), token(123)), ("Request".into(), Tag::Compound(Compound::new())),
                ].into())]))].into())),
            ].into())),
        ].into()));
        let mut world = builder(&colony, &citizen).unwrap();
        let mut ai = minecolonies_colony::worker_ai::WorkerAi::new(10, 20);
        for _ in 0..50 { ai.tick(&mut world); }
        assert_eq!(ai.state(), WorkerState::NeedsItem);
        assert!(world.open_sync_requests());
        assert_eq!(world.collect_requests(), None);
    }

    #[test]
    fn builder_loads_claimed_blueprint_only_after_success_and_invalidates_on_order_change() {
        let (colony, citizen) = fixture();
        let world = builder(&colony, &citizen).unwrap();
        let mut runtime = BuilderRuntime::new();
        runtime.bind(&world.order);
        assert!(runtime.load_with(|_, _| Err("not available".into())).is_err());
        assert!(runtime.blueprint.is_none());
        runtime.load_with(|pack, path| {
            assert_eq!((pack, path), ("pack", "house.blueprint"));
            Ok(structurize::structurize_blueprint::Blueprint::new(1, 1, 1))
        }).unwrap();
        runtime.load_with(|_, _| panic!("cached blueprint must not reload")).unwrap();
        assert!(runtime.requirements_with(|_| Err("unloaded".into())).is_err());
        runtime.requirements_with(|order| {
            assert_eq!(order.location, [4, 64, 4]);
            Ok(vec![structurize::structurize_placement::ItemStack::new("minecraft:stone", 2)])
        }).unwrap();
        assert_eq!(runtime.requirements.as_ref().unwrap()[0].count, 2);
        runtime.requirements_with(|_| panic!("cached requirements must not rescan")).unwrap();
        let mut changed = world.order.clone();
        changed.path = "other.blueprint".into();
        runtime.bind(&changed);
        assert!(runtime.blueprint.is_none());
        assert!(runtime.requirements.is_none());
        runtime.load_with(|_, path| {
            assert_eq!(path, "other.blueprint");
            Ok(structurize::structurize_blueprint::Blueprint::new(1, 1, 1))
        }).unwrap();
    }

    #[test]
    fn synchronous_scan_refuses_large_blueprints() {
        let (colony, citizen) = fixture();
        let world = builder(&colony, &citizen).unwrap();
        let mut runtime = BuilderRuntime::new();
        runtime.bind(&world.order);
        runtime.load_with(|_, _| Ok(structurize::structurize_blueprint::Blueprint::new(5, 5, 5))).unwrap();
        assert!(runtime.requirements_with(|_| panic!("large scan must not run in one tick")).is_err());
        assert!(runtime.requirements.is_none());
    }
}
