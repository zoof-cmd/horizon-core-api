//! Server-side `BuildRequestMessage` (automatic builder selection only).
use minecolonies_colony::buildings::{Building, BuildingManager, BuildingRegistry};
use minecolonies_colony::workorders::{WorkOrder, WorkOrderKind, WorkOrderType};
use mod_api::{Compound, PayloadCodec, PayloadId, Registrar, Tag};

#[derive(PayloadCodec)]
pub(crate) struct BuildRequest {
    pub dimension: String,
    pub colony_id: i32,
    pub building: i64,
    pub mode: i32,
    pub builder: i64,
}

pub(crate) fn unpack(p: i64) -> [i32; 3] {
    [
        (p >> 38) as i32,
        (p << 52 >> 52) as i32,
        (p << 26 >> 38) as i32,
    ]
}
fn pos(tag: &Tag) -> Option<[i32; 3]> {
    let Tag::Compound(p) = tag else { return None };
    let n = |key: &str| match p.get(&key.into()) {
        Some(Tag::Int(n)) => Some(*n),
        _ => None,
    };
    Some([n("x")?, n("y")?, n("z")?])
}
fn text(c: &Compound, key: &str) -> Result<String, String> {
    match c.get(&key.into()) {
        Some(Tag::String(s)) => s.to_string().map_err(|_| format!("invalid {key}")),
        _ => Err(format!("missing {key}")),
    }
}
fn prepare(colony: &Compound, at: [i32; 3], mode: i32) -> Result<(Compound, String), String> {
    let Tag::Compound(manager) = colony
        .get(&"buildingManager".into())
        .ok_or("missing building manager")?
    else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
        return Err("invalid buildings".into());
    };
    let mut found = None;
    for entry in buildings {
        let Tag::Compound(entry) = entry else {
            return Err("invalid building".into());
        };
        let location = entry
            .get(&"location".into())
            .and_then(pos)
            .ok_or("invalid location")?;
        if location == at {
            if found.is_some() {
                return Err("duplicate building".into());
            }
            found = Some(entry);
        }
    }
    let source = found.ok_or("building missing")?;
    let kind = text(source, "type")?;
    let pack = text(source, "pack")?;
    let path = text(source, "path")?;
    if pack.is_empty()
        || path.contains('\\')
        || path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
        || !path
            .strip_suffix(".blueprint")
            .is_some_and(|stem| stem.chars().last().is_some_and(|ch| ch.is_ascii_digit()))
    {
        return Err("invalid blueprint path".into());
    }
    let level = match source.get(&"schematicLevel".into()) {
        Some(Tag::Int(n)) if *n >= 0 => *n,
        _ => return Err("invalid building level".into()),
    };
    let registry = BuildingRegistry::minecolonies();
    let definition = registry.get(&kind).ok_or("unknown building")?;
    let order_type = match mode {
        0 if level == 0 => WorkOrderType::Build,
        0 if level < definition.max_level => WorkOrderType::Upgrade,
        1 if level > 0 => WorkOrderType::Repair,
        2 if level > 0 => WorkOrderType::Remove,
        _ => return Err("invalid request for building level".into()),
    };
    if let Some(parent) = source.get(&"parentSchem".into()) {
        if pos(parent).ok_or("invalid parent")? != [0, 0, 0] {
            return Err("child-building requests are not supported yet".into());
        }
    }
    let mut building = Building::new(&kind, at, &pack, &path);
    building.level = level;
    building.rotation = match source.get(&"rotation".into()) {
        Some(Tag::Int(n)) => *n,
        None => 0,
        _ => return Err("invalid rotation".into()),
    };
    building.mirrored = match source.get(&"mirror".into()) {
        Some(Tag::Byte(n)) => *n != 0,
        None => false,
        _ => return Err("invalid mirror".into()),
    };
    let mut manager = BuildingManager::default();
    manager.buildings.insert(at, building.clone());
    let mut order = WorkOrder::for_building(order_type, &building, &manager);
    let mut updated = colony.clone();
    let work = updated.entry("work".into()).or_insert_with(|| {
        Tag::Compound(
            [
                ("newsystem".into(), Tag::Byte(1)),
                ("workOrders".into(), Tag::List(vec![])),
            ]
            .into(),
        )
    });
    let Tag::Compound(work) = work else {
        return Err("invalid work manager".into());
    };
    if !matches!(work.get(&"newsystem".into()), Some(Tag::Byte(1))) {
        return Err("unsupported work manager".into());
    }
    let Some(Tag::List(orders)) = work.get_mut(&"workOrders".into()) else {
        return Err("invalid work orders".into());
    };
    let mut max_id = 0;
    let mut ids = std::collections::HashSet::new();
    for entry in orders.iter() {
        let Tag::Compound(existing) = entry else {
            return Err("invalid work order".into());
        };
        let decoded = crate::work_order_nbt::read(existing, &|_| None)?;
        let Some(Tag::Int(id)) = existing.get(&"id".into()) else {
            return Err("invalid order id".into());
        };
        if *id <= 0 || !ids.insert(*id) {
            return Err("invalid order id".into());
        }
        max_id = max_id.max(*id);
        let location = existing
            .get(&"location".into())
            .and_then(pos)
            .ok_or("invalid order location")?;
        if location == at && matches!(decoded.kind, WorkOrderKind::Building { .. }) {
            return Err("building already has a work order".into());
        }
    }
    order.id = max_id.checked_add(1).ok_or("order ids exhausted")?;
    let result_path = order.path.clone();
    orders.push(Tag::Compound(crate::work_order_nbt::write(&order)?));
    Ok((updated, result_path))
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut reg = payloads.registrar("1").optional();
    reg.play_to_server_typed::<BuildRequest>(
        PayloadId("minecolonies:build_request".into()),
        |m, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            if m.dimension != host.dimension()
                || player.dimension(host).map(|d| d.to_string()).as_deref()
                    != Some(m.dimension.as_str())
            {
                return Ok(());
            }
            if m.builder != 0 {
                return Err("specific builder selection is not implemented".into());
            }
            let at = unpack(m.building);
            let Some(p) = player.entity().position(host) else {
                return Ok(());
            };
            if p.iter().any(|v| !v.is_finite())
                || p.into_iter()
                    .zip(at)
                    .map(|(a, b)| {
                        let d = i128::from(a.floor() as i32) - i128::from(b);
                        d * d
                    })
                    .sum::<i128>()
                    > 25
            {
                return Ok(());
            }
            if crate::colony_manager::read_claim(host, [at[0].div_euclid(16), at[2].div_euclid(16)])
                .map_err(|e| format!("{e:?}"))?
                != Some(m.colony_id)
            {
                return Ok(());
            }
            let mut manager =
                crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
            let Some(colony) = manager
                .colonies
                .iter_mut()
                .find(|c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == m.colony_id))
            else {
                return Ok(());
            };
            let perms = crate::permissions::read(colony).map_err(|_| "invalid permissions")?;
            if !crate::permissions::allowed(
                &perms,
                player.uuid(),
                minecolonies_colony::permissions::Action::ManageHuts,
                false,
            ) {
                return Ok(());
            }
            let (updated, path) = prepare(colony, at, m.mode)?;
            let Tag::Compound(building_manager) = colony
                .get(&"buildingManager".into())
                .ok_or("missing building manager")?
            else {
                return Err("invalid manager".into());
            };
            let Some(Tag::List(buildings)) = building_manager.get(&"buildings".into()) else {
                return Err("invalid buildings".into());
            };
            let pack = buildings
                .iter()
                .find_map(|b| match b {
                    Tag::Compound(c) if c.get(&"location".into()).and_then(pos) == Some(at) => {
                        text(c, "pack").ok()
                    }
                    _ => None,
                })
                .ok_or("missing pack")?;
            if !structurize::build_tool::blueprint_exists(&pack, &path) {
                return Err("target blueprint not found".into());
            }
            *colony = updated;
            crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))?;
            Ok(())
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builds_level_zero_and_rejects_duplicate_order_without_mutation() {
        let building = Building::new(
            "minecolonies:builder",
            [1, 64, 2],
            "Oak",
            "builder1.blueprint",
        );
        let colony: Compound = [(
            "buildingManager".into(),
            Tag::Compound(
                [(
                    "buildings".into(),
                    Tag::List(vec![Tag::Compound(
                        crate::build_tool_orders::as_compound(building.to_json()).unwrap(),
                    )]),
                )]
                .into(),
            ),
        )]
        .into();
        let (result, path) = prepare(&colony, [1, 64, 2], 0).unwrap();
        assert_eq!(path, "builder1.blueprint");
        assert!(prepare(&result, [1, 64, 2], 0).is_err());
        assert!(!colony.contains_key(&"work".into()));
    }
    #[test]
    fn decoration_at_building_position_does_not_block_building_order() {
        let building = Building::new(
            "minecolonies:builder",
            [1, 64, 2],
            "Oak",
            "builder1.blueprint",
        );
        let mut decoration = WorkOrder::decoration(
            WorkOrderType::Build,
            "Oak",
            "decoration1.blueprint",
            "",
            [1, 64, 2],
            0,
            false,
            0,
        );
        decoration.id = 1;
        let colony: Compound = [
            (
                "buildingManager".into(),
                Tag::Compound(
                    [(
                        "buildings".into(),
                        Tag::List(vec![Tag::Compound(
                            crate::build_tool_orders::as_compound(building.to_json()).unwrap(),
                        )]),
                    )]
                    .into(),
                ),
            ),
            (
                "work".into(),
                Tag::Compound(
                    [
                        ("newsystem".into(), Tag::Byte(1)),
                        (
                            "workOrders".into(),
                            Tag::List(vec![Tag::Compound(
                                crate::work_order_nbt::write(&decoration).unwrap(),
                            )]),
                        ),
                    ]
                    .into(),
                ),
            ),
        ]
        .into();
        let (updated, _) = prepare(&colony, [1, 64, 2], 0).unwrap();
        let Some(Tag::Compound(work)) = updated.get(&"work".into()) else {
            panic!()
        };
        let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else {
            panic!()
        };
        assert_eq!(orders.len(), 2);
    }
    #[test]
    fn java_wire_includes_building_and_builder_positions() {
        let request = BuildRequest {
            dimension: "minecraft:overworld".into(),
            colony_id: 1,
            building: -1,
            mode: 2,
            builder: 0,
        };
        let bytes = mod_api::encode_payload(&request, 128).unwrap();
        let mut expected = vec![19];
        expected.extend_from_slice(b"minecraft:overworld");
        expected.extend_from_slice(&1_i32.to_be_bytes());
        expected.extend_from_slice(&(-1_i64).to_be_bytes());
        expected.extend_from_slice(&2_i32.to_be_bytes());
        expected.extend_from_slice(&0_i64.to_be_bytes());
        assert_eq!(bytes, expected);
        assert_eq!(unpack(-1), [-1, -1, -1]);
    }
}
