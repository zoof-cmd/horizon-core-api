//! Remove a broken hut and dependent building/order records.
use mod_api::{Compound, HostTransaction, ServerHost, Tag};
use std::collections::HashSet;

/// The request-manager port will replace this single integration point.
fn cancel_building_requests(colony: &mut Compound, building_id: [i32; 3]) -> Result<(), String> {
    crate::request_nbt::cancel_building_requests(colony, building_id)
        .map(|_| ())
        .map_err(str::to_owned)
}

fn release_assigned(colony: &mut Compound, removed: &HashSet<[i32; 3]>) -> Result<(), String> {
    let citizens =
        crate::colony_manager::ColonyManager::citizens(colony).map_err(|_| "invalid citizens")?;
    if citizens.is_empty() {
        return Ok(());
    }
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
        return Err("invalid buildings".into());
    };
    let registry = minecolonies_colony::buildings::BuildingRegistry::minecolonies();
    let mut workers = HashSet::new();
    let mut residents = HashSet::new();
    for entry in buildings {
        let Tag::Compound(building) = entry else {
            return Err("invalid building".into());
        };
        if !building
            .get(&"location".into())
            .and_then(pos)
            .is_some_and(|p| removed.contains(&p))
        {
            continue;
        }
        let Some(Tag::String(kind)) = building.get(&"type".into()) else {
            return Err("missing removed building type".into());
        };
        let kind = kind
            .to_string()
            .map_err(|_| "invalid removed building type")?;
        let definition = registry.get(&kind).ok_or("unknown removed building type")?;
        for key in &definition.modules {
            let module = registry.modules.get(key).ok_or("unknown building module")?;
            let is_home = matches!(
                module.kind.as_str(),
                "LivingBuildingModule" | "TavernLivingBuildingModule"
            );
            if !is_home && module.worker.is_none() {
                continue;
            }
            let assigned =
                crate::citizen::housing::read(building, key).ok_or("invalid assigned citizens")?;
            if is_home {
                residents.extend(assigned.residents.iter().copied());
            }
            if module.worker.is_some() {
                workers.extend(assigned.residents);
            }
        }
    }
    let ids: HashSet<_> = citizens
        .iter()
        .filter_map(|citizen| match citizen.get(&"id".into()) {
            Some(Tag::Int(id)) => Some(*id),
            _ => None,
        })
        .collect();
    for id in workers.intersection(&ids) {
        crate::citizen::work::remove(colony, *id).ok_or("cannot release worker")?;
    }
    let mut citizens =
        crate::colony_manager::ColonyManager::citizens(colony).map_err(|_| "invalid citizens")?;
    for citizen in &mut citizens {
        if matches!(citizen.get(&"id".into()), Some(Tag::Int(id)) if residents.contains(id)) {
            citizen.insert(
                "beds".into(),
                Tag::Compound(
                    [
                        ("x".into(), Tag::Int(0)),
                        ("y".into(), Tag::Int(0)),
                        ("z".into(), Tag::Int(0)),
                    ]
                    .into(),
                ),
            );
        }
    }
    crate::colony_manager::ColonyManager::set_citizens(colony, citizens);
    Ok(())
}

fn pos(tag: &Tag) -> Option<[i32; 3]> {
    let Tag::Compound(c) = tag else { return None };
    let get = |key: &str| match c.get(&key.into()) {
        Some(Tag::Int(n)) => Some(*n),
        _ => None,
    };
    Some([get("x")?, get("y")?, get("z")?])
}

pub(crate) fn position(tag: &Tag) -> Option<[i32; 3]> { pos(tag) }

pub(crate) fn claim_removals(colony: &Compound, removed: &[[i32; 3]]) -> Result<Vec<([i32; 3], [i32; 2])>, String> {
    let center = colony.get(&"center".into()).and_then(pos).ok_or("invalid colony center")?;
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
        return Err("invalid buildings".into());
    };
    let mut claims = Vec::new();
    for &anchor in removed {
        let building = buildings.iter().find_map(|entry| match entry {
            Tag::Compound(b) if b.get(&"location".into()).and_then(pos) == Some(anchor) => Some(b),
            _ => None,
        }).ok_or("removed building missing")?;
        let kind = match building.get(&"type".into()) {
            Some(Tag::String(v)) => v.to_string().map_err(|_| "invalid building type")?,
            _ => return Err("invalid building type".into()),
        };
        let level = match building.get(&"schematicLevel".into()) {
            Some(Tag::Int(v)) => *v,
            None => 0,
            _ => return Err("invalid building level".into()),
        };
        let mut towers_at_least_four = true;
        if kind == "minecolonies:barracks" {
            if let Some(towers) = building.get(&"towers".into()) {
                let Tag::List(towers) = towers else { return Err("invalid barracks towers".into()) };
                for tower in towers {
                    let Tag::Compound(tower) = tower else { return Err("invalid barracks tower".into()) };
                    let location = tower.get(&"pos".into()).and_then(pos).ok_or("invalid tower position")?;
                    if buildings.iter().any(|entry| match entry {
                        Tag::Compound(b) if b.get(&"location".into()).and_then(pos) == Some(location) =>
                            !matches!(b.get(&"schematicLevel".into()), Some(Tag::Int(n)) if *n >= 4),
                        _ => false,
                    }) {
                        towers_at_least_four = false;
                    }
                }
            }
        }
        let corners = match (building.get(&"corner1".into()), building.get(&"corner2".into())) {
            (None, None) => None,
            (Some(a), Some(b)) => {
                let a = pos(a).ok_or("invalid corner")?;
                let b = pos(b).ok_or("invalid corner")?;
                crate::construction_tape::known_corners(a, b).then_some((a, b))
            }
            _ => return Err("incomplete corners".into()),
        };
        let radius = crate::building_claims::claim_radius(&kind, level, towers_at_least_four);
        // Java's default maxColonySize is 20; the server config is not ported yet.
        for chunk in crate::building_claims::chunks(anchor, radius, corners, center, 20)? {
            claims.push((anchor, chunk));
        }
    }
    Ok(claims)
}

fn removed_corners(before: &Compound, after: &Compound) -> Vec<([i32; 3], [i32; 3])> {
    fn buildings(colony: &Compound) -> Option<&[Tag]> {
        let Tag::Compound(manager) = colony.get(&"buildingManager".into())? else {
            return None;
        };
        let Tag::List(buildings) = manager.get(&"buildings".into())? else {
            return None;
        };
        Some(buildings)
    }
    let Some(before) = buildings(before) else {
        return Vec::new();
    };
    let Some(after) = buildings(after) else {
        return Vec::new();
    };
    let remaining: HashSet<_> = after
        .iter()
        .filter_map(|entry| match entry {
            Tag::Compound(c) => c.get(&"location".into()).and_then(pos),
            _ => None,
        })
        .collect();
    before
        .iter()
        .filter_map(|entry| {
            let Tag::Compound(c) = entry else { return None };
            let location = c.get(&"location".into()).and_then(pos)?;
            if remaining.contains(&location) {
                return None;
            }
            let corners = (
                c.get(&"corner1".into()).and_then(pos)?,
                c.get(&"corner2".into()).and_then(pos)?,
            );
            crate::construction_tape::known_corners(corners.0, corners.1).then_some(corners)
        })
        .collect()
}

fn removed_positions(before: &Compound, after: &Compound) -> Result<Vec<[i32; 3]>, String> {
    fn positions(colony: &Compound) -> Result<HashSet<[i32; 3]>, String> {
        let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else {
            return Err("invalid building manager".into());
        };
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
            return Err("invalid buildings".into());
        };
        buildings.iter().map(|entry| match entry {
            Tag::Compound(building) => building.get(&"location".into())
                .and_then(pos).ok_or_else(|| "invalid building position".into()),
            _ => Err("invalid building".into()),
        }).collect()
    }
    let previous = positions(before)?;
    let remaining = positions(after)?;
    Ok(previous.difference(&remaining).copied().collect())
}

fn remove(colony: &Compound, target: [i32; 3]) -> Result<Option<Compound>, String> {
    let mut result = colony.clone();
    let Some(Tag::Compound(manager)) = result.get_mut(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else {
        return Err("invalid building list".into());
    };
    let mut links = Vec::new();
    let mut seen = HashSet::new();
    for entry in buildings.iter() {
        let Tag::Compound(entry) = entry else {
            return Err("invalid building".into());
        };
        let p = entry
            .get(&"location".into())
            .and_then(pos)
            .ok_or("invalid building location")?;
        if !seen.insert(p) {
            return Err("duplicate building location".into());
        }
        let parent = match entry.get(&"parentSchem".into()) {
            Some(tag) => pos(tag).ok_or("invalid parent position")?,
            None => [0, 0, 0],
        };
        links.push((p, parent));
    }
    if !seen.contains(&target) {
        return Ok(None);
    }
    let mut removed = HashSet::from([target]);
    loop {
        let before = removed.len();
        for &(child, parent) in &links {
            if parent != [0, 0, 0] && removed.contains(&parent) {
                removed.insert(child);
            }
        }
        if before == removed.len() {
            break;
        }
    }
    let removed_in_order: Vec<_> = links
        .iter()
        .filter_map(|(position, _)| removed.contains(position).then_some(*position))
        .collect();
    release_assigned(&mut result, &removed)?;
    for building_id in removed_in_order {
        // Keep the building record available until the group-5 request hook
        // can inspect its requester and datastore tokens.
        cancel_building_requests(&mut result, building_id)?;
        crate::request_nbt::remove_building_provider(&mut result, building_id).map_err(str::to_owned)?;
    }
    let Some(Tag::Compound(manager)) = result.get_mut(&"buildingManager".into()) else {
        unreachable!()
    };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else {
        unreachable!()
    };
    buildings.retain(|entry| match entry {
        Tag::Compound(c) => {
            !removed.contains(&c.get(&"location".into()).and_then(pos).expect("validated"))
        }
        _ => unreachable!(),
    });
    let mut cancelled_builders = Vec::new();
    if let Some(work) = result.get_mut(&"work".into()) {
        let Tag::Compound(work) = work else {
            return Err("invalid work manager".into());
        };
        let Some(Tag::List(orders)) = work.get_mut(&"workOrders".into()) else {
            return Err("invalid work orders".into());
        };
        for entry in orders.iter() {
            let Tag::Compound(order) = entry else {
                return Err("invalid work order".into());
            };
            if order.get(&"location".into()).and_then(pos).is_none() {
                return Err("invalid work order position".into());
            }
            if !matches!(order.get(&"type".into()), Some(Tag::String(_))) {
                return Err("invalid work order type".into());
            }
            let is_removed_building_order = matches!(order.get(&"type".into()),
                Some(Tag::String(kind)) if kind.to_string().ok().as_deref() == Some("building"))
                && order
                    .get(&"location".into())
                    .and_then(pos)
                    .is_some_and(|p| removed.contains(&p));
            if is_removed_building_order {
                if matches!(order.get(&"claimedBy".into()), Some(Tag::Int(id)) if *id != 0) {
                    return Err("legacy claimed order requires citizen resolution".into());
                }
                if let Some(claimed) = order.get(&"claimedByBuilding".into()).and_then(pos) {
                    if claimed != [0, 0, 0] {
                        let Some(Tag::Int(id)) = order.get(&"id".into()) else {
                            return Err("claimed order has invalid id".into());
                        };
                        cancelled_builders.push((claimed, *id));
                    }
                }
            }
        }
        orders.retain(|entry| match entry {
            Tag::Compound(c) => {
                let building_order = matches!(c.get(&"type".into()),
                    Some(Tag::String(kind)) if kind.to_string().ok().as_deref() == Some("building"));
                !building_order || !removed.contains(&c.get(&"location".into()).and_then(pos).expect("validated"))
            }
            _ => unreachable!(),
        });
        for entry in orders {
            let Tag::Compound(order) = entry else {
                unreachable!()
            };
            if order
                .get(&"claimedByBuilding".into())
                .and_then(pos)
                .is_some_and(|p| removed.contains(&p))
            {
                order.insert(
                    "claimedByBuilding".into(),
                    Tag::Compound(
                        [
                            ("x".into(), Tag::Int(0)),
                            ("y".into(), Tag::Int(0)),
                            ("z".into(), Tag::Int(0)),
                        ]
                        .into(),
                    ),
                );
            }
        }
    }
    let Some(Tag::Compound(manager)) = result.get_mut(&"buildingManager".into()) else {
        unreachable!()
    };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else {
        unreachable!()
    };
    let mut builders_to_cancel = Vec::new();
    for entry in buildings {
        let Tag::Compound(building) = entry else {
            unreachable!()
        };
        let Some(location) = building.get(&"location".into()).and_then(pos) else {
            unreachable!()
        };
        let Some(Tag::String(kind)) = building.get(&"type".into()) else {
            continue;
        };
        let Ok(kind) = kind.to_string() else { continue };
        if !minecolonies_colony::workorders::is_structure_builder(&kind) {
            continue;
        }
        let Some(Tag::Int(active)) = building.get(&"workorder".into()) else {
            continue;
        };
        if cancelled_builders
            .iter()
            .any(|(builder, id)| *builder == location && *id == *active)
        {
            building.remove(&"workorder".into());
            building.remove(&"newProgressPos".into());
            building.remove(&"newProgressStage".into());
            builders_to_cancel.push(location);
        }
    }
    for builder in builders_to_cancel {
        cancel_building_requests(&mut result, builder)?;
    }
    Ok(Some(result))
}

pub(crate) fn destroyed(host: &mut dyn ServerHost, event: &mod_api::PlayerDestroyedBlockEvent) {
    let Some(name) = host.block_state_string(event.state) else {
        return;
    };
    let block = name.split('[').next().unwrap_or("");
    let known = minecolonies_colony::buildings::BuildingRegistry::minecolonies()
        .types
        .values()
        .any(|b| crate::registry::building_block_id(&b.block) == block);
    if !known {
        return;
    }
    let result = (|| -> Result<(), String> {
        let p = event.pos;
        let Some(claim) =
            crate::colony_manager::read_claim(host, [p[0].div_euclid(16), p[2].div_euclid(16)])
                .map_err(|e| format!("{e:?}"))?
        else {
            return Ok(());
        };
        let manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
        let colony = manager
            .colonies
            .iter()
            .find(|c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == claim))
            .ok_or("colony missing")?;
        if let Some(updated) = remove(colony, p)? {
            let positions = removed_positions(colony, &updated)?;
            let claims = claim_removals(colony, &positions)?;
            let level = host.level(host.dimension()).ok_or("level unavailable")?;
            crate::building_claims::prepare_removal(host, level, claim, p, claims)?.enqueue(host)?;
        }
        Ok(())
    })();
    if let Err(error) = result {
        let _ = host.messages().console_log(
            "minecolonies",
            mod_api::ConsoleLevel::Warn,
            &format!("hut removal: {error}"),
        );
    }
    // TODO(Port) AbstractBuilding::destroy: notify modules, citizens and requests.
}

pub(crate) fn complete_removal(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    claim: i32,
    target: [i32; 3],
    expected: &[([i32; 3], [i32; 2])],
) -> Result<(), String> {
    if host.block_entity(level, target).is_some() {
        return Err("hut position was occupied again".into());
    }
    let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let colony = manager.colonies.iter_mut()
        .find(|c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == claim))
        .ok_or("colony missing")?;
    let updated = remove(colony, target)?.ok_or("building already removed")?;
    let positions = removed_positions(colony, &updated)?;
    let actual: std::collections::BTreeSet<_> = claim_removals(colony, &positions)?.into_iter().collect();
    if actual != expected.iter().copied().collect() {
        return Err("building claims changed while chunks loaded".into());
    }
    let corners = removed_corners(colony, &updated);
    *colony = updated;
    crate::building_claim_journal::remove(colony, &crate::building_claim_journal::Entry {
        target,
        upgrade: None,
        claims: expected.to_vec(),
    })?;
    host.transaction(|host, _| -> Result<(), String> {
        for &(position, chunk) in expected {
            crate::colony_manager::update_building_claim(host, chunk, claim, position, false)
                .map_err(|e| format!("{e:?}"))?;
        }
        crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))
    })?;
    for (a, b) in corners {
        crate::construction_tape::remove(host, level, a, b)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn claim_removal_uses_building_level_and_stored_corners() {
        let colony: Compound = [
            ("center".into(), p(0)),
            ("buildingManager".into(), Tag::Compound([
                ("buildings".into(), Tag::List(vec![Tag::Compound([
                    ("type".into(), Tag::String("minecolonies:builder".into())),
                    ("location".into(), p(-1)),
                    ("schematicLevel".into(), Tag::Int(1)),
                    ("corner1".into(), p(-33)),
                    ("corner2".into(), p(0)),
                ].into())])),
            ].into())),
        ].into();
        let claims = claim_removals(&colony, &[[-1, 64, 0]]).unwrap();
        assert_eq!(claims.len(), 10);
        assert!(claims.contains(&([-1, 64, 0], [-3, 0])));
        assert!(claims.contains(&([-1, 64, 0], [0, 1])));
    }

    #[test]
    fn finds_removed_parent_and_child_without_other_buildings() {
        let colony = |locations: &[i32]| -> Compound {
            [("buildingManager".into(), Tag::Compound([
                ("buildings".into(), Tag::List(locations.iter().map(|x| Tag::Compound([
                    ("location".into(), p(*x)),
                ].into())).collect())),
            ].into()))].into()
        };
        let removed: HashSet<_> = removed_positions(&colony(&[-17, 1, 32]), &colony(&[32]))
            .unwrap().into_iter().collect();
        assert_eq!(removed, HashSet::from([[-17, 64, 0], [1, 64, 0]]));
    }

    fn p(x: i32) -> Tag {
        Tag::Compound(
            [
                ("x".into(), Tag::Int(x)),
                ("y".into(), Tag::Int(64)),
                ("z".into(), Tag::Int(0)),
            ]
            .into(),
        )
    }
    #[test]
    fn removes_children_and_their_orders_preserves_unrelated_data() {
        let b = |x, parent| {
            Tag::Compound([("location".into(), p(x)), ("parentSchem".into(), parent)].into())
        };
        let order = |x| {
            Tag::Compound(
                [
                    ("location".into(), p(x)),
                    ("type".into(), Tag::String("building".into())),
                ]
                .into(),
            )
        };
        let colony: Compound = [
            ("other".into(), Tag::Int(3)),
            (
                "buildingManager".into(),
                Tag::Compound(
                    [(
                        "buildings".into(),
                        Tag::List(vec![
                            b(
                                1,
                                Tag::Compound(
                                    [
                                        ("x".into(), Tag::Int(0)),
                                        ("y".into(), Tag::Int(0)),
                                        ("z".into(), Tag::Int(0)),
                                    ]
                                    .into(),
                                ),
                            ),
                            b(2, p(1)),
                            b(3, p(2)),
                            b(4, p(9)),
                        ]),
                    )]
                    .into(),
                ),
            ),
            (
                "work".into(),
                Tag::Compound(
                    [(
                        "workOrders".into(),
                        Tag::List(vec![order(1), order(3), order(4)]),
                    )]
                    .into(),
                ),
            ),
        ]
        .into();
        let out = remove(&colony, [1, 64, 0]).unwrap().unwrap();
        assert_eq!(out.get(&"other".into()), Some(&Tag::Int(3)));
        let Some(Tag::Compound(manager)) = out.get(&"buildingManager".into()) else {
            panic!()
        };
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
            panic!()
        };
        assert_eq!(buildings.len(), 1);
        let Some(Tag::Compound(work)) = out.get(&"work".into()) else {
            panic!()
        };
        let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else {
            panic!()
        };
        assert_eq!(orders.len(), 1);
        assert!(remove(&out, [1, 64, 0]).unwrap().is_none());
    }

    #[test]
    fn malformed_order_does_not_change_original_colony() {
        let colony: Compound = [
            (
                "buildingManager".into(),
                Tag::Compound(
                    [(
                        "buildings".into(),
                        Tag::List(vec![Tag::Compound([("location".into(), p(1))].into())]),
                    )]
                    .into(),
                ),
            ),
            (
                "work".into(),
                Tag::Compound([("workOrders".into(), Tag::List(vec![Tag::Int(8)]))].into()),
            ),
        ]
        .into();
        let original = colony.clone();
        assert!(remove(&colony, [1, 64, 0]).is_err());
        assert_eq!(colony, original);
    }

    #[test]
    fn removed_homes_and_workplaces_release_assigned_citizens() {
        let building = |kind: &str, x, module: &str, id| {
            Tag::Compound(
                [
                    ("type".into(), Tag::String(kind.into())),
                    ("location".into(), p(x)),
                    ("schematicLevel".into(), Tag::Int(1)),
                    (
                        "building_modules".into(),
                        Tag::Compound(
                            [(
                                module.into(),
                                Tag::Compound(
                                    [("residents".into(), Tag::IntArray(vec![id]))].into(),
                                ),
                            )]
                            .into(),
                        ),
                    ),
                ]
                .into(),
            )
        };
        let mut home = match building("minecolonies:residence", 2, "living", 1) {
            Tag::Compound(c) => c,
            _ => unreachable!(),
        };
        home.insert("parentSchem".into(), p(1));
        let citizen = |id, with_job| {
            Tag::Compound(
                [
                    ("id".into(), Tag::Int(id)),
                    ("beds".into(), p(9)),
                    (
                        "job".into(),
                        if with_job {
                            Tag::Compound(
                                [
                                    ("type".into(), Tag::String("minecolonies:builder".into())),
                                    ("workPos".into(), p(1)),
                                ]
                                .into(),
                            )
                        } else {
                            Tag::Compound(
                                [("type".into(), Tag::String("minecolonies:baker".into()))].into(),
                            )
                        },
                    ),
                ]
                .into(),
            )
        };
        let colony: Compound = [
            (
                "buildingManager".into(),
                Tag::Compound(
                    [(
                        "buildings".into(),
                        Tag::List(vec![
                            building("minecolonies:builder", 1, "builder_work", 1),
                            Tag::Compound(home),
                            building("minecolonies:baker", 3, "baker_work", 2),
                        ]),
                    )]
                    .into(),
                ),
            ),
            (
                "citizens".into(),
                Tag::List(vec![citizen(1, true), citizen(2, false)]),
            ),
        ]
        .into();
        let after = remove(&colony, [1, 64, 0]).unwrap().unwrap();
        let citizens = crate::colony_manager::ColonyManager::citizens(&after).unwrap();
        assert!(!citizens[0].contains_key(&"job".into()));
        assert_eq!(
            citizens[0].get(&"beds".into()).and_then(pos),
            Some([0, 0, 0])
        );
        assert!(citizens[1].contains_key(&"job".into()));
        assert_eq!(
            citizens[1].get(&"beds".into()).and_then(pos),
            Some([9, 64, 0])
        );
    }

    #[test]
    fn malformed_assignments_leave_original_colony_unchanged() {
        let colony: Compound = [
            (
                "citizens".into(),
                Tag::List(vec![Tag::Compound([("id".into(), Tag::Int(1))].into())]),
            ),
            (
                "buildingManager".into(),
                Tag::Compound(
                    [(
                        "buildings".into(),
                        Tag::List(vec![Tag::Compound(
                            [
                                ("type".into(), Tag::String("minecolonies:builder".into())),
                                ("location".into(), p(1)),
                                (
                                    "building_modules".into(),
                                    Tag::Compound(
                                        [(
                                            "builder_work".into(),
                                            Tag::Compound(
                                                [("residents".into(), Tag::Int(42))].into(),
                                            ),
                                        )]
                                        .into(),
                                    ),
                                ),
                            ]
                            .into(),
                        )]),
                    )]
                    .into(),
                ),
            ),
        ]
        .into();
        let before = colony.clone();
        assert!(remove(&colony, [1, 64, 0]).is_err());
        assert_eq!(colony, before);
    }

    #[test]
    fn removing_claimed_order_clears_only_matching_builder_progress() {
        let target = Tag::Compound([("location".into(), p(1))].into());
        let builder = |x, order_id| {
            Tag::Compound(
                [
                    ("type".into(), Tag::String("minecolonies:builder".into())),
                    ("location".into(), p(x)),
                    ("workorder".into(), Tag::Int(order_id)),
                    ("newProgressPos".into(), p(4)),
                    ("newProgressStage".into(), Tag::Int(2)),
                ]
                .into(),
            )
        };
        let order = Tag::Compound(
            [
                ("type".into(), Tag::String("building".into())),
                ("location".into(), p(1)),
                ("id".into(), Tag::Int(7)),
                ("claimedByBuilding".into(), p(2)),
            ]
            .into(),
        );
        let colony: Compound = [
            (
                "buildingManager".into(),
                Tag::Compound(
                    [(
                        "buildings".into(),
                        Tag::List(vec![target, builder(2, 7), builder(3, 8)]),
                    )]
                    .into(),
                ),
            ),
            (
                "work".into(),
                Tag::Compound([("workOrders".into(), Tag::List(vec![order]))].into()),
            ),
        ]
        .into();
        let after = remove(&colony, [1, 64, 0]).unwrap().unwrap();
        let Some(Tag::Compound(manager)) = after.get(&"buildingManager".into()) else {
            panic!()
        };
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
            panic!()
        };
        let Tag::Compound(changed) = &buildings[0] else {
            panic!()
        };
        let Tag::Compound(untouched) = &buildings[1] else {
            panic!()
        };
        assert!(!changed.contains_key(&"workorder".into()));
        assert!(!changed.contains_key(&"newProgressPos".into()));
        assert!(!changed.contains_key(&"newProgressStage".into()));
        assert_eq!(untouched.get(&"workorder".into()), Some(&Tag::Int(8)));
        assert_eq!(untouched.get(&"newProgressPos".into()), Some(&p(4)));
    }

    #[test]
    fn tape_cleanup_only_uses_removed_building_corners() {
        let building = |x| {
            Tag::Compound(
                [
                    ("location".into(), p(x)),
                    ("corner1".into(), p(x - 1)),
                    ("corner2".into(), p(x + 1)),
                ]
                .into(),
            )
        };
        let colony: Compound = [(
            "buildingManager".into(),
            Tag::Compound(
                [(
                    "buildings".into(),
                    Tag::List(vec![building(1), building(5)]),
                )]
                .into(),
            ),
        )]
        .into();
        let after = remove(&colony, [1, 64, 0]).unwrap().unwrap();
        assert_eq!(
            removed_corners(&colony, &after),
            vec![([0, 64, 0], [2, 64, 0])]
        );
    }

    #[test]
    fn preserves_decoration_order_at_the_removed_hut() {
        let order = |kind: &str| {
            Tag::Compound(
                [
                    ("location".into(), p(1)),
                    ("type".into(), Tag::String(kind.into())),
                ]
                .into(),
            )
        };
        let colony: Compound = [
            (
                "buildingManager".into(),
                Tag::Compound(
                    [(
                        "buildings".into(),
                        Tag::List(vec![Tag::Compound([("location".into(), p(1))].into())]),
                    )]
                    .into(),
                ),
            ),
            (
                "work".into(),
                Tag::Compound(
                    [(
                        "workOrders".into(),
                        Tag::List(vec![order("building"), order("decoration")]),
                    )]
                    .into(),
                ),
            ),
        ]
        .into();
        let out = remove(&colony, [1, 64, 0]).unwrap().unwrap();
        let Some(Tag::Compound(work)) = out.get(&"work".into()) else {
            panic!()
        };
        let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else {
            panic!()
        };
        assert_eq!(orders, &vec![order("decoration")]);
    }
}
