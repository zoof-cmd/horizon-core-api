//! Convert the work-order model to the NBT keys and tag types used by Java.
use minecolonies_colony::workorders::WorkOrder;
use mod_api::Compound;

pub(crate) fn write(order: &WorkOrder) -> Result<Compound, String> {
    crate::build_tool_orders::as_compound(order.to_json())
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_colony::buildings::{Building, BuildingManager};
    use minecolonies_colony::workorders::WorkOrderType;
    use mod_api::Tag;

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
            assert_eq!(data.get(&"type".into()), Some(&Tag::String(name.into())));
            assert_eq!(data.get(&"currentLevel".into()), Some(&Tag::Int(0)));
            assert_eq!(data.get(&"targetLevel".into()), Some(&Tag::Int(1)));
            assert_eq!(data.get(&"cleared".into()), Some(&Tag::Byte(0)));
            if name == "miner" {
                assert!(matches!(data.get(&"pos".into()), Some(Tag::Compound(_))));
            }
        }
    }
}
