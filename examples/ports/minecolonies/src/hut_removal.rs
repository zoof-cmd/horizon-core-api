//! Remove a broken hut and dependent building/order records.
use mod_api::{Compound, ServerHost, Tag};
use std::collections::HashSet;

fn pos(tag: &Tag) -> Option<[i32; 3]> {
    let Tag::Compound(c) = tag else { return None };
    let get = |key: &str| match c.get(&key.into()) {
        Some(Tag::Int(n)) => Some(*n),
        _ => None,
    };
    Some([get("x")?, get("y")?, get("z")?])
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
    buildings.retain(|entry| match entry {
        Tag::Compound(c) => {
            !removed.contains(&c.get(&"location".into()).and_then(pos).expect("validated"))
        }
        _ => unreachable!(),
    });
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
        let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
        let colony = manager
            .colonies
            .iter_mut()
            .find(|c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == claim))
            .ok_or("colony missing")?;
        if let Some(updated) = remove(colony, p)? {
            let corners = removed_corners(colony, &updated);
            *colony = updated;
            crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))?;
            if !corners.is_empty() {
                let level = host
                    .players()
                    .acting_player()
                    .and_then(|player| player.entity().level(host))
                    .ok_or("cannot find level for construction tape")?;
                for (a, b) in corners {
                    crate::construction_tape::remove(host, level, a, b)?;
                }
            }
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

#[cfg(test)]
mod tests {
    use super::*;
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
