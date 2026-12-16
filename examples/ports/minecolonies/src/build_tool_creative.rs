//! Register hut anchors after a creative Complete paste.
use minecolonies_colony::buildings::{Building, BuildingRegistry};
use mod_api::{Compound, ServerHost, Tag};
use structurize::build_tool::BuildToolPlacementMessage;
use structurize::structurize_blueprint::Blueprint;

#[derive(Debug)]
struct Hut {
    pos: [i32; 3],
    block: String,
}

fn huts(bp: &Blueprint, anchor: [i32; 3]) -> Result<Vec<Hut>, String> {
    let offset = bp.primary_offset();
    let registry = BuildingRegistry::minecolonies();
    let registered: std::collections::HashSet<String> = registry
        .types
        .values()
        .map(|kind| crate::registry::building_block_id(&kind.block))
        .collect();
    let mut result = Vec::new();
    for (x, y, z, state) in bp.iter_blocks() {
        if !registered.contains(&state.name) {
            continue;
        }
        let local = [
            i64::from(x) - i64::from(offset.x),
            i64::from(y) - i64::from(offset.y),
            i64::from(z) - i64::from(offset.z),
        ];
        let mut pos = [0; 3];
        for i in 0..3 {
            pos[i] = i32::try_from(i64::from(anchor[i]) + local[i])
                .map_err(|_| "hut position overflow")?;
        }
        result.push(Hut {
            pos,
            block: state.name.clone(),
        });
    }
    Ok(result)
}

fn position(pos: [i32; 3]) -> Tag {
    Tag::Compound(
        [
            ("x".into(), Tag::Int(pos[0])),
            ("y".into(), Tag::Int(pos[1])),
            ("z".into(), Tag::Int(pos[2])),
        ]
        .into(),
    )
}

/// Java's creative handler registers blocks only when the anchor building
/// existed when the handler was constructed.
fn register_existing_building_blocks(
    colony: &mut Compound, blueprint: &Blueprint, anchor: [i32; 3],
) -> Result<(), String> {
    if !blueprint.iter_blocks().any(|(_, _, _, state)| state.name == "minecraft:furnace") {
        return Ok(());
    }
    let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else { return Err("invalid building manager".into()) };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else { return Err("invalid building list".into()) };
    let mut matching = buildings.iter_mut().filter_map(|entry| match entry {
        Tag::Compound(building) if building.get(&"location".into()) == Some(&position(anchor)) => Some(building),
        _ => None,
    });
    let Some(building) = matching.next() else { return Ok(()) };
    if matching.next().is_some() { return Err("duplicate anchor building".into()); }
    let Some(Tag::String(kind)) = building.get(&"type".into()) else { return Err("invalid building type".into()) };
    let kind = kind.to_string_lossy();
    let mut modules = crate::building_modules::BuildingModules::load(&kind, anchor, building)?;
    let offset = blueprint.primary_offset();
    let mut changed = false;
    for (x, y, z, state) in blueprint.iter_blocks() {
        if state.name != "minecraft:furnace" { continue; }
        let mut world = [0; 3];
        for (index, local) in [i64::from(x) - i64::from(offset.x), i64::from(y) - i64::from(offset.y), i64::from(z) - i64::from(offset.z)].into_iter().enumerate() {
            world[index] = i32::try_from(i64::from(anchor[index]) + local).map_err(|_| "block position overflow")?;
        }
        changed |= modules.register_block(&state.name, world);
    }
    if changed { modules.save(building)?; }
    Ok(())
}

fn prepare(
    colony: &Compound,
    huts: &[Hut],
    pack: &str,
    path: &str,
    anchor: [i32; 3],
    mirrored: bool,
    rotation: i32,
) -> Result<Compound, String> {
    let registry = BuildingRegistry::minecolonies();
    let mut next = colony.clone();
    let Some(Tag::Compound(manager)) = next.get_mut(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else {
        return Err("invalid building list".into());
    };
    for entry in buildings.iter() {
        let Tag::Compound(entry) = entry else {
            return Err("invalid building record".into());
        };
        if !matches!(entry.get(&"location".into()), Some(Tag::Compound(_))) {
            return Err("invalid building location".into());
        }
    }
    let level = path
        .strip_suffix(".blueprint")
        .and_then(|s| s.chars().last())
        .and_then(|c| c.to_digit(10))
        .unwrap_or(1) as i32;
    for hut in huts {
        let kind = registry
            .types
            .values()
            .find(|b| crate::registry::building_block_id(&b.block) == hut.block)
            .ok_or("unknown creative hut")?;
        let location = position(hut.pos);
        let existing = buildings.iter_mut().find_map(|item| match item {
            Tag::Compound(entry) if entry.get(&"location".into()) == Some(&location) => Some(entry),
            _ => None,
        });
        if let Some(entry) = existing {
            if !matches!(entry.get(&"type".into()), Some(Tag::String(id)) if id.to_string().ok().as_deref() == Some(kind.id.as_str()))
            {
                return Err("existing building has a different type".into());
            }
            entry.insert("pack".into(), Tag::String(pack.into()));
            entry.insert("mirror".into(), Tag::Byte(i8::from(mirrored)));
            if hut.pos == anchor {
                entry.insert("path".into(), Tag::String(path.into()));
                entry.insert("schematicLevel".into(), Tag::Int(level));
                entry.insert("isBuilt".into(), Tag::Byte(1));
                entry.insert("rotation".into(), Tag::Int(rotation));
            } else {
                entry.insert("parentSchem".into(), position(anchor));
            }
        } else {
            let mut building = Building::new(
                &kind.id,
                hut.pos,
                pack,
                if hut.pos == anchor { path } else { "" },
            );
            building.mirrored = mirrored;
            if hut.pos == anchor {
                building.level = level;
                building.built = true;
                building.rotation = rotation;
            } else {
                building.parent = anchor;
            }
            let mut record = crate::build_tool_orders::as_compound(building.to_json())?;
            crate::building_modules::initialize(&kind.id, hut.pos, &mut record)?;
            buildings.push(Tag::Compound(record));
        }
    }
    Ok(next)
}

pub(crate) fn place(
    host: &mut dyn ServerHost,
    player: mod_api::PlayerRef,
    message: &BuildToolPlacementMessage,
    blueprint: Blueprint,
) -> Result<(), String> {
    let level = player
        .entity()
        .level(host)
        .ok_or("player level unavailable")?;
    let anchor = message.pos();
    let original = blueprint.primary_offset();
    let original_state = blueprint
        .block_at(
            u16::try_from(original.x).map_err(|_| "invalid blueprint anchor")?,
            u16::try_from(original.y).map_err(|_| "invalid blueprint anchor")?,
            u16::try_from(original.z).map_err(|_| "invalid blueprint anchor")?,
        )
        .ok_or("invalid blueprint anchor")?;
    let original_facing = original_state
        .properties
        .get("facing")
        .ok_or("hut has no facing")?;
    let mut transformed = blueprint.clone();
    transformed.set_rotation_mirror(message.orientation().ok_or("invalid orientation")?);
    let offset = transformed.primary_offset();
    let (sx, sy, sz) = transformed.size();
    if offset.x < 0
        || offset.y < 0
        || offset.z < 0
        || offset.x >= i32::from(sx)
        || offset.y >= i32::from(sy)
        || offset.z >= i32::from(sz)
    {
        return Err("invalid blueprint anchor".into());
    }
    let huts = huts(&transformed, anchor)?;
    if huts.is_empty() {
        return Err("blueprint contains no huts".into());
    }
    if !huts.iter().any(|hut| hut.pos == anchor) {
        return Err("primary anchor is not a hut".into());
    }
    let state = transformed
        .block_at(offset.x as u16, offset.y as u16, offset.z as u16)
        .ok_or("invalid transformed anchor")?;
    let facing = state.properties.get("facing").ok_or("hut has no facing")?;
    let rotation = crate::build_tool_placement::rotation_from_facing(original_facing, facing)
        .ok_or("invalid hut facing")?;
    let claim = crate::colony_manager::read_claim(
        host,
        [anchor[0].div_euclid(16), anchor[2].div_euclid(16)],
    )
    .map_err(|e| format!("read claim: {e:?}"))?
    .ok_or("target is not in a colony")?;
    for hut in &huts {
        if crate::colony_manager::read_claim(
            host,
            [hut.pos[0].div_euclid(16), hut.pos[2].div_euclid(16)],
        )
        .map_err(|e| format!("read claim: {e:?}"))?
            != Some(claim)
        {
            return Err("nested hut is outside the colony".into());
        }
    }
    let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let index = manager
        .colonies
        .iter()
        .position(|c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == claim))
        .ok_or("colony not found")?;
    let mirrored = message.orientation().ok_or("invalid orientation")?.mirrored;
    // TODO(Port) группа 5: the builder AI must dispatch its own successful
    // placement callbacks. This creative path approximates per-block success.
    register_existing_building_blocks(&mut manager.colonies[index], &transformed, anchor)?;
    manager.colonies[index] = prepare(
        &manager.colonies[index],
        &huts,
        &message.pack,
        &message.path,
        anchor,
        mirrored,
        rotation,
    )?;

    let new_level = message
        .path
        .strip_suffix(".blueprint")
        .and_then(|s| s.chars().last())
        .and_then(|c| c.to_digit(10))
        .unwrap_or(1) as i32;
    let pending = crate::building_claims::prepare_root_upgrade(
        host,
        level,
        claim,
        &manager.colonies[index],
        anchor,
        new_level,
    )?;
    if let Err(error) = pending
        .as_ref()
        .map(|p| p.record(&mut manager.colonies[index]))
        .transpose()
    {
        if let Some(pending) = pending {
            pending.cancel(host);
        }
        return Err(error);
    }
    let result = (|| -> Result<(), String> {
        structurize::build_tool::paste_complete(host, player, message, blueprint)?;
        for hut in &huts {
            let entity = host
                .block_entity(level, hut.pos)
                .ok_or("pasted hut has no block entity")?;
            let mut data: Compound = [
                ("colony".into(), Tag::Int(claim)),
                ("pack".into(), Tag::String(message.pack.as_str().into())),
                ("mirror".into(), Tag::Byte(i8::from(mirrored))),
            ]
            .into();
            if hut.pos == anchor {
                data.insert("path".into(), Tag::String(message.path.as_str().into()));
                let saved = entity.data(host).ok_or("pasted hut data unavailable")?;
                let mut schematic = match saved.get(&"blueprintDataProvider".into()) {
                    Some(Tag::Compound(value)) => value.clone(),
                    None => Compound::new(),
                    _ => return Err("invalid blueprint data provider".into()),
                };
                let offset = transformed.primary_offset();
                let (sx, sy, sz) = transformed.size();
                schematic.insert(
                    "schematicName".into(),
                    Tag::String(
                        message
                            .path
                            .strip_suffix(".blueprint")
                            .unwrap_or(&message.path)
                            .into(),
                    ),
                );
                schematic.insert("pack".into(), Tag::String(message.pack.as_str().into()));
                schematic.insert("path".into(), Tag::String(message.path.as_str().into()));
                schematic.insert(
                    "corner1".into(),
                    position([-offset.x, -offset.y, -offset.z]),
                );
                schematic.insert(
                    "corner2".into(),
                    position([
                        i32::from(sx) - offset.x - 1,
                        i32::from(sy) - offset.y - 1,
                        i32::from(sz) - offset.z - 1,
                    ]),
                );
                schematic
                    .entry("posTagMap".into())
                    .or_insert_with(|| Tag::List(Vec::new()));
                data.insert("blueprintDataProvider".into(), Tag::Compound(schematic));
            }
            crate::rack::merge_data(host, entity, data)
                .map_err(|e| format!("hut block entity: {e:?}"))?;
        }
        crate::colony_manager::write_level(host, manager)
            .map_err(|e| format!("save colony: {e:?}"))?;
        Ok(())
    })();
    if let Err(error) = result {
        if let Some(pending) = pending {
            pending.cancel(host);
        }
        return Err(error);
    }
    if let Some(pending) = pending {
        pending.enqueue(host)?;
    }
    // TODO(Library) build_tool_creative::place: notify external mods of EntityPlaceEvent.
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn creative_registers_furnace_for_existing_anchor_only() {
        use structurize::structurize_blueprint::{BlockState, Pos};
        let anchor = [10, 64, 10];
        let mut bp = Blueprint::new(2, 1, 1);
        bp.stored_primary_offset = Some(Pos::new(0, 0, 0));
        assert!(bp.set_block(0, 0, 0, BlockState::new("minecolonies:blockhutbaker")));
        assert!(bp.set_block(1, 0, 0, BlockState::new("minecraft:furnace")));
        let baker = Building::new("minecolonies:baker", anchor, "Oak", "baker1.blueprint");
        let record = crate::build_tool_orders::as_compound(baker.to_json()).unwrap();
        let mut colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound(record)])),
        ].into()))].into();
        register_existing_building_blocks(&mut colony, &bp, anchor).unwrap();
        let Tag::Compound(manager) = colony.get(&"buildingManager".into()).unwrap() else { panic!() };
        let Tag::List(buildings) = manager.get(&"buildings".into()).unwrap() else { panic!() };
        let Tag::Compound(building) = &buildings[0] else { panic!() };
        let Tag::Compound(modules) = building.get(&"building_modules".into()).unwrap() else { panic!() };
        let Tag::Compound(furnace) = modules.get(&"furnace".into()).unwrap() else { panic!() };
        let Tag::List(list) = furnace.get(&"furnaces".into()).unwrap() else { panic!() };
        assert_eq!(list.len(), 1);
        let Tag::Compound(entry) = &list[0] else { panic!() };
        let Tag::Compound(pos) = entry.get(&"pos".into()).unwrap() else { panic!() };
        assert_eq!(pos.get(&"X".into()), Some(&Tag::Int(11)));
        assert_eq!(pos.get(&"Y".into()), Some(&Tag::Int(64)));
    }

    #[test]
    fn excludes_non_building_hut_blocks_from_registration() {
        use structurize::structurize_blueprint::{BlockState, Pos};
        let mut bp = Blueprint::new(2, 1, 1);
        bp.stored_primary_offset = Some(Pos::new(0, 0, 0));
        assert!(bp.set_block(0, 0, 0, BlockState::new("minecolonies:blockhutbuilder")));
        assert!(bp.set_block(1, 0, 0, BlockState::new("minecolonies:blockhutfield")));
        let found = huts(&bp, [12, 64, 8]).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].pos, [12, 64, 8]);
    }
    #[test]
    fn creative_registers_parent_and_nested_huts_without_losing_unknown_data() {
        let colony: Compound = [(
            "buildingManager".into(),
            Tag::Compound(
                [
                    ("buildings".into(), Tag::List(vec![])),
                    ("foreign".into(), Tag::Int(9)),
                ]
                .into(),
            ),
        )]
        .into();
        let huts = [
            Hut {
                pos: [5, 64, 5],
                block: "minecolonies:blockhutbuilder".into(),
            },
            Hut {
                pos: [8, 64, 5],
                block: "minecolonies:blockhutbaker".into(),
            },
        ];
        let out = prepare(
            &colony,
            &huts,
            "Oak",
            "builder3.blueprint",
            [5, 64, 5],
            true,
            2,
        )
        .unwrap();
        let Some(Tag::Compound(mgr)) = out.get(&"buildingManager".into()) else {
            panic!()
        };
        assert_eq!(mgr.get(&"foreign".into()), Some(&Tag::Int(9)));
        let Some(Tag::List(list)) = mgr.get(&"buildings".into()) else {
            panic!()
        };
        assert_eq!(list.len(), 2);
        let Tag::Compound(first) = &list[0] else {
            panic!()
        };
        assert_eq!(first.get(&"schematicLevel".into()), Some(&Tag::Int(3)));
        assert_eq!(first.get(&"rotation".into()), Some(&Tag::Int(2)));
        let Tag::Compound(second) = &list[1] else {
            panic!()
        };
        assert_eq!(
            second.get(&"parentSchem".into()),
            Some(&position([5, 64, 5]))
        );
    }

    #[test]
    fn creative_upgrade_claims_use_the_new_level() {
        let colony: Compound = [
            ("center".into(), position([5, 64, 5])),
            (
                "buildingManager".into(),
                Tag::Compound([("buildings".into(), Tag::List(vec![]))].into()),
            ),
        ]
        .into();
        let huts = [Hut {
            pos: [5, 64, 5],
            block: "minecolonies:blockhutbuilder".into(),
        }];
        let updated = prepare(
            &colony,
            &huts,
            "Oak",
            "builder4.blueprint",
            [5, 64, 5],
            false,
            0,
        )
        .unwrap();
        let claims = crate::hut_removal::claim_removals(&updated, &[[5, 64, 5]]).unwrap();
        assert_eq!(claims.len(), 25);
        assert!(claims.contains(&([5, 64, 5], [2, 2])));
    }
}
