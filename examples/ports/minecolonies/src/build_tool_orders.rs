//! Pure preparation of a hut record and its Java-format build order.
use minecolonies_colony::buildings::{Building, BuildingManager, BuildingRegistry};
use minecolonies_colony::workorders::{WorkOrder, WorkOrderType};
use mod_api::{Compound, Tag};
use std::collections::HashSet;

pub(crate) fn as_compound(value: serde_json::Value) -> Result<Compound, String> {
    fn tag(value: serde_json::Value) -> Result<Tag, String> {
        Ok(match value {
            serde_json::Value::Bool(b) => Tag::Byte(i8::from(b)),
            serde_json::Value::String(s) => Tag::String(s.as_str().into()),
            serde_json::Value::Number(n) => {
                let n = n.as_i64().ok_or("non-integral number in building")?;
                Tag::Int(i32::try_from(n).map_err(|_| "building integer out of range")?)
            }
            serde_json::Value::Array(v) => {
                Tag::List(v.into_iter().map(tag).collect::<Result<_, _>>()?)
            }
            serde_json::Value::Object(v) => Tag::Compound(
                v.into_iter()
                    .map(|(k, v)| Ok((k.as_str().into(), tag(v)?)))
                    .collect::<Result<_, String>>()?,
            ),
            serde_json::Value::Null => return Err("null in building data".into()),
        })
    }
    match tag(value)? {
        Tag::Compound(c) => Ok(c),
        _ => Err("expected building compound".into()),
    }
}

fn pos_of(value: &Tag) -> Option<[i32; 3]> {
    let Tag::Compound(pos) = value else {
        return None;
    };
    let get = |key: &str| match pos.get(&key.into()) {
        Some(Tag::Int(n)) => Some(*n),
        _ => None,
    };
    Some([get("x")?, get("y")?, get("z")?])
}

/// Stage both records on a clone; malformed existing data is refused, never discarded.
pub(crate) fn prepare(
    colony: &Compound,
    block: &str,
    pack: &str,
    path: &str,
    pos: [i32; 3],
    rotation: i32,
    mirrored: bool,
) -> Result<Compound, String> {
    if pack.is_empty()
        || pack.len() > 256
        || path.len() > 2048
        || !(0..=3).contains(&rotation)
        || path.contains('\\')
        || path
            .split('/')
            .any(|p| p.is_empty() || p == "." || p == "..")
        || !path
            .strip_suffix(".blueprint")
            .is_some_and(|p| p.chars().last().is_some_and(|c| c.is_ascii_digit()))
    {
        return Err("invalid building selection".into());
    }
    let registry = BuildingRegistry::minecolonies();
    let mut matching = registry
        .types
        .values()
        .filter(|b| crate::registry::building_block_id(&b.block) == block);
    let kind = matching.next().ok_or("unknown hut block")?;
    if matching.next().is_some() {
        return Err("ambiguous hut block".into());
    }

    let mut result = colony.clone();
    let Some(Tag::Compound(manager)) = result.get_mut(&"buildingManager".into()) else {
        return Err("colony has no building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else {
        return Err("invalid building list".into());
    };
    for entry in buildings.iter() {
        let Tag::Compound(entry) = entry else {
            return Err("invalid building record".into());
        };
        let location = entry
            .get(&"location".into())
            .and_then(pos_of)
            .ok_or("invalid building location")?;
        if location == pos {
            return Err("building already exists at position".into());
        }
        if kind.id == "minecolonies:townhall" || kind.modules.iter().any(|m| m == "tavern_visitor")
        {
            let Some(Tag::String(existing)) = entry.get(&"type".into()) else {
                return Err("cannot check existing building type".into());
            };
            let existing = existing
                .to_string()
                .map_err(|_| "invalid existing building type")?;
            let existing = registry
                .get(&existing)
                .ok_or("unknown existing building type")?;
            if (kind.id == "minecolonies:townhall" && existing.id == kind.id)
                || (kind.modules.iter().any(|m| m == "tavern_visitor")
                    && existing.modules.iter().any(|m| m == "tavern_visitor"))
            {
                return Err("colony already has this unique building".into());
            }
        }
    }

    let mut building = Building::new(&kind.id, pos, pack, path);
    building.rotation = rotation;
    building.mirrored = mirrored;
    let mut manager = BuildingManager::default();
    manager.buildings.insert(pos, building.clone());
    let mut order = WorkOrder::for_building(WorkOrderType::Build, &building, &manager);
    let mut building = as_compound(building.to_json())?;
    crate::building_modules::initialize(&kind.id, pos, &mut building)?;

    // Record for a newly founded colony; older/unknown formats are not overwritten.
    let work = result.entry("work".into()).or_insert_with(|| {
        Tag::Compound(
            [
                ("newsystem".into(), Tag::Byte(1)),
                ("workOrders".into(), Tag::List(Vec::new())),
            ]
            .into(),
        )
    });
    let Tag::Compound(work) = work else {
        return Err("invalid work manager".into());
    };
    if !matches!(work.get(&"newsystem".into()), Some(Tag::Byte(1))) {
        return Err("unsupported work manager version".into());
    }
    let Some(Tag::List(orders)) = work.get_mut(&"workOrders".into()) else {
        return Err("invalid work order list".into());
    };
    let mut ids = HashSet::new();
    let mut max = 0_i32;
    for entry in orders.iter() {
        let Tag::Compound(entry) = entry else {
            return Err("invalid work order".into());
        };
        let Some(Tag::Int(id)) = entry.get(&"id".into()) else {
            return Err("invalid work order id".into());
        };
        if *id <= 0 || !ids.insert(*id) {
            return Err("duplicate or invalid work order id".into());
        }
        let location = entry
            .get(&"location".into())
            .and_then(pos_of)
            .ok_or("invalid work order location")?;
        if location == pos {
            return Err("work order already exists at position".into());
        }
        max = max.max(*id);
    }
    order.id = max.checked_add(1).ok_or("work order ids exhausted")?;
    orders.push(Tag::Compound(crate::work_order_nbt::write(&order)?));
    let Some(Tag::Compound(manager)) = result.get_mut(&"buildingManager".into()) else {
        unreachable!()
    };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else {
        unreachable!()
    };
    buildings.push(Tag::Compound(building));
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colony() -> Compound {
        [(
            "buildingManager".into(),
            Tag::Compound(
                [
                    ("buildings".into(), Tag::List(Vec::new())),
                    ("unknown".into(), Tag::Long(42)),
                ]
                .into(),
            ),
        )]
        .into()
    }

    #[test]
    fn creates_level_one_java_order_and_preserves_unknown_data() {
        let original = colony();
        let result = prepare(
            &original,
            "minecolonies:blockhutbuilder",
            "Oak",
            "fundamentals/builder4.blueprint",
            [10, 64, -5],
            1,
            true,
        )
        .unwrap();
        let Some(Tag::Compound(manager)) = result.get(&"buildingManager".into()) else {
            panic!()
        };
        assert_eq!(manager.get(&"unknown".into()), Some(&Tag::Long(42)));
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
            panic!()
        };
        assert_eq!(buildings.len(), 1);
        let Some(Tag::Compound(work)) = result.get(&"work".into()) else {
            panic!()
        };
        let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else {
            panic!()
        };
        let Tag::Compound(order) = &orders[0] else {
            panic!()
        };
        assert_eq!(order.get(&"id".into()), Some(&Tag::Int(1)));
        assert_eq!(order.get(&"currentLevel".into()), Some(&Tag::Int(0)));
        assert_eq!(order.get(&"targetLevel".into()), Some(&Tag::Int(1)));
        assert_eq!(order.get(&"isMirrored".into()), Some(&Tag::Byte(1)));
        assert_eq!(
            order.get(&"structurePath".into()),
            Some(&Tag::String("fundamentals/builder1.blueprint".into()))
        );
        assert!(!original.contains_key(&"work".into()));
        assert!(
            prepare(
                &result,
                "minecolonies:blockhutbuilder",
                "Oak",
                "fundamentals/builder1.blueprint",
                [10, 64, -5],
                0,
                false
            )
            .is_err()
        );
    }

    #[test]
    fn refuses_unsafe_paths_and_corrupt_work_orders() {
        assert!(
            prepare(
                &colony(),
                "minecolonies:blockhutbuilder",
                "Oak",
                "../builder1.blueprint",
                [0, 64, 0],
                0,
                false
            )
            .is_err()
        );
        let mut colony = colony();
        colony.insert(
            "work".into(),
            Tag::Compound(
                [
                    ("newsystem".into(), Tag::Byte(1)),
                    ("workOrders".into(), Tag::List(vec![Tag::Int(1)])),
                ]
                .into(),
            ),
        );
        assert!(
            prepare(
                &colony,
                "minecolonies:blockhutbuilder",
                "Oak",
                "builder1.blueprint",
                [0, 64, 0],
                0,
                false
            )
            .is_err()
        );
    }

    #[test]
    fn refuses_a_second_townhall() {
        let original = prepare(
            &colony(),
            "minecolonies:blockhuttownhall",
            "Oak",
            "fundamentals/townhall1.blueprint",
            [1, 64, 1],
            0,
            false,
        )
        .unwrap();
        assert!(
            prepare(
                &original,
                "minecolonies:blockhuttownhall",
                "Oak",
                "fundamentals/townhall1.blueprint",
                [5, 64, 5],
                0,
                false
            )
            .is_err()
        );
    }
}
