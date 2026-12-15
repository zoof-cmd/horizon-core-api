//! Chunk selection for Java's building claim rules.

pub(crate) fn claim_radius(kind: &str, level: i32, towers_at_least_four: bool) -> i32 {
    match kind {
        "minecolonies:barrackstower" => 0,
        "minecolonies:barracks" if level > 0 => {
            if towers_at_least_four {
                3
            } else {
                2
            }
        }
        "minecolonies:barracks" => 0,
        "minecolonies:townhall" => match level {
            1 | 2 => 1,
            3 => 2,
            4 => 3,
            5 => 5,
            _ => 0,
        },
        "minecolonies:guardtower" => match level {
            1 => 2,
            2 | 3 => 3,
            4 => 4,
            5 => 5,
            _ => 0,
        },
        "minecolonies:gatehouse" => match level {
            1 | 2 => 1,
            3 => 2,
            _ => 0,
        },
        _ => match level {
            1..=3 => 1,
            4 | 5 => 2,
            _ => 0,
        },
    }
}

pub(crate) fn chunks(
    anchor: [i32; 3],
    radius: i32,
    corners: Option<([i32; 3], [i32; 3])>,
    colony_center: [i32; 3],
    max_size: i32,
) -> Result<std::collections::BTreeSet<[i32; 2]>, &'static str> {
    if !(0..=250).contains(&max_size) || !(0..=5).contains(&radius) {
        return Err("invalid claim range");
    }
    let mut result = std::collections::BTreeSet::new();
    let center = [
        colony_center[0].div_euclid(16),
        colony_center[2].div_euclid(16),
    ];
    for chunk in crate::colony_creation::claim_chunks(anchor, radius) {
        let dx = i128::from(chunk[0]) - i128::from(center[0]);
        let dz = i128::from(chunk[1]) - i128::from(center[1]);
        if max_size == 0 || dx * dx + dz * dz <= i128::from(max_size).pow(2) {
            result.insert(chunk);
        }
    }
    if let Some((a, b)) = corners {
        let a = [a[0].div_euclid(16), a[2].div_euclid(16)];
        let b = [b[0].div_euclid(16), b[2].div_euclid(16)];
        let mut min = [a[0].min(b[0]), a[1].min(b[1])];
        let mut max = [a[0].max(b[0]), a[1].max(b[1])];
        if max_size != 0 {
            for axis in 0..2 {
                min[axis] = min[axis].max(center[axis] - max_size - 1);
                max[axis] = max[axis].min(center[axis] + max_size + 1);
            }
        }
        let width = (i64::from(max[0]) - i64::from(min[0]) + 1).max(0);
        let height = (i64::from(max[1]) - i64::from(min[1]) + 1).max(0);
        if width * height > 1_000_000 {
            return Err("claim box too large");
        }
        for x in min[0]..=max[0] {
            for z in min[1]..=max[1] {
                let dx = i128::from(x) * 16 - i128::from(colony_center[0]);
                let dz = i128::from(z) * 16 - i128::from(colony_center[2]);
                if max_size == 0 || dx * dx + dz * dz <= (i128::from(max_size) * 16).pow(2) {
                    result.insert([x, z]);
                }
            }
        }
    }
    Ok(result)
}

struct Pending {
    level: mod_api::LevelRef,
    colony: i32,
    target: [i32; 3],
    action: Action,
    claims: Vec<([i32; 3], [i32; 2])>,
    tickets: Vec<mod_api::ChunkRequestTicket>,
    ticks: u32,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Remove,
    Upgrade(i32),
}

impl Pending {
    fn entry(&self) -> crate::building_claim_journal::Entry {
        crate::building_claim_journal::Entry {
            target: self.target,
            upgrade: match self.action {
                Action::Remove => None,
                Action::Upgrade(level) => Some(level),
            },
            claims: self.claims.clone(),
        }
    }
}

fn journal_change(
    host: &mut dyn mod_api::ServerHost,
    colony_id: i32,
    entry: &crate::building_claim_journal::Entry,
) -> Result<(), String> {
    let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let colony = manager
        .colonies
        .iter_mut()
        .find(|c| matches!(c.get(&"id".into()), Some(mod_api::Tag::Int(id)) if *id == colony_id))
        .ok_or("colony missing")?;
    crate::building_claim_journal::insert(colony, entry)?;
    crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))
}

static CONTROLLER: std::sync::OnceLock<mod_api::TicketController> = std::sync::OnceLock::new();
static PENDING: std::sync::Mutex<Vec<Pending>> = std::sync::Mutex::new(Vec::new());

pub(crate) fn register(controller: mod_api::TicketController) {
    let _ = CONTROLLER.set(controller);
}

pub(crate) struct Prepared(Pending);

pub(crate) fn prepare_removal(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    colony: i32,
    target: [i32; 3],
    claims: Vec<([i32; 3], [i32; 2])>,
) -> Result<Prepared, String> {
    prepare(host, level, colony, target, claims, Action::Remove)
}

pub(crate) fn prepare_upgrade(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    colony: i32,
    target: [i32; 3],
    new_level: i32,
    claims: Vec<([i32; 3], [i32; 2])>,
) -> Result<Prepared, String> {
    prepare(
        host,
        level,
        colony,
        target,
        claims,
        Action::Upgrade(new_level),
    )
}

pub(crate) fn prepare_root_upgrade(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    colony_id: i32,
    colony: &mod_api::Compound,
    target: [i32; 3],
    new_level: i32,
) -> Result<Option<Prepared>, String> {
    use mod_api::Tag;
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
        return Err("invalid buildings".into());
    };
    let building = buildings
        .iter()
        .find_map(|v| match v {
            Tag::Compound(b)
                if b.get(&"location".into())
                    .and_then(crate::hut_removal::position)
                    == Some(target) =>
            {
                Some(b)
            }
            _ => None,
        })
        .ok_or("upgraded building missing")?;
    let parent = match building.get(&"parentSchem".into()) {
        None => [0, 0, 0],
        Some(value) => crate::hut_removal::position(value).ok_or("invalid parent")?,
    };
    if parent != [0, 0, 0] {
        return Ok(None);
    }
    if !matches!(building.get(&"schematicLevel".into()), Some(Tag::Int(n)) if *n == new_level) {
        return Err("building level does not match completed order".into());
    }
    Ok(Some(prepare_upgrade(
        host,
        level,
        colony_id,
        target,
        new_level,
        crate::hut_removal::claim_removals(colony, &[target])?,
    )?))
}

fn completion_target(
    order: &minecolonies_colony::workorders::WorkOrder,
) -> Option<([i32; 3], i32)> {
    use minecolonies_colony::workorders::{WorkOrderKind, WorkOrderType};
    if matches!(order.kind, WorkOrderKind::Building { .. })
        && order.order_type != WorkOrderType::Remove
        && order.target_level > 0
    {
        Some((order.location, order.target_level))
    } else {
        None
    }
}

fn mark_completed_building(
    colony: &mut mod_api::Compound,
    target: [i32; 3],
    level: i32,
) -> Result<Option<([i32; 3], [i32; 3])>, String> {
    use mod_api::Tag;
    let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else {
        return Err("invalid buildings".into());
    };
    let mut found = None;
    for (index, entry) in buildings.iter().enumerate() {
        let Tag::Compound(building) = entry else { return Err("invalid building".into()) };
        let location = building.get(&"location".into())
            .and_then(crate::hut_removal::position).ok_or("invalid building location")?;
        if location == target && found.replace(index).is_some() {
            return Err("duplicate building".into());
        }
    }
    let index = found.ok_or("building missing")?;
    let Tag::Compound(building) = &mut buildings[index] else { unreachable!() };
    if !matches!(building.get(&"schematicLevel".into()), Some(Tag::Int(value)) if *value == level) {
        return Err("building level does not match completed order".into());
    }
    let corners = building.get(&"corner1".into()).and_then(crate::hut_removal::position)
        .zip(building.get(&"corner2".into()).and_then(crate::hut_removal::position))
        .filter(|(a, b)| crate::construction_tape::known_corners(*a, *b));
    building.insert("isBuilt".into(), Tag::Byte(1));
    Ok(corners)
}

/// Integration point called after the builder persists the completed building level.
pub(crate) fn on_builder_completed(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    colony_id: i32,
    work_order: &minecolonies_colony::workorders::WorkOrder,
) -> Result<(), String> {
    let Some((target, new_level)) = completion_target(work_order) else {
        return Ok(());
    };
    let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let colony = manager
        .colonies
        .iter_mut()
        .find(|c| matches!(c.get(&"id".into()), Some(mod_api::Tag::Int(id)) if *id == colony_id))
        .ok_or("colony missing")?;
    let pending = prepare_root_upgrade(host, level, colony_id, colony, target, new_level)?;
    let corners = match mark_completed_building(colony, target, new_level) {
        Ok(corners) => corners,
        Err(error) => {
            if let Some(pending) = pending { pending.cancel(host); }
            return Err(error);
        }
    };
    if let Err(error) = crate::colony_manager::write_level(host, manager) {
        if let Some(pending) = pending { pending.cancel(host); }
        return Err(format!("{error:?}"));
    }
    if let Some(pending) = pending {
        pending.enqueue(host)?;
    }
    if let Some((a, b)) = corners {
        if let Err(error) = crate::construction_tape::remove(host, level, a, b) {
            crate::construction_tape::warn(host, &error);
        }
    }
    Ok(())
}
// TODO(Port) группа 5: call on_builder_completed from the builder AI after persisting the level.

fn prepare(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    colony: i32,
    target: [i32; 3],
    claims: Vec<([i32; 3], [i32; 2])>,
    action: Action,
) -> Result<Prepared, String> {
    let controller = *CONTROLLER
        .get()
        .ok_or("claim ticket controller unavailable")?;
    let mut tickets = Vec::new();
    let chunks: std::collections::BTreeSet<_> = claims.iter().map(|(_, chunk)| *chunk).collect();
    for chunk in chunks {
        match level.request_chunk(host, chunk, controller, true) {
            Some(ticket) => tickets.push(ticket),
            None => {
                for ticket in tickets {
                    ticket.release(host);
                }
                return Err("cannot request building claim chunk".into());
            }
        }
    }
    Ok(Prepared(Pending {
        level,
        colony,
        target,
        action,
        claims,
        tickets,
        ticks: 0,
    }))
}

impl Prepared {
    pub(crate) fn record(&self, colony: &mut mod_api::Compound) -> Result<(), String> {
        crate::building_claim_journal::insert(colony, &self.0.entry()).map_err(str::to_owned)
    }

    pub(crate) fn cancel(self, host: &mut dyn mod_api::ServerHost) {
        for ticket in self.0.tickets {
            ticket.release(host);
        }
    }

    pub(crate) fn enqueue(self, host: &mut dyn mod_api::ServerHost) -> Result<(), String> {
        let Ok(mut queue) = PENDING.lock() else {
            self.cancel(host);
            return Err("building claim queue unavailable".into());
        };
        let entry = self.0.entry();
        if let Err(error) = journal_change(host, self.0.colony, &entry) {
            self.cancel(host);
            return Err(error);
        }
        if queue
            .iter()
            .any(|p| p.level == self.0.level && p.colony == self.0.colony && p.entry() == entry)
        {
            self.cancel(host);
            return Ok(());
        }
        queue.push(self.0);
        Ok(())
    }
}

pub(crate) fn tick(host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef) {
    if level.dimension().id(host).as_deref() != Some(host.dimension()) {
        return;
    }
    let Ok(mut pending) = PENDING.lock() else {
        return;
    };
    if level.game_time(host).is_some_and(|time| time % 100 == 0) {
        if let Ok(manager) = crate::colony_manager::read_level(host) {
            for colony in &manager.colonies {
                let Some(mod_api::Tag::Int(id)) = colony.get(&"id".into()) else {
                    continue;
                };
                match crate::building_claim_journal::read(colony) {
                    Ok(entries) => {
                        for entry in entries {
                            if pending
                                .iter()
                                .any(|p| p.level == level && p.colony == *id && p.entry() == entry)
                            {
                                continue;
                            }
                            let action = match entry.upgrade {
                                Some(level) => Action::Upgrade(level),
                                None => Action::Remove,
                            };
                            match prepare(host, level, *id, entry.target, entry.claims, action) {
                                Ok(prepared) => pending.push(prepared.0),
                                Err(error) => {
                                    eprintln!("minecolonies: claim journal retry: {error}")
                                }
                            }
                        }
                    }
                    Err(error) => eprintln!("minecolonies: claim journal: {error}"),
                }
            }
        }
    }
    let mut i = 0;
    while i < pending.len() {
        if pending[i].level != level {
            i += 1;
            continue;
        }
        pending[i].ticks += 1;
        let mut ready = true;
        let mut failed = pending[i].ticks >= 1200;
        for &ticket in &pending[i].tickets {
            match ticket.state(host) {
                Some(mod_api::ChunkTicketState::Ready) => {}
                Some(mod_api::ChunkTicketState::Pending) => ready = false,
                _ => failed = true,
            }
        }
        if !ready && !failed {
            i += 1;
            continue;
        }
        if !failed {
            let req = &pending[i];
            let result = match req.action {
                Action::Remove => crate::hut_removal::complete_removal(
                    host,
                    level,
                    req.colony,
                    req.target,
                    &req.claims,
                ),
                Action::Upgrade(new_level) => {
                    complete_upgrade(host, req.colony, req.target, new_level, &req.claims)
                }
            };
            if let Err(error) = result {
                eprintln!("minecolonies: building claim update failed: {error}");
            }
        } else {
            eprintln!("minecolonies: building claim chunk request failed or timed out");
        }
        for ticket in pending.remove(i).tickets {
            ticket.release(host);
        }
    }
}

fn complete_upgrade(
    host: &mut dyn mod_api::ServerHost,
    colony_id: i32,
    target: [i32; 3],
    level: i32,
    expected: &[([i32; 3], [i32; 2])],
) -> Result<(), String> {
    use mod_api::{HostTransaction, Tag};
    let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let colony = manager
        .colonies
        .iter_mut()
        .find(|c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id))
        .ok_or("colony missing")?;
    let Some(Tag::Compound(buildings)) = colony.get(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = buildings.get(&"buildings".into()) else {
        return Err("invalid buildings".into());
    };
    let building = buildings
        .iter()
        .find_map(|v| match v {
            Tag::Compound(b)
                if b.get(&"location".into())
                    .and_then(crate::hut_removal::position)
                    == Some(target) =>
            {
                Some(b)
            }
            _ => None,
        })
        .ok_or("building missing")?;
    if !matches!(building.get(&"schematicLevel".into()), Some(Tag::Int(n)) if *n == level) {
        return Err("building level changed while chunks loaded".into());
    }
    let actual: std::collections::BTreeSet<_> =
        crate::hut_removal::claim_removals(colony, &[target])?
            .into_iter()
            .collect();
    if actual != expected.iter().copied().collect() {
        return Err("building claims changed while chunks loaded".into());
    }
    crate::building_claim_journal::remove(
        colony,
        &crate::building_claim_journal::Entry {
            target,
            upgrade: Some(level),
            claims: expected.to_vec(),
        },
    )?;
    host.transaction(|host, _| -> Result<(), String> {
        for &(position, chunk) in expected {
            crate::colony_manager::update_building_claim(host, chunk, colony_id, position, true)
                .map_err(|e| format!("{e:?}"))?;
        }
        crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))
    })
}

pub(crate) fn unload(host: &mut dyn mod_api::ServerHost, dimension: &str) {
    let Ok(mut pending) = PENDING.lock() else {
        return;
    };
    let mut i = 0;
    while i < pending.len() {
        if pending[i].level.dimension().id(host).as_deref() != Some(dimension) {
            i += 1;
            continue;
        }
        for ticket in pending.remove(i).tickets {
            ticket.release(host);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_marks_only_matching_building_built_without_losing_nbt() {
        use mod_api::{Compound, Tag};
        let location = |x| Tag::Compound([
            ("x".into(), Tag::Int(x)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(0)),
        ].into());
        let mut colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![
                Tag::Compound([
                    ("location".into(), location(1)), ("schematicLevel".into(), Tag::Int(2)),
                    ("isBuilt".into(), Tag::Byte(0)), ("foreign".into(), Tag::Int(123)),
                ].into()),
                Tag::Compound([
                    ("location".into(), location(2)), ("schematicLevel".into(), Tag::Int(1)),
                    ("isBuilt".into(), Tag::Byte(0)),
                ].into()),
            ])),
        ].into()))].into();
        let original = colony.clone();
        assert!(mark_completed_building(&mut colony, [1, 64, 0], 3).is_err());
        assert_eq!(colony, original);
        mark_completed_building(&mut colony, [1, 64, 0], 2).unwrap();
        let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { panic!() };
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else { panic!() };
        let Tag::Compound(first) = &buildings[0] else { panic!() };
        let Tag::Compound(second) = &buildings[1] else { panic!() };
        assert_eq!(first.get(&"isBuilt".into()), Some(&Tag::Byte(1)));
        assert_eq!(first.get(&"foreign".into()), Some(&Tag::Int(123)));
        assert_eq!(second.get(&"isBuilt".into()), Some(&Tag::Byte(0)));
    }

    #[test]
    fn builder_completion_only_claims_completed_building_orders() {
        use minecolonies_colony::buildings::{Building, BuildingManager};
        use minecolonies_colony::workorders::{WorkOrder, WorkOrderKind, WorkOrderType};
        let building = Building::new(
            "minecolonies:builder",
            [3, 64, -1],
            "Oak",
            "builder1.blueprint",
        );
        let mut order =
            WorkOrder::for_building(WorkOrderType::Build, &building, &BuildingManager::default());
        assert_eq!(completion_target(&order), Some(([3, 64, -1], 1)));
        order.order_type = WorkOrderType::Remove;
        assert_eq!(completion_target(&order), None);
        order.order_type = WorkOrderType::Build;
        order.kind = WorkOrderKind::Decoration;
        assert_eq!(completion_target(&order), None);
    }

    #[test]
    fn building_types_use_java_level_radii() {
        assert_eq!(claim_radius("minecolonies:builder", 0, true), 0);
        assert_eq!(claim_radius("minecolonies:builder", 3, true), 1);
        assert_eq!(claim_radius("minecolonies:builder", 4, true), 2);
        assert_eq!(claim_radius("minecolonies:townhall", 5, true), 5);
        assert_eq!(claim_radius("minecolonies:guardtower", 2, true), 3);
        assert_eq!(claim_radius("minecolonies:gatehouse", 3, true), 2);
        assert_eq!(claim_radius("minecolonies:barrackstower", 5, true), 0);
        assert_eq!(claim_radius("minecolonies:barracks", 1, false), 2);
        assert_eq!(claim_radius("minecolonies:barracks", 1, true), 3);
    }

    #[test]
    fn chunks_union_square_and_corners_with_negative_coordinates() {
        let selected = chunks(
            [-1, 64, 0],
            1,
            Some(([-33, 1, 0], [0, 90, 16])),
            [0, 64, 0],
            20,
        )
        .unwrap();
        assert!(selected.contains(&[-3, 0]));
        assert!(selected.contains(&[-1, -1]));
        assert!(selected.contains(&[0, 1]));
        assert_eq!(selected.len(), 11);
    }
}
