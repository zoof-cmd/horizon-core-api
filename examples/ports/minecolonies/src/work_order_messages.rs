//! Java WorkOrderChangeMessage: server-authoritative order changes.
use mod_api::{Compound, PayloadCodec, PayloadId, Registrar, Tag};

#[derive(PayloadCodec)]
struct WorkOrderChange {
    dimension: String,
    colony_id: i32,
    order_id: i32,
    priority: i32,
    remove: bool,
}

fn change(colony: &mut Compound, id: i32, priority: i32, remove: bool) -> Result<bool, String> {
    let Some(Tag::Compound(work)) = colony.get_mut(&"work".into()) else {
        return Err("invalid work manager".into());
    };
    let Some(Tag::List(orders)) = work.get_mut(&"workOrders".into()) else {
        return Err("invalid work orders".into());
    };
    let mut found = None;
    for (index, order) in orders.iter().enumerate() {
        let Tag::Compound(order) = order else {
            return Err("invalid work order".into());
        };
        let Some(Tag::Int(order_id)) = order.get(&"id".into()) else {
            return Err("invalid work order id".into());
        };
        if *order_id == id {
            if found.is_some() {
                return Err("duplicate work order id".into());
            }
            found = Some(index);
        }
    }
    let Some(index) = found else {
        return Ok(false);
    };
    let Tag::Compound(order) = &mut orders[index] else {
        unreachable!()
    };
    if remove {
        // Java notifies an assigned builder and calls onRemoved. Until those
        // hooks are available, never silently orphan an active builder.
        let Some(Tag::Compound(claimed)) = order.get(&"claimedByBuilding".into()) else {
            return Err("invalid claimed builder".into());
        };
        for key in ["x", "y", "z"] {
            if !matches!(claimed.get(&key.into()), Some(Tag::Int(0))) {
                return Err("cannot cancel a claimed order yet".into());
            }
        }
        orders.remove(index);
    } else {
        order.insert("priority".into(), Tag::Int(priority));
    }
    Ok(true)
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut reg = payloads.registrar("1").optional();
    reg.play_to_server_typed::<WorkOrderChange>(
        PayloadId("minecolonies:work_order_change".into()),
        |message, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            if message.dimension != host.dimension()
                || player.dimension(host).map(|v| v.to_string()).as_deref()
                    != Some(message.dimension.as_str())
            {
                return Ok(());
            }
            let mut manager =
                crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
            let Some(colony) = manager.colonies.iter_mut().find(
                |c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == message.colony_id),
            ) else {
                return Ok(());
            };
            let perms =
                crate::permissions::read(colony).map_err(|_| "invalid colony permissions")?;
            if !crate::permissions::allowed(
                &perms,
                player.uuid(),
                minecolonies_colony::permissions::Action::ManageHuts,
                false,
            ) {
                return Ok(());
            }
            if change(colony, message.order_id, message.priority, message.remove)? {
                crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))?;
            }
            Ok(())
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    fn colony(claim_x: i32) -> Compound {
        [(
            "work".into(),
            Tag::Compound(
                [
                    ("newsystem".into(), Tag::Byte(1)),
                    (
                        "workOrders".into(),
                        Tag::List(vec![Tag::Compound(
                            [
                                ("id".into(), Tag::Int(7)),
                                ("priority".into(), Tag::Int(2)),
                                ("foreign".into(), Tag::Int(99)),
                                (
                                    "claimedByBuilding".into(),
                                    Tag::Compound(
                                        [
                                            ("x".into(), Tag::Int(claim_x)),
                                            ("y".into(), Tag::Int(0)),
                                            ("z".into(), Tag::Int(0)),
                                        ]
                                        .into(),
                                    ),
                                ),
                            ]
                            .into(),
                        )]),
                    ),
                ]
                .into(),
            ),
        )]
        .into()
    }
    #[test]
    fn updates_priority_preserving_other_nbt_and_refuses_claimed_removal() {
        let mut value = colony(1);
        assert!(change(&mut value, 7, -4, false).unwrap());
        let saved = value.clone();
        assert!(change(&mut value, 7, 0, true).is_err());
        assert_eq!(value, saved);
        let Some(Tag::Compound(work)) = value.get(&"work".into()) else {
            panic!()
        };
        let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else {
            panic!()
        };
        let Tag::Compound(order) = &orders[0] else {
            panic!()
        };
        assert_eq!(order.get(&"priority".into()), Some(&Tag::Int(-4)));
        assert_eq!(order.get(&"foreign".into()), Some(&Tag::Int(99)));
    }
    #[test]
    fn removes_only_the_requested_unclaimed_order() {
        let mut value = colony(0);
        assert!(!change(&mut value, 8, 0, true).unwrap());
        assert!(change(&mut value, 7, 0, true).unwrap());
        assert!(!change(&mut value, 7, 0, true).unwrap());
    }
    #[test]
    fn packet_matches_java_field_order() {
        let msg = WorkOrderChange {
            dimension: "minecraft:overworld".into(),
            colony_id: 2,
            order_id: 7,
            priority: -4,
            remove: true,
        };
        let bytes = mod_api::encode_payload(&msg, 256).unwrap();
        let mut expected = vec![19];
        expected.extend_from_slice(b"minecraft:overworld");
        expected.extend_from_slice(&2_i32.to_be_bytes());
        expected.extend_from_slice(&7_i32.to_be_bytes());
        expected.extend_from_slice(&(-4_i32).to_be_bytes());
        expected.push(1);
        assert_eq!(bytes, expected);
    }
}
