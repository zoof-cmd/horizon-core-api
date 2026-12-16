//! `AbstractColonyBlock.setPlacedBy`: register a hut placed as a block item.
use minecolonies_colony::buildings::{Building, BuildingRegistry};
use mod_api::{Compound, HostTransaction, ServerHost, Tag};

fn add(
    colony: &mut Compound,
    block: &str,
    pos: [i32; 3],
    pack: &str,
    path: &str,
) -> Result<bool, String> {
    let registry = BuildingRegistry::minecolonies();
    let kind = registry
        .types
        .values()
        .find(|kind| crate::registry::building_block_id(&kind.block) == block)
        .ok_or("unknown hut")?;
    let location = Tag::Compound(
        [
            ("x".into(), Tag::Int(pos[0])),
            ("y".into(), Tag::Int(pos[1])),
            ("z".into(), Tag::Int(pos[2])),
        ]
        .into(),
    );
    let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else {
        return Err("invalid building list".into());
    };
    for entry in buildings.iter() {
        let Tag::Compound(entry) = entry else {
            return Err("invalid building record".into());
        };
        let Some(existing) = entry.get(&"location".into()) else {
            return Err("invalid building position".into());
        };
        if existing == &location {
            return Ok(false);
        }
    }
    let building = Building::new(&kind.id, pos, pack, path);
    let mut record = crate::build_tool_orders::as_compound(building.to_json())?;
    crate::building_modules::initialize(&kind.id, pos, &mut record)?;
    buildings.push(Tag::Compound(record));
    Ok(true)
}

struct HutItem;

#[mod_api::horizon_part]
impl mod_api::ItemPart for HutItem {
    fn on_block_placed_by(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::OnBlockPlacedByEvent<'_>,
    ) {
        if let Err(error) = placed(host, event) {
            let _ = host.messages().console_log(
                "minecolonies",
                mod_api::ConsoleLevel::Warn,
                &format!("hut placement registration: {error}"),
            );
        }
    }
}

fn placed(
    host: &mut dyn ServerHost,
    event: &mod_api::OnBlockPlacedByEvent<'_>,
) -> Result<(), String> {
    let pos = event.pos;
    let Some(claim) =
        crate::colony_manager::read_claim(host, [pos[0].div_euclid(16), pos[2].div_euclid(16)])
            .map_err(|e| format!("claim: {e:?}"))?
    else {
        return Ok(());
    };
    let level_name = host.dimension().to_owned();
    let level = host.level(&level_name).ok_or("level unavailable")?;
    let entity = host
        .block_entity(level, pos)
        .ok_or("hut block entity unavailable")?;
    let saved = entity.data(host).ok_or("hut data unavailable")?;
    let text = |key: &str| match saved.get(&key.into()) {
        Some(Tag::String(value)) => value.to_string().map_err(|_| "invalid hut data"),
        None => Ok(String::new()),
        _ => Err("invalid hut data"),
    };
    let pack = text("pack")?;
    let path = text("path")?;
    let state = host
        .block_state_string(event.state)
        .ok_or("hut state unavailable")?;
    let block = state.split('[').next().unwrap_or("");
    let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let colony = manager
        .colonies
        .iter_mut()
        .find(|colony| matches!(colony.get(&"id".into()), Some(Tag::Int(id)) if *id == claim))
        .ok_or("colony unavailable")?;
    if !add(colony, block, pos, &pack, &path)? {
        return Ok(());
    }
    host.transaction(|host, _| -> Result<(), String> {
        crate::rack::merge_data(host, entity, [("colony".into(), Tag::Int(claim))].into())
            .map_err(|e| format!("hut data: {e:?}"))?;
        crate::colony_manager::update_building_claim(
            host,
            [pos[0].div_euclid(16), pos[2].div_euclid(16)],
            claim,
            pos,
            true,
        ).map_err(|e| format!("building claim: {e:?}"))?;
        crate::colony_manager::write_level(host, manager).map_err(|e| format!("colony: {e:?}"))
    })
}

pub(crate) fn register(r: &mut dyn mod_api::Registrar) {
    for kind in BuildingRegistry::minecolonies().types.values() {
        let id = crate::registry::building_block_id(&kind.block);
        if !crate::registry::has_block_item(&id) {
            continue;
        }
        let key = r.item_key(&id);
        r.item_part(key, HutItem);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn medium_quarry_resolves_java_name_and_entry() {
        let registry = BuildingRegistry::minecolonies();
        let definition = registry.types.get("minecolonies:mediumquarry").unwrap();
        assert_eq!(crate::registry::building_block_id(&definition.block), "minecolonies:mediumquarry");
        assert!(crate::registry::has_block_item("minecolonies:mediumquarry"));
    }
    #[test]
    fn simple_quarry_resolves_java_name_and_entry() {
        let registry = BuildingRegistry::minecolonies();
        let definition = registry.types.get("minecolonies:simplequarry").unwrap();
        assert_eq!(crate::registry::building_block_id(&definition.block), "minecolonies:simplequarry");
        assert!(crate::registry::has_block_item("minecolonies:simplequarry"));
    }
    #[test]
    fn only_declared_block_items_can_get_placement_parts() {
        assert!(crate::registry::has_block_item(
            "minecolonies:blockhutbuilder"
        ));
        for field in ["blockHutHome", "blockSimpleQuarry", "blockMediumQuarry"] {
            assert!(crate::registry::has_block_item(
                &crate::registry::building_block_id(field)
            ));
        }
    }
    #[test]
    fn item_placement_registers_once_without_creating_an_order() {
        let mut colony: Compound = [(
            "buildingManager".into(),
            Tag::Compound(
                [
                    ("buildings".into(), Tag::List(vec![])),
                    ("foreign".into(), Tag::Int(42)),
                ]
                .into(),
            ),
        )]
        .into();
        assert!(
            add(
                &mut colony,
                "minecolonies:blockhutbuilder",
                [1, 64, 2],
                "Oak",
                ""
            )
            .unwrap()
        );
        assert!(
            !add(
                &mut colony,
                "minecolonies:blockhutbuilder",
                [1, 64, 2],
                "Oak",
                ""
            )
            .unwrap()
        );
        assert!(!colony.contains_key(&"work".into()));
        let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else {
            panic!()
        };
        assert_eq!(manager.get(&"foreign".into()), Some(&Tag::Int(42)));
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
            panic!()
        };
        assert_eq!(buildings.len(), 1);
    }
    #[test]
    fn warehouse_placement_creates_registered_server_module_defaults() {
        let mut colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![])),
        ].into()))].into();
        assert!(add(&mut colony, "minecolonies:blockhutwarehouse", [1, 64, 2], "Oak", "").unwrap());
        let Tag::Compound(manager) = colony.get(&"buildingManager".into()).unwrap() else { panic!() };
        let Tag::List(buildings) = manager.get(&"buildings".into()).unwrap() else { panic!() };
        let Tag::Compound(building) = &buildings[0] else { panic!() };
        let Tag::Compound(modules) = building.get(&"building_modules".into()).unwrap() else { panic!() };
        let Tag::Compound(warehouse) = modules.get(&"warehouse_options".into()).unwrap() else { panic!() };
        assert_eq!(warehouse.get(&"tagStorage".into()), Some(&Tag::Int(0)));
    }
}
