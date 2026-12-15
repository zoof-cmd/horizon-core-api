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

/// Java `BuildingUtils.getRotationFromBlueprint`: compare anchor facing in
/// the original blueprint with the placed hut, falling back from level 0 to 1.
pub(crate) fn rotation_from_world(host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef, at: [i32; 3]) -> i32 {
    if !level.is_loaded(host, at) { return -1; }
    let Some(entity) = host.block_entity(level, at) else { return -1 };
    let Some(data) = entity.data(host) else { return -1 };
    let Ok(pack) = text(&data, "pack") else { return -1 };
    let Ok(path) = text(&data, "path") else { return -1 };
    let blueprint = structurize::build_tool::load_blueprint(host, &pack, &path)
        .or_else(|error| {
            if path.ends_with("0.blueprint") {
                structurize::build_tool::load_blueprint(host, &pack, &path.replace("0.blueprint", "1.blueprint"))
            } else { Err(error) }
        });
    let Ok(blueprint) = blueprint else { return -1 };
    let anchor = blueprint.primary_offset();
    let Ok(x) = u16::try_from(anchor.x) else { return -1 };
    let Ok(y) = u16::try_from(anchor.y) else { return -1 };
    let Ok(z) = u16::try_from(anchor.z) else { return -1 };
    let Some(original) = blueprint.block_at(x, y, z).and_then(|state| state.properties.get("facing")) else { return -1 };
    let Some(state) = level.block_state(host, at).and_then(|state| host.block_state_string(state)) else { return -1 };
    let Some(properties) = state.split_once('[').map(|(_, properties)| properties.trim_end_matches(']')) else { return -1 };
    let Some(facing) = properties.split(',').filter_map(|property| property.split_once('='))
        .find_map(|(key, value)| (key == "facing").then_some(value)) else { return -1 };
    // TODO(Library): the SDK does not expose Java's AbstractBlockHut or
    // DirectionalBlock class identity; this checks horizontal facing instead.
    crate::build_tool_placement::rotation_from_facing(original, facing).unwrap_or(-1)
}

fn cache_building_rotation(
    colony: &mut Compound,
    at: [i32; 3],
    calculate: impl FnOnce() -> i32,
) -> Result<i32, String> {
    let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else { return Err("invalid building manager".into()) };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else { return Err("invalid buildings".into()) };
    let mut found = buildings.iter_mut().filter_map(|entry| match entry {
        Tag::Compound(building) if building.get(&"location".into()).and_then(pos) == Some(at) => Some(building),
        _ => None,
    });
    let building = found.next().ok_or("building missing")?;
    if found.next().is_some() { return Err("duplicate building".into()); }
    let rotation = match building.get(&"rotation".into()) {
        Some(Tag::Int(value)) => *value,
        None => -1,
        _ => return Err("invalid rotation".into()),
    };
    if rotation != -1 { return Ok(rotation); }
    let rotation = calculate();
    building.insert("rotation".into(), Tag::Int(rotation));
    Ok(rotation)
}

fn research_warning(error: &str) -> Option<&'static str> {
    match error {
        "building requires research unlock" => Some("com.minecolonies.coremod.research.havetounlock"),
        "building upgrade requires research" => Some("com.minecolonies.coremod.research.unlocktoupgrade"),
        _ => None,
    }
}

fn order_message_recipient(
    permissions: &minecolonies_colony::permissions::Permissions,
    uuid: u128,
    colony_id: i32,
    chunk_owner: Option<i32>,
) -> bool {
    chunk_owner == Some(colony_id)
        && crate::permissions::allowed(
            permissions, uuid, minecolonies_colony::permissions::Action::ReceiveMessages, false,
        )
}

/// Notify the locally present, permitted subset of Java's close subscribers.
/// TODO(Port): replace the current-claim approximation with the package
/// manager's actual subscriber set, including explicitly subscribed players.
pub(crate) fn notify_order_created(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    colony_id: i32,
    at: [i32; 3],
) -> Result<(), String> {
    let manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let colony = manager.colonies.iter().find(|colony|
        matches!(colony.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id))
        .ok_or("colony missing")?;
    let permissions = crate::permissions::read(colony).map_err(|_| "invalid permissions")?;
    let colony_name = text(colony, "name")?;
    let Some(Tag::Compound(work)) = colony.get(&"work".into()) else { return Err("invalid work manager".into()) };
    let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else { return Err("invalid work orders".into()) };
    let order = orders.iter().find_map(|entry| match entry {
        Tag::Compound(order) if order.get(&"location".into()).and_then(pos) == Some(at)
            && matches!(order.get(&"type".into()), Some(Tag::String(kind)) if kind.to_string_lossy() == "building") => Some(order),
        _ => None,
    }).ok_or("building work order missing")?;
    let order = crate::work_order_nbt::read(order, &|_| None)?;
    let WorkOrderKind::Building { custom_name, custom_parent_name, parent_translation_key } = &order.kind else {
        return Err("invalid building work order".into());
    };
    let display = || {
        let building = if custom_name.is_empty() {
            mod_api::Text::translate(&order.translation_key, vec![])
        } else {
            mod_api::Text::literal(custom_name)
        };
        if parent_translation_key.is_empty() { building } else {
            let parent = if custom_parent_name.is_empty() {
                mod_api::Text::translate(parent_translation_key, vec![])
            } else {
                mod_api::Text::literal(custom_parent_name)
            };
            mod_api::Text::translate("%s / %s", vec![parent, building])
        }
    };
    let players = level.online_players(host).ok_or("online players unavailable")?;
    for player in players {
        let Some(position) = player.entity().position(host) else { continue };
        if position.iter().any(|n| !n.is_finite() || *n < f64::from(i32::MIN) || *n > f64::from(i32::MAX)) {
            continue;
        }
        let chunk = [(position[0].floor() as i32).div_euclid(16), (position[2].floor() as i32).div_euclid(16)];
        let owner = crate::colony_manager::read_claim(host, chunk).map_err(|e| format!("{e:?}"))?;
        if order_message_recipient(&permissions, player.uuid(), colony_id, owner) {
            let _ = player.tell(host, mod_api::Text::translate("com.minecolonies.coremod.workorderadded", vec![
                display(), mod_api::Text::literal(&colony_name),
                mod_api::Text::literal(at[0].to_string()), mod_api::Text::literal(at[1].to_string()),
                mod_api::Text::literal(at[2].to_string()),
            ]));
        }
    }
    Ok(())
}

fn upgrade_research_allowed(
    global: &minecolonies_research::GlobalResearchTree,
    colony: &Compound,
    building_type: &str,
    level: i32,
) -> Result<(), String> {
    // BuildingBarracksTower overrides requestUpgrade without the base research check.
    if building_type == "minecolonies:barrackstower" {
        return Ok(());
    }
    let definition = BuildingRegistry::minecolonies().get(building_type).ok_or("unknown building")?;
    let block = crate::registry::building_block_id(&definition.block);
    let (namespace, path) = block.split_once(':').ok_or("invalid building block")?;
    let effect = format!("{namespace}:effects/{path}");
    if !global.has_effect(&effect) {
        return Ok(());
    }
    let empty = Compound::new();
    let saved = match colony.get(&"research".into()) {
        Some(Tag::Compound(saved)) => saved,
        None => &empty,
        _ => return Err("invalid colony research".into()),
    };
    let research = crate::research_nbt::load_tree(global, saved)?;
    let strength = research.effects.strength(&effect);
    if strength < 1.0 {
        return Err("building requires research unlock".into());
    }
    if strength <= f64::from(level) {
        return Err("building upgrade requires research".into());
    }
    Ok(())
}

fn upgrade_mode(level: i32, max: i32, parent: Option<(i32, i32)>) -> Option<WorkOrderType> {
    if level == 0 && parent.is_none_or(|(parent_level, _)| parent_level > 0) {
        Some(WorkOrderType::Build)
    } else if level < max && parent.is_none_or(|(parent_level, parent_max)| {
        level < parent_level || parent_level >= parent_max
    }) {
        Some(WorkOrderType::Upgrade)
    } else {
        None
    }
}

/// Cancel an unclaimed pending building order before considering a new request.
/// Claimed orders need the builder/request-manager cancellation hooks from group 5.
fn cancel_pending(
    colony: &Compound,
    at: [i32; 3],
) -> Result<Option<(Compound, Option<([i32; 3], [i32; 3])>)>, String> {
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
        return Err("invalid buildings".into());
    };
    let mut matches = buildings.iter().filter_map(|entry| match entry {
        Tag::Compound(b) if b.get(&"location".into()).and_then(pos) == Some(at) => Some(b),
        _ => None,
    });
    let building = matches.next().ok_or("building missing")?;
    if matches.next().is_some() {
        return Err("duplicate building".into());
    }
    let corners = building
        .get(&"corner1".into())
        .and_then(pos)
        .zip(building.get(&"corner2".into()).and_then(pos))
        .filter(|(a, b)| crate::construction_tape::known_corners(*a, *b));
    let Some(work) = colony.get(&"work".into()) else {
        return Ok(None);
    };
    let Tag::Compound(work) = work else {
        return Err("invalid work manager".into());
    };
    let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else {
        return Err("invalid work orders".into());
    };
    let mut found = None;
    for (index, entry) in orders.iter().enumerate() {
        let Tag::Compound(order) = entry else {
            return Err("invalid work order".into());
        };
        let decoded = crate::work_order_nbt::read(order, &|_| None)?;
        if decoded.location != at
            || !matches!(decoded.kind, WorkOrderKind::Building { .. })
            || decoded.target_level == -1
        {
            continue;
        }
        if decoded.id <= 0 || found.is_some() {
            return Err("invalid or duplicate building order".into());
        }
        if order.contains_key(&"claimedBy".into()) || decoded.is_claimed() {
            return Err("cannot cancel a claimed or legacy order yet".into());
        }
        found = Some(index);
    }
    let Some(index) = found else { return Ok(None) };
    let mut updated = colony.clone();
    let Some(Tag::Compound(work)) = updated.get_mut(&"work".into()) else {
        unreachable!()
    };
    let Some(Tag::List(orders)) = work.get_mut(&"workOrders".into()) else {
        unreachable!()
    };
    orders.remove(index);
    Ok(Some((updated, corners)))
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
    let parent_at = match source.get(&"parentSchem".into()) {
        Some(parent) => pos(parent).ok_or("invalid parent")?,
        None => [0, 0, 0],
    };
    let parent = if parent_at == [0, 0, 0] {
        None
    } else {
        buildings.iter().find_map(|entry| match entry {
            Tag::Compound(entry) if entry.get(&"location".into()).and_then(pos) == Some(parent_at) => Some(entry),
            _ => None,
        })
    };
    let parent_levels = parent.map(|parent| -> Result<_, String> {
        let parent_kind = text(parent, "type")?;
        let parent_max = registry.get(&parent_kind).ok_or("unknown parent building")?.max_level;
        let Some(Tag::Int(parent_level)) = parent.get(&"schematicLevel".into()) else {
            return Err("invalid parent level".into());
        };
        Ok((*parent_level, parent_max))
    }).transpose()?;
    let order_type = match mode {
        0 if kind == "minecolonies:barrackstower" => {
            let Some(Tag::Compound(saved_pos)) = source.get(&"pos".into()) else {
                return Err("barracks tower has no barracks".into());
            };
            let coord = |key: &str| match saved_pos.get(&key.into()) {
                Some(Tag::Int(n)) => Some(*n), _ => None,
            };
            let barracks = [coord("X").ok_or("invalid barracks position")?,
                coord("Y").ok_or("invalid barracks position")?, coord("Z").ok_or("invalid barracks position")?];
            let barracks_level = buildings.iter().find_map(|entry| match entry {
                Tag::Compound(entry) if entry.get(&"location".into()).and_then(pos) == Some(barracks) => {
                    match entry.get(&"schematicLevel".into()) { Some(Tag::Int(n)) => Some(*n), _ => None }
                }
                _ => None,
            }).ok_or("barracks missing")?;
            if level >= definition.max_level || level >= barracks_level {
                return Err("barracks tower cannot upgrade".into());
            }
            if level == 0 { WorkOrderType::Build } else { WorkOrderType::Upgrade }
        }
        0 => upgrade_mode(level, definition.max_level, parent_levels)
            .ok_or("building cannot upgrade")?,
        1 if level > 0 => WorkOrderType::Repair,
        2 if kind == "minecolonies:barrackstower" => return Err("barracks tower cannot be deconstructed".into()),
        2 if matches!(source.get(&"deconstructed".into()), Some(Tag::Byte(n)) if *n != 0) =>
            return Err("picking up a deconstructed building is not supported yet".into()),
        2 => WorkOrderType::Remove,
        _ => return Err("invalid request for building level".into()),
    };
    let mut building = Building::new(&kind, at, &pack, &path);
    building.level = level;
    building.parent = parent_at;
    building.custom_name = text(source, "customName").unwrap_or_default();
    building.rotation = match source.get(&"rotation".into()) {
        Some(Tag::Int(n)) => *n,
        None => -1,
        _ => return Err("invalid rotation".into()),
    };
    building.mirrored = match source.get(&"mirror".into()) {
        Some(Tag::Byte(n)) => *n != 0,
        None => false,
        _ => return Err("invalid mirror".into()),
    };
    let mut manager = BuildingManager::default();
    if let Some(parent) = parent {
        let parent_kind = text(parent, "type")?;
        let mut parent_building = Building::new(&parent_kind, parent_at, "", "");
        parent_building.custom_name = text(parent, "customName").unwrap_or_default();
        manager.buildings.insert(parent_at, parent_building);
    }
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

fn select_builder(
    colony: &mut Compound,
    order_at: [i32; 3],
    builder_at: [i32; 3],
) -> Result<(), String> {
    if builder_at == [0, 0, 0] {
        return Ok(());
    }
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
        return Err("invalid buildings".into());
    };
    let builder = buildings.iter().find_map(|entry| match entry {
        Tag::Compound(b) if b.get(&"location".into()).and_then(pos) == Some(builder_at) => Some(b),
        _ => None,
    }).ok_or("selected builder missing")?;
    let kind = text(builder, "type")?;
    if !minecolonies_colony::workorders::is_structure_builder(&kind) {
        return Err("selected building is not a builder".into());
    }
    let builder_level = match builder.get(&"schematicLevel".into()) {
        Some(Tag::Int(level)) if *level >= 0 => *level,
        _ => return Err("invalid builder level".into()),
    };
    let Some(Tag::Compound(work)) = colony.get_mut(&"work".into()) else {
        return Err("invalid work manager".into());
    };
    let Some(Tag::List(orders)) = work.get_mut(&"workOrders".into()) else {
        return Err("invalid work orders".into());
    };
    let order = orders.iter_mut().find_map(|entry| match entry {
        Tag::Compound(order) if order.get(&"location".into()).and_then(pos) == Some(order_at)
            && matches!(order.get(&"type".into()), Some(Tag::String(kind)) if kind.to_string().ok().as_deref() == Some("building")) => Some(order),
        _ => None,
    }).ok_or("created order missing")?;
    let decoded = crate::work_order_nbt::read(order, &|_| None)?;
    if builder_level < decoded.target_level {
        return Err("selected builder level is too low".into());
    }
    order.insert("claimedByBuilding".into(), Tag::Compound([
        ("x".into(), Tag::Int(builder_at[0])),
        ("y".into(), Tag::Int(builder_at[1])),
        ("z".into(), Tag::Int(builder_at[2])),
    ].into()));
    Ok(())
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
            if !(0..=2).contains(&m.mode) {
                return Ok(());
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
            if let Some((updated, corners)) = cancel_pending(colony, at)? {
                *colony = updated;
                crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))?;
                if let Some((a, b)) = corners {
                    let cleanup = player
                        .entity()
                        .level(host)
                        .ok_or_else(|| "level unavailable for construction tape".to_owned())
                        .and_then(|level| crate::construction_tape::remove(host, level, a, b));
                    if let Err(error) = cleanup {
                        let _ = host.messages().console_log(
                            "minecolonies",
                            mod_api::ConsoleLevel::Warn,
                            &format!("order cancelled; construction tape cleanup: {error}"),
                        );
                    }
                }
                return Ok(());
            }
            if m.mode == 0 {
                let Some(Tag::Compound(building_manager)) = colony.get(&"buildingManager".into()) else {
                    return Err("missing building manager".into());
                };
                let Some(Tag::List(buildings)) = building_manager.get(&"buildings".into()) else {
                    return Err("invalid buildings".into());
                };
                let building = buildings.iter().find_map(|entry| match entry {
                    Tag::Compound(building) if building.get(&"location".into()).and_then(pos) == Some(at) => Some(building),
                    _ => None,
                }).ok_or("building missing")?;
                let level = match building.get(&"schematicLevel".into()) {
                    Some(Tag::Int(level)) => *level,
                    _ => return Err("invalid building level".into()),
                };
                let building_type = text(building, "type")?;
                if building_type != "minecolonies:barrackstower" {
                    let global = crate::research_data::research().ok_or("research data not loaded")?;
                    if let Err(error) = upgrade_research_allowed(&global, colony, &building_type, level) {
                        if let Some(key) = research_warning(&error) {
                            let _ = player.tell(host, mod_api::Text::translate(key, vec![]));
                            return Ok(());
                        }
                        return Err(error);
                    }
                }
            }
            let mut request_colony = colony.clone();
            let level = player.entity().level(host);
            cache_building_rotation(&mut request_colony, at, || {
                level.map_or(-1, |level| rotation_from_world(host, level, at))
            })?;
            let (mut updated, path) = prepare(&request_colony, at, m.mode)?;
            select_builder(&mut updated, at, unpack(m.builder))?;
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
            let tape = match crate::construction_tape::prepare_order(host, &mut updated, at) {
                Ok(corners) => corners,
                Err(error) => { crate::construction_tape::warn(host, &error); None }
            };
            *colony = updated;
            crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))?;
            let level = player.entity().level(host);
            crate::construction_tape::place_order(host, level, tape);
            if let Some(level) = level {
                if let Err(error) = notify_order_created(host, level, m.colony_id, at) {
                    let _ = host.messages().console_log("minecolonies", mod_api::ConsoleLevel::Warn, &format!("work order notification: {error}"));
                }
            }
            Ok(())
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unresolved_rotation_retries_and_success_is_cached_in_building_nbt() {
        let building = Building::new("minecolonies:baker", [1, 64, 2], "Oak", "baker1.blueprint");
        let mut colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![
                Tag::Compound(crate::build_tool_orders::as_compound(building.to_json()).unwrap()),
            ])),
        ].into()))].into();
        assert_eq!(cache_building_rotation(&mut colony, building.pos, || -1).unwrap(), -1);
        assert_eq!(cache_building_rotation(&mut colony, building.pos, || 3).unwrap(), 3);
        assert_eq!(cache_building_rotation(&mut colony, building.pos, || panic!("cached")).unwrap(), 3);
    }

    #[test]
    fn order_notification_requires_receive_permission_and_owned_chunk() {
        let mut permissions = minecolonies_colony::permissions::Permissions::new();
        let owner = crate::colony_manager::uuid_string(1);
        permissions.set_owner(&owner, "Owner");
        assert!(order_message_recipient(&permissions, 1, 5, Some(5)));
        assert!(!order_message_recipient(&permissions, 1, 5, Some(6)));
        assert!(!order_message_recipient(&permissions, 2, 5, Some(5)));
        assert!(!order_message_recipient(&permissions, 1, 5, None));
    }

    #[test]
    fn research_denials_use_java_warning_keys() {
        assert_eq!(research_warning("building requires research unlock"),
            Some("com.minecolonies.coremod.research.havetounlock"));
        assert_eq!(research_warning("building upgrade requires research"),
            Some("com.minecolonies.coremod.research.unlocktoupgrade"));
        assert_eq!(research_warning("invalid colony research"), None);
    }

    #[test]
    fn upgrade_mode_obeys_parent_maximum_like_java() {
        assert_eq!(upgrade_mode(0, 5, None), Some(WorkOrderType::Build));
        assert_eq!(upgrade_mode(0, 5, Some((1, 5))), Some(WorkOrderType::Build));
        assert_eq!(upgrade_mode(0, 5, Some((0, 5))), None);
        assert_eq!(upgrade_mode(2, 5, Some((2, 5))), None);
        assert_eq!(upgrade_mode(4, 5, Some((5, 5))), Some(WorkOrderType::Upgrade));
        assert_eq!(upgrade_mode(5, 5, None), None);
    }

    #[test]
    fn child_request_uses_parent_level_and_preserves_parent_name() {
        let mut parent = Building::new("minecolonies:townhall", [4, 64, 4], "Oak", "townhall1.blueprint");
        parent.level = 2;
        parent.custom_name = "Town".into();
        let mut child = Building::new("minecolonies:baker", [1, 64, 2], "Oak", "baker1.blueprint");
        child.level = 1;
        child.parent = parent.pos;
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![
                Tag::Compound(crate::build_tool_orders::as_compound(child.to_json()).unwrap()),
                Tag::Compound(crate::build_tool_orders::as_compound(parent.to_json()).unwrap()),
            ])),
        ].into()))].into();
        let (updated, path) = prepare(&colony, child.pos, 0).unwrap();
        assert_eq!(path, "baker2.blueprint");
        let Some(Tag::Compound(work)) = updated.get(&"work".into()) else { panic!() };
        let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else { panic!() };
        let Tag::Compound(order) = &orders[0] else { panic!() };
        let decoded = crate::work_order_nbt::read(order, &|_| None).unwrap();
        assert!(matches!(decoded.kind, WorkOrderKind::Building { custom_parent_name, .. } if custom_parent_name == "Town"));
        let mut blocked = parent.clone();
        blocked.level = 1;
        let blocked_colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![
                Tag::Compound(crate::build_tool_orders::as_compound(child.to_json()).unwrap()),
                Tag::Compound(crate::build_tool_orders::as_compound(blocked.to_json()).unwrap()),
            ])),
        ].into()))].into();
        assert!(prepare(&blocked_colony, child.pos, 0).is_err());
    }

    #[test]
    fn tower_uses_barracks_level_and_cannot_be_deconstructed() {
        let tower = Building::new("minecolonies:barrackstower", [1, 64, 2], "Oak", "barrackstower1.blueprint");
        let mut barracks = Building::new("minecolonies:barracks", [4, 64, 4], "Oak", "barracks1.blueprint");
        barracks.level = 1;
        let mut tower_data = crate::build_tool_orders::as_compound(tower.to_json()).unwrap();
        tower_data.insert("pos".into(), Tag::Compound([
            ("X".into(), Tag::Int(4)), ("Y".into(), Tag::Int(64)), ("Z".into(), Tag::Int(4)),
        ].into()));
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![
                Tag::Compound(tower_data),
                Tag::Compound(crate::build_tool_orders::as_compound(barracks.to_json()).unwrap()),
            ])),
        ].into()))].into();
        assert!(prepare(&colony, tower.pos, 0).is_ok());
        assert!(prepare(&colony, tower.pos, 2).is_err());
    }

    #[test]
    fn upgrade_research_requires_unlock_and_next_level_only_for_registered_effects() {
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:effects/blockhutbaker".into(), serde_json::json!({"effect":true,"levels":[1.0,2.0]}));
        files.insert("minecolonies:civil".into(), serde_json::json!({"branch-name":"civil"}));
        files.insert("minecolonies:civil/baker".into(), serde_json::json!({
            "branch":"minecolonies:civil", "researchLevel":1,
            "effects":[{"id":"minecolonies:effects/blockhutbaker","level":2}]
        }));
        let global = minecolonies_research::GlobalResearchTree::from_json(&files);
        let colony = Compound::new();
        assert!(upgrade_research_allowed(&global, &colony, "minecolonies:baker", 0).is_err());
        assert!(upgrade_research_allowed(&global, &colony, "minecolonies:builder", 4).is_ok());
        let research = minecolonies_research::LocalResearch {
            id: "minecolonies:civil/baker".into(), branch: "minecolonies:civil".into(),
            depth: 1, progress: 1, state: minecolonies_research::ResearchState::Finished,
        };
        let unlocked: Compound = [("research".into(), Tag::Compound([
            ("researchTree".into(), Tag::List(vec![
                Tag::Compound(crate::research_nbt::write_record(&research, None).unwrap())
            ])),
        ].into()))].into();
        assert!(upgrade_research_allowed(&global, &unlocked, "minecolonies:baker", 1).is_ok());
        assert!(upgrade_research_allowed(&global, &unlocked, "minecolonies:baker", 2).is_err());
    }

    #[test]
    fn selected_builder_is_validated_and_saved_on_new_order() {
        let target = Building::new("minecolonies:baker", [1, 64, 2], "Oak", "baker1.blueprint");
        let mut builder = Building::new("minecolonies:builder", [4, 64, 2], "Oak", "builder1.blueprint");
        builder.level = 1;
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![
                Tag::Compound(crate::build_tool_orders::as_compound(target.to_json()).unwrap()),
                Tag::Compound(crate::build_tool_orders::as_compound(builder.to_json()).unwrap()),
            ])),
        ].into()))].into();
        let (mut updated, _) = prepare(&colony, [1, 64, 2], 0).unwrap();
        let before = updated.clone();
        assert!(select_builder(&mut updated, [1, 64, 2], [99, 64, 2]).is_err());
        assert_eq!(updated, before);
        select_builder(&mut updated, [1, 64, 2], [4, 64, 2]).unwrap();
        let Some(Tag::Compound(work)) = updated.get(&"work".into()) else { panic!() };
        let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else { panic!() };
        let Tag::Compound(order) = &orders[0] else { panic!() };
        assert_eq!(order.get(&"claimedByBuilding".into()).and_then(pos), Some([4, 64, 2]));
    }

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
    fn pending_unclaimed_building_order_is_cancelled_without_touching_other_orders() {
        let building = Building::new(
            "minecolonies:builder",
            [1, 64, 2],
            "Oak",
            "builder1.blueprint",
        );
        let original: Compound = [(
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
        let (mut with_order, _) = prepare(&original, [1, 64, 2], 0).unwrap();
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
        decoration.id = 2;
        let saved_decoration = Tag::Compound(crate::work_order_nbt::write(&decoration).unwrap());
        let Some(Tag::Compound(work)) = with_order.get_mut(&"work".into()) else {
            panic!()
        };
        let Some(Tag::List(orders)) = work.get_mut(&"workOrders".into()) else {
            panic!()
        };
        orders.push(saved_decoration.clone());
        let (cancelled, _) = cancel_pending(&with_order, [1, 64, 2]).unwrap().unwrap();
        let Some(Tag::Compound(work)) = cancelled.get(&"work".into()) else {
            panic!()
        };
        let Some(Tag::List(orders)) = work.get(&"workOrders".into()) else {
            panic!()
        };
        assert_eq!(orders, &vec![saved_decoration]);
        assert!(cancel_pending(&cancelled, [1, 64, 2]).unwrap().is_none());
        assert!(cancel_pending(&with_order, [3, 64, 2]).is_err());
    }

    #[test]
    fn claimed_and_legacy_orders_are_not_silently_cancelled() {
        let building = Building::new(
            "minecolonies:builder",
            [1, 64, 2],
            "Oak",
            "builder1.blueprint",
        );
        let original: Compound = [(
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
        let (mut colony, _) = prepare(&original, [1, 64, 2], 0).unwrap();
        let Some(Tag::Compound(work)) = colony.get_mut(&"work".into()) else {
            panic!()
        };
        let Some(Tag::List(orders)) = work.get_mut(&"workOrders".into()) else {
            panic!()
        };
        let Tag::Compound(order) = &mut orders[0] else {
            panic!()
        };
        order.insert("claimedBy".into(), Tag::Int(9));
        let before = colony.clone();
        assert!(cancel_pending(&colony, [1, 64, 2]).is_err());
        assert_eq!(colony, before);
        let Some(Tag::Compound(work)) = colony.get_mut(&"work".into()) else {
            panic!()
        };
        let Some(Tag::List(orders)) = work.get_mut(&"workOrders".into()) else {
            panic!()
        };
        let Tag::Compound(order) = &mut orders[0] else {
            panic!()
        };
        order.remove(&"claimedBy".into());
        order.insert(
            "claimedByBuilding".into(),
            Tag::Compound(
                [
                    ("x".into(), Tag::Int(2)),
                    ("y".into(), Tag::Int(64)),
                    ("z".into(), Tag::Int(2)),
                ]
                .into(),
            ),
        );
        let before = colony.clone();
        assert!(cancel_pending(&colony, [1, 64, 2]).is_err());
        assert_eq!(colony, before);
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
