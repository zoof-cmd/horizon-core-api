//! Convert the work-order model to the NBT keys and tag types used by Java.
use minecolonies_colony::workorders::WorkOrder;
use mod_api::{Compound, Tag};

/// Decode Java work-order NBT. Unknown tags remain in the original compound;
/// callers must merge a rewritten order into it rather than replace it.
pub(crate) fn read(
    nbt: &Compound,
    citizen_workplace: &dyn Fn(i32) -> Option<[i32; 3]>,
) -> Result<WorkOrder, String> {
    fn value(key: &str, tag: &Tag) -> Result<serde_json::Value, String> {
        if matches!(key, "isMirrored" | "cleared" | "requested") {
            return match tag {
                Tag::Byte(n) => Ok(serde_json::Value::Bool(*n != 0)),
                _ => Err(format!("invalid boolean tag {key}")),
            };
        }
        match tag {
            Tag::Byte(n) => Ok((*n).into()),
            Tag::Short(n) => Ok((*n).into()),
            Tag::Int(n) => Ok((*n).into()),
            Tag::Long(n) => Ok((*n).into()),
            Tag::String(s) => Ok(s.to_string().map_err(|_| "invalid string")?.into()),
            Tag::Compound(c) => {
                let mut map = serde_json::Map::new();
                for (k, v) in c {
                    let k = k.to_string().map_err(|_| "invalid key")?;
                    map.insert(k.clone(), value(&k, v)?);
                }
                Ok(serde_json::Value::Object(map))
            }
            _ => Err(format!("unsupported NBT tag {key}")),
        }
    }
    // Limit conversion to Java's known fields so foreign extension tags survive.
    let mut map = serde_json::Map::new();
    for key in [
        "type",
        "id",
        "priority",
        "claimedBy",
        "claimedByBuilding",
        "structurePack",
        "structurePath",
        "translationKey",
        "workOrderType",
        "location",
        "rotation",
        "isMirrored",
        "currentLevel",
        "targetLevel",
        "amountOfResources",
        "iterator",
        "cleared",
        "requested",
        "stage",
        "bb",
        "customName",
        "customParentName",
        "parentTranslationKey",
        "pos",
    ] {
        if let Some(tag) = nbt.get(&key.into()) {
            map.insert(key.to_owned(), value(key, tag)?);
        }
    }
    WorkOrder::from_json(&serde_json::Value::Object(map), citizen_workplace)
        .ok_or_else(|| "invalid work order type or mode".into())
}

pub(crate) fn write(order: &WorkOrder) -> Result<Compound, String> {
    crate::build_tool_orders::as_compound(order.to_json())
}

fn load_blueprint_with<T, E: std::fmt::Display>(
    nbt: &mut Compound,
    load: impl FnMut(&str, &str) -> Result<T, E>,
) -> Result<T, String> {
    let mut order = read(nbt, &|_| None)?;
    let blueprint = order.load_blueprint_with(load).map_err(|error| error.to_string())?;
    nbt.insert("structurePack".into(), Tag::String(order.pack.as_str().into()));
    Ok(blueprint)
}

/// Load a saved miner order from the active colony and persist a successful
/// fallback pack without replacing any other saved order fields.
/// The miner AI must call this at the Java blueprint-loading transition.
pub(crate) fn load_miner_blueprint(
    host: &mut dyn mod_api::ServerHost,
    colony_id: i32,
    order_id: i32,
) -> Result<structurize::structurize_blueprint::Blueprint, String> {
    if colony_id <= 0 || order_id <= 0 {
        return Err("invalid colony or order id".into());
    }
    let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let mut matches = manager.colonies.iter_mut().filter(|colony| {
        matches!(colony.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id)
    });
    let colony = matches.next().ok_or("colony missing")?;
    if matches.next().is_some() { return Err("duplicate colony id".into()); }
    let Some(Tag::Compound(work)) = colony.get_mut(&"work".into()) else {
        return Err("invalid work manager".into());
    };
    let Some(Tag::List(orders)) = work.get_mut(&"workOrders".into()) else {
        return Err("invalid work orders".into());
    };
    let mut selected = None;
    for (index, entry) in orders.iter().enumerate() {
        let Tag::Compound(order) = entry else { return Err("invalid work order".into()) };
        if matches!(order.get(&"id".into()), Some(Tag::Int(id)) if *id == order_id)
            && selected.replace(index).is_some()
        {
            return Err("duplicate work order id".into());
        }
    }
    let Tag::Compound(order) = &mut orders[selected.ok_or("work order missing")?] else {
        unreachable!()
    };
    if !matches!(order.get(&"type".into()), Some(Tag::String(kind)) if kind.to_string_lossy() == "miner") {
        return Err("work order is not a miner order".into());
    }
    let before = order.get(&"structurePack".into()).cloned();
    let blueprint = load_blueprint_with(order, |pack, path| {
        structurize::build_tool::load_blueprint(host, pack, path)
    })?;
    if order.get(&"structurePack".into()) != before.as_ref() {
        crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))?;
    }
    Ok(blueprint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_colony::buildings::{Building, BuildingManager};
    use minecolonies_colony::workorders::WorkOrderType;
    use mod_api::Tag;

    #[test]
    fn miner_loading_persists_fallback_only_after_success_and_preserves_extensions() {
        let miner = WorkOrder::miner("Custom", "miner/shaft.blueprint", "shaft", 0,
            [1, 32, 2], false, [1, 64, 2]);
        let mut nbt = write(&miner).unwrap();
        nbt.insert("extension".into(), Tag::Long(123));
        let original = nbt.clone();
        assert!(load_blueprint_with::<(), _>(&mut nbt, |_, _| Err("missing")).is_err());
        assert_eq!(nbt, original);
        assert_eq!(load_blueprint_with(&mut nbt, |pack, _| {
            if pack == "Minecolonies Original" { Ok(42) } else { Err("missing") }
        }), Ok(42));
        assert_eq!(nbt.get(&"structurePack".into()), Some(&Tag::String("Minecolonies Original".into())));
        assert_eq!(nbt.get(&"extension".into()), Some(&Tag::Long(123)));
    }

    #[test]
    fn java_building_order_modes_keep_int_and_byte_tag_types() {
        let mut building = Building::new(
            "minecolonies:builder",
            [2, 64, 3],
            "Oak",
            "builder2.blueprint",
        );
        building.level = 2;
        building.mirrored = true;
        let mut manager = BuildingManager::default();
        manager.buildings.insert(building.pos, building.clone());
        for (mode, ordinal, target) in [
            (WorkOrderType::Build, 0, 1),
            (WorkOrderType::Upgrade, 1, 3),
            (WorkOrderType::Repair, 2, 2),
            (WorkOrderType::Remove, 3, 0),
        ] {
            let data = write(&WorkOrder::for_building(mode, &building, &manager)).unwrap();
            assert_eq!(
                data.get(&"type".into()),
                Some(&Tag::String("building".into()))
            );
            assert_eq!(data.get(&"workOrderType".into()), Some(&Tag::Int(ordinal)));
            assert_eq!(data.get(&"currentLevel".into()), Some(&Tag::Int(2)));
            assert_eq!(data.get(&"targetLevel".into()), Some(&Tag::Int(target)));
            assert_eq!(data.get(&"isMirrored".into()), Some(&Tag::Byte(1)));
            assert!(matches!(
                data.get(&"location".into()),
                Some(Tag::Compound(_))
            ));
        }
    }

    #[test]
    fn java_decoration_field_and_miner_mapping_names_and_payloads() {
        let pos = [1, 64, 2];
        let orders = [
            (
                WorkOrder::decoration(
                    WorkOrderType::Build,
                    "Oak",
                    "decor1.blueprint",
                    "decor",
                    pos,
                    0,
                    false,
                    0,
                ),
                "decoration",
            ),
            (
                WorkOrder::plantation_field(
                    WorkOrderType::Build,
                    "Oak",
                    "field1.blueprint",
                    "field",
                    pos,
                    0,
                    false,
                    0,
                ),
                "plantation_field",
            ),
            (
                WorkOrder::miner(
                    "Oak",
                    "mine1.blueprint",
                    "mine",
                    0,
                    pos,
                    false,
                    [10, 64, 10],
                ),
                "miner",
            ),
        ];
        for (order, name) in orders {
            let data = write(&order).unwrap();
            let decoded = read(&data, &|_| None).unwrap();
            assert_eq!(write(&decoded).unwrap(), data);
            assert_eq!(data.get(&"type".into()), Some(&Tag::String(name.into())));
            assert_eq!(data.get(&"currentLevel".into()), Some(&Tag::Int(0)));
            assert_eq!(data.get(&"targetLevel".into()), Some(&Tag::Int(1)));
            assert_eq!(data.get(&"cleared".into()), Some(&Tag::Byte(0)));
            if name == "miner" {
                assert!(matches!(data.get(&"pos".into()), Some(Tag::Compound(_))));
            }
        }
    }

    #[test]
    fn all_building_modes_roundtrip_and_old_claim_is_resolved() {
        let building = Building::new(
            "minecolonies:builder",
            [2, 64, 3],
            "Oak",
            "builder1.blueprint",
        );
        let mut manager = BuildingManager::default();
        manager.buildings.insert(building.pos, building.clone());
        for mode in [
            WorkOrderType::Build,
            WorkOrderType::Upgrade,
            WorkOrderType::Repair,
            WorkOrderType::Remove,
        ] {
            let mut order = WorkOrder::for_building(mode, &building, &manager);
            order.id = 12;
            order.priority = -4;
            order.claimed_by = [3, 64, 5];
            let tag = write(&order).unwrap();
            assert_eq!(write(&read(&tag, &|_| None).unwrap()).unwrap(), tag);
            let mut legacy = tag.clone();
            legacy.remove(&"claimedByBuilding".into());
            legacy.insert("claimedBy".into(), Tag::Int(17));
            let loaded = read(&legacy, &|id| (id == 17).then_some([3, 64, 5])).unwrap();
            assert_eq!(loaded.claimed_by, [3, 64, 5]);
        }
    }
}
