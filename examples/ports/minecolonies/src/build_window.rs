//! Minimal server-authorized `WindowBuildBuilding` using the shipped BlockUI XML.
use mod_api::{PayloadCodec, PayloadId, Registrar, Tag, ToClient};
use std::sync::{Mutex, OnceLock};

const WINDOW: &str = "minecolonies:gui/windowbuildbuilding.xml";
const OPEN: &str = "minecolonies:build_window_open";
const REPLY: &str = "minecolonies:build_window_reply";
static SEND: OnceLock<ToClient<WindowReply>> = OnceLock::new();
static PENDING: Mutex<Option<WindowReply>> = Mutex::new(None);
static CURRENT: Mutex<Option<WindowReply>> = Mutex::new(None);
static ACTION: Mutex<Option<String>> = Mutex::new(None);

#[derive(Clone, Debug, PayloadCodec)]
struct WindowRequest {
    pos: i64,
}
#[derive(Clone, Debug, PayloadCodec)]
struct WindowReply {
    dimension: String,
    colony_id: i32,
    pos: i64,
    level: i32,
    max_level: i32,
    parent_allows_upgrade: bool,
    deconstructed: bool,
    builder_names: Vec<String>,
    builder_positions: Vec<i64>,
    resource_ids: Vec<String>,
    resource_counts: Vec<i32>,
    resource_error: String,
}

fn resource_path(path: &str, level: i32) -> Option<String> {
    let stem = path.strip_suffix(".blueprint")?;
    let base = stem.trim_end_matches(|c: char| c.is_ascii_digit());
    (!base.is_empty()).then(|| format!("{base}{level}.blueprint"))
}

fn sum_resources(stacks: Vec<structurize::structurize_placement::ItemStack>) -> Result<Vec<structurize::structurize_placement::ItemStack>, String> {
    let mut result: Vec<structurize::structurize_placement::ItemStack> = Vec::new();
    for stack in stacks {
        if let Some(existing) = result.iter_mut().find(|item| item.id == stack.id && item.nbt == stack.nbt && item.components == stack.components) {
            existing.count = existing.count.checked_add(stack.count).ok_or("resource count overflow")?;
        } else {
            if result.len() >= 512 { return Err("too many distinct resources".into()); }
            result.push(stack);
        }
    }
    result.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(result)
}

fn available_builders(colony: &mod_api::Compound, at: [i32; 3]) -> Result<Vec<(String, i64)>, String> {
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else {
        return Err("invalid building manager".into());
    };
    let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
        return Err("invalid buildings".into());
    };
    let citizens = crate::colony_manager::ColonyManager::citizens(colony)
        .map_err(|_| "invalid citizens")?;
    let registry = minecolonies_colony::buildings::BuildingRegistry::minecolonies();
    let mut builders = Vec::new();
    for entry in buildings {
        let Tag::Compound(building) = entry else { return Err("invalid building".into()) };
        let Some(Tag::String(kind)) = building.get(&"type".into()) else { continue };
        let kind = kind.to_string().map_err(|_| "invalid building type")?;
        if kind == "minecolonies:miner" || !minecolonies_colony::workorders::is_structure_builder(&kind) {
            continue;
        }
        let pos = building.get(&"location".into()).and_then(position).ok_or("invalid builder position")?;
        let definition = registry.get(&kind).ok_or("unknown builder type")?;
        let mut names = Vec::new();
        for key in &definition.modules {
            if !registry.modules.get(key).is_some_and(|module| module.worker.is_some()) { continue; }
            let assigned = crate::citizen::housing::read(building, key).ok_or("invalid builder assignment")?;
            for id in assigned.residents {
                if let Some(name) = citizens.iter().find_map(|c| match (c.get(&"id".into()), c.get(&"name".into())) {
                    (Some(Tag::Int(n)), Some(Tag::String(name))) if *n == id => name.to_string().ok(),
                    _ => None,
                }).filter(|name| !name.is_empty()) {
                    names.push(name);
                }
            }
        }
        if let Some(name) = names.into_iter().next() {
            let distance: i128 = pos.into_iter().zip(at).map(|(a, b)| {
                let d = i128::from(a) - i128::from(b);
                d * d
            }).sum();
            builders.push((distance, pos, name));
        }
    }
    builders.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    Ok(builders.into_iter().map(|(_, pos, name)| (name, pack(pos))).collect())
}

fn button_visibility(
    level: i32,
    max_level: i32,
    parent_allows_upgrade: bool,
) -> (bool, bool, bool) {
    (
        level == 0 || (level < max_level && parent_allows_upgrade),
        level > 0,
        level > 0,
    )
}

fn parent_allows_upgrade(level: i32, parent: Option<(i32, i32)>) -> bool {
    parent
        .is_none_or(|(parent_level, parent_max)| level < parent_level || parent_level >= parent_max)
}

fn build_label_key(level: i32) -> &'static str {
    if level == 0 {
        "com.minecolonies.coremod.gui.workerhuts.build"
    } else {
        "com.minecolonies.coremod.gui.workerhuts.upgrade"
    }
}

fn repair_label_key(deconstructed: bool) -> &'static str {
    if deconstructed {
        "com.minecolonies.coremod.gui.workerhuts.build"
    } else {
        "com.minecolonies.coremod.gui.workerhuts.repair"
    }
}

fn deconstructed(building: &mod_api::Compound) -> Option<bool> {
    match building
        .get(&"deconstructed".into())
        .or_else(|| building.get(&"isDeconstructed".into()))
    {
        Some(Tag::Byte(value)) => Some(*value != 0),
        None => Some(false),
        _ => None,
    }
}

fn pack([x, y, z]: [i32; 3]) -> i64 {
    ((i64::from(x) & 0x3ff_ffff) << 38)
        | ((i64::from(z) & 0x3ff_ffff) << 12)
        | (i64::from(y) & 0xfff)
}
fn position(tag: &Tag) -> Option<[i32; 3]> {
    let Tag::Compound(c) = tag else { return None };
    let get = |k: &str| match c.get(&k.into()) {
        Some(Tag::Int(n)) => Some(*n),
        _ => None,
    };
    Some([get("x")?, get("y")?, get("z")?])
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut reg = payloads.registrar("1").optional();
    let reply = reg.play_to_client_typed::<WindowReply>(PayloadId(REPLY.into()), |m, _| {
        *PENDING.lock().map_err(|e| e.to_string())? = Some(m);
        Ok(())
    });
    let _ = SEND.set(reply);
    reg.play_to_server_typed::<WindowRequest>(PayloadId(OPEN.into()), |m, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        let at = crate::build_request::unpack(m.pos);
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
        let Some(id) =
            crate::colony_manager::read_claim(host, [at[0].div_euclid(16), at[2].div_euclid(16)])
                .map_err(|e| format!("{e:?}"))?
        else {
            return Ok(());
        };
        let manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
        let Some(colony) = manager
            .colonies
            .iter()
            .find(|c| matches!(c.get(&"id".into()), Some(Tag::Int(n)) if *n == id))
        else {
            return Ok(());
        };
        let perms = crate::permissions::read(colony).map_err(|_| "invalid permissions")?;
        if !crate::permissions::allowed(
            &perms,
            player.uuid(),
            minecolonies_colony::permissions::Action::AccessHuts,
            false,
        ) {
            return Ok(());
        }
        let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else {
            return Ok(());
        };
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else {
            return Ok(());
        };
        let Some(building) = buildings.iter().find_map(|v| match v {
            Tag::Compound(b) if b.get(&"location".into()).and_then(position) == Some(at) => Some(b),
            _ => None,
        }) else {
            return Ok(());
        };
        let Some(Tag::Int(level)) = building.get(&"schematicLevel".into()) else {
            return Ok(());
        };
        let Some(Tag::String(kind)) = building.get(&"type".into()) else {
            return Ok(());
        };
        let Ok(kind) = kind.to_string() else {
            return Ok(());
        };
        let Some(definition) =
            minecolonies_colony::buildings::BuildingRegistry::minecolonies().get(&kind)
        else {
            return Ok(());
        };
        if *level < 0 {
            return Ok(());
        }
        let Some(deconstructed) = deconstructed(building) else {
            return Ok(());
        };
        let parent = building
            .get(&"parentSchem".into())
            .and_then(position)
            .and_then(|p| {
                buildings.iter().find_map(|v| match v {
                    Tag::Compound(b) if b.get(&"location".into()).and_then(position) == Some(p) => {
                        Some(b)
                    }
                    _ => None,
                })
            });
        let parent_levels = if let Some(parent) = parent {
            let Some(Tag::Int(parent_level)) = parent.get(&"schematicLevel".into()) else {
                return Ok(());
            };
            let Some(Tag::String(kind)) = parent.get(&"type".into()) else {
                return Ok(());
            };
            let Ok(kind) = kind.to_string() else {
                return Ok(());
            };
            let Some(definition) =
                minecolonies_colony::buildings::BuildingRegistry::minecolonies().get(&kind)
            else {
                return Ok(());
            };
            Some((*parent_level, definition.max_level))
        } else {
            None
        };
        let dimension = host.dimension().to_owned();
        let mut builders = vec![("Builder: automatic".to_owned(), 0)];
        builders.extend(available_builders(colony, at)?);
        let (builder_names, builder_positions) = builders.into_iter().unzip();
        let can_upgrade = *level < definition.max_level && parent_allows_upgrade(*level, parent_levels);
        let resource_result = (|| -> Result<_, String> {
            let string = |key: &str| match building.get(&key.into()) {
                Some(Tag::String(value)) => value.to_string().map_err(|_| format!("invalid {key}")),
                _ => Err(format!("missing {key}")),
            };
            let pack = string("pack")?;
            let path = resource_path(&string("path")?, if can_upgrade { *level + 1 } else { *level })
                .ok_or("invalid blueprint path")?;
            let level = player.entity().level(host).ok_or("player level unavailable")?;
            let rotation = match building.get(&"rotation".into()) {
                Some(Tag::Int(-1)) | None => crate::build_request::rotation_from_world(host, level, at),
                Some(Tag::Int(n)) => *n,
                _ => return Err("invalid building rotation".into()),
            };
            let mirror = matches!(building.get(&"mirror".into()), Some(Tag::Byte(n)) if *n != 0);
            let message = structurize::build_tool::BuildToolPlacementMessage {
                kind: 2, handler_id: String::new(), pack: pack.clone(), path: path.clone(),
                position: m.pos, rotation, mirror: if mirror { 2 } else { 0 },
            };
            let orientation = message.orientation().ok_or("invalid blueprint orientation")?;
            sum_resources(structurize::build_tool::blueprint_requirements(host, level, &pack, &path, at, orientation)?)
        })();
        let (resource_ids, resource_counts, resource_error) = match resource_result {
            Ok(items) => {
                let mut ids = Vec::new();
                let mut counts = Vec::new();
                for item in items {
                    let Ok(count) = i32::try_from(item.count) else { return Ok(()) };
                    ids.push(item.id);
                    counts.push(count);
                }
                (ids, counts, String::new())
            }
            Err(error) => (Vec::new(), Vec::new(), error),
        };
        if let Some(token) = SEND.get() {
            let _ = token.send(
                host,
                player,
                &WindowReply {
                    dimension,
                    colony_id: id,
                    pos: m.pos,
                    level: *level,
                    max_level: definition.max_level,
                    parent_allows_upgrade: parent_allows_upgrade(*level, parent_levels),
                    deconstructed,
                    builder_names,
                    builder_positions,
                    resource_ids,
                    resource_counts,
                    resource_error,
                },
            );
        }
        Ok(())
    });
}

pub(crate) fn click(
    host: &dyn mod_api::ClientHost,
    event: &mod_api::RightClickBlockEvent<'_>,
) -> bool {
    if event.click.hand != mod_api::Hand::Main {
        return false;
    }
    let Some(player) = host.local_player() else {
        return false;
    };
    let Some(level) = player.entity().level(host) else {
        return false;
    };
    let Some(state) = level.block_state(host, event.click.pos) else {
        return false;
    };
    let Some(name) = host.block_state_string(state) else {
        return false;
    };
    let block = name.split('[').next().unwrap_or("");
    if block == "minecolonies:blockhuttownhall" {
        return false;
    }
    let hut = minecolonies_colony::buildings::BuildingRegistry::minecolonies()
        .types
        .values()
        .any(|b| crate::registry::building_block_id(&b.block) == block);
    if !hut {
        return false;
    }
    let Ok(bytes) = mod_api::encode_payload(
        &WindowRequest {
            pos: pack(event.click.pos),
        },
        32,
    ) else {
        return false;
    };
    let _ = host.queue_payload_to_server(&PayloadId(OPEN.into()), mod_api::PayloadBytes(bytes));
    true
}

pub(crate) fn tick(host: &mut dyn mod_api::ClientHost) {
    if let Some(reply) = PENDING.lock().ok().and_then(|mut p| p.take()) {
        if let Ok(mut action) = ACTION.lock() {
            *action = None;
        }
        if blockui::open_xml_with_handler(host, WINDOW, |event| {
            if let Ok(mut action) = ACTION.lock() {
                *action = Some(event.pane);
            }
        })
        .is_ok()
        {
            let mut rows: Vec<blockui::ListRow> = reply.resource_ids.iter().zip(&reply.resource_counts).map(|(id, count)| {
                let mut row = blockui::ListRow::default();
                let name = mod_api::Identifier::parse(id).ok()
                    .and_then(|key| host.item_key(&key))
                    .map(|item| host.hover_name(&mod_api::ItemStack::of(item)))
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| id.clone());
                row.text.insert("resourceName".into(), mod_api::Text::literal(name));
                row.text.insert("resourceQuantity".into(), mod_api::Text::literal(count.to_string()));
                row.items.insert("resourceIcon".into(), id.clone());
                row
            }).collect();
            if !reply.resource_error.is_empty() {
                let mut row = blockui::ListRow::default();
                row.text.insert("resourceName".into(), mod_api::Text::literal(format!("Resources unavailable: {}", reply.resource_error)));
                rows.push(row);
            }
            blockui::set_list_rows("resources", rows);
            blockui::set_visible("style", false);
            blockui::set_visible("previousStyle", false);
            blockui::set_visible("nextStyle", false);
            blockui::set_visible("worker", true);
            blockui::set_dropdown_options("worker", reply.builder_names.clone(), 0);
            let (build, repair, deconstruct) =
                button_visibility(reply.level, reply.max_level, reply.parent_allows_upgrade);
            blockui::set_visible("build", build);
            blockui::set_visible("repair", repair);
            blockui::set_visible("deconstruct", deconstruct);
            blockui::set_text_component(
                "build",
                mod_api::Text::translate(build_label_key(reply.level), vec![]),
            );
            blockui::set_text_component(
                "repair",
                mod_api::Text::translate(repair_label_key(reply.deconstructed), vec![]),
            );
            *CURRENT.lock().unwrap() = Some(reply);
        }
    }
    if blockui::active_xml().as_deref() != Some(WINDOW) {
        if let Ok(mut current) = CURRENT.lock() {
            *current = None;
        }
        if let Ok(mut action) = ACTION.lock() {
            *action = None;
        }
        return;
    }
    let action = ACTION.lock().ok().and_then(|mut a| a.take());
    let Some(action) = action else { return };
    if action == "cancel" {
        blockui::close_xml(host);
        *CURRENT.lock().unwrap() = None;
        return;
    }
    if action == "worker" {
        return;
    }
    let mode = match action.as_str() {
        "build" => 0,
        "repair" => 1,
        "deconstruct" => 2,
        _ => return,
    };
    let current = CURRENT.lock().ok().and_then(|c| c.clone());
    let Some(current) = current else {
        return;
    };
    let request = crate::build_request::BuildRequest {
        dimension: current.dimension,
        colony_id: current.colony_id,
        building: current.pos,
        mode,
        builder: current.builder_positions.get(blockui::dropdown_selected("worker").unwrap_or(0)).copied().unwrap_or(0),
    };
    if let Ok(bytes) = mod_api::encode_payload(&request, 4096) {
        let _ = host.queue_payload_to_server(
            &PayloadId("minecolonies:build_request".into()),
            mod_api::PayloadBytes(bytes),
        );
    }
    blockui::close_xml(host);
    *CURRENT.lock().unwrap() = None;
}
pub(crate) fn clear() {
    if let Ok(mut p) = PENDING.lock() {
        *p = None;
    }
    if let Ok(mut c) = CURRENT.lock() {
        *c = None;
    }
    if let Ok(mut a) = ACTION.lock() {
        *a = None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn next_blueprint_level_and_resource_totals() {
        use structurize::structurize_placement::ItemStack;
        assert_eq!(resource_path("fundamentals/builder1.blueprint", 2).as_deref(), Some("fundamentals/builder2.blueprint"));
        assert_eq!(resource_path("../bad", 2), None);
        let sums = sum_resources(vec![ItemStack::new("minecraft:stone", 2), ItemStack::new("minecraft:stone", 3), ItemStack::of("minecraft:dirt")]).unwrap();
        assert_eq!(sums, vec![ItemStack::of("minecraft:dirt"), ItemStack::new("minecraft:stone", 5)]);
        let mut special = ItemStack::of("minecraft:stone");
        special.components = Some(Default::default());
        let sums = sum_resources(vec![ItemStack::of("minecraft:stone"), special]).unwrap();
        assert_eq!(sums.len(), 2);
        assert!(sum_resources(vec![ItemStack::new("minecraft:stone", u32::MAX), ItemStack::of("minecraft:stone")]).is_err());
    }
    #[test]
    fn builder_options_only_include_assigned_builders_sorted_by_distance() {
        use minecolonies_colony::buildings::Building;
        let hut = |pos, id| {
            let mut hut = crate::build_tool_orders::as_compound(
                Building::new("minecolonies:builder", pos, "Oak", "builder1.blueprint").to_json()
            ).unwrap();
            crate::citizen::housing::write_residents(&mut hut, "builder_work", &[id]).unwrap();
            Tag::Compound(hut)
        };
        let citizen = |id, name: &str| Tag::Compound([
            ("id".into(), Tag::Int(id)),
            ("name".into(), Tag::String(name.into())),
        ].into());
        let colony: mod_api::Compound = [
            ("buildingManager".into(), Tag::Compound([
                ("buildings".into(), Tag::List(vec![
                    hut([40, 64, 0], 1), hut([2, 64, 0], 2), hut([8, 64, 0], 3)
                ])),
            ].into())),
            ("citizens".into(), Tag::List(vec![citizen(1, "Far"), citizen(2, "Near")])),
        ].into();
        assert_eq!(
            available_builders(&colony, [0, 64, 0]).unwrap(),
            vec![("Near".into(), pack([2, 64, 0])), ("Far".into(), pack([40, 64, 0]))]
        );
    }

    #[test]
    fn position_wire_matches_java_block_pos() {
        for p in [[0, 64, 0], [-42, -64, 900], [30_000_000, 319, -30_000_000]] {
            assert_eq!(crate::build_request::unpack(pack(p)), p);
        }
    }
    #[test]
    fn button_visibility_tracks_building_level() {
        assert_eq!(button_visibility(0, 5, false), (true, false, false));
        assert_eq!(button_visibility(3, 5, true), (true, true, true));
        assert_eq!(button_visibility(5, 5, true), (false, true, true));
        assert!(!parent_allows_upgrade(2, Some((2, 5))));
        assert!(parent_allows_upgrade(2, Some((3, 5))));
        assert!(parent_allows_upgrade(2, Some((2, 2))));
        assert!(parent_allows_upgrade(2, None));
        assert!(!button_visibility(2, 5, false).0);
    }
    #[test]
    fn unbuilt_hut_uses_the_java_build_label() {
        assert_eq!(
            build_label_key(0),
            "com.minecolonies.coremod.gui.workerhuts.build"
        );
        assert_eq!(
            build_label_key(1),
            "com.minecolonies.coremod.gui.workerhuts.upgrade"
        );
    }
    #[test]
    fn deconstructed_hut_uses_build_label_for_repair() {
        assert_eq!(
            repair_label_key(true),
            "com.minecolonies.coremod.gui.workerhuts.build"
        );
        assert_eq!(
            repair_label_key(false),
            "com.minecolonies.coremod.gui.workerhuts.repair"
        );
    }
    #[test]
    fn deconstructed_window_accepts_legacy_port_saves() {
        let mut building: mod_api::Compound = [("isDeconstructed".into(), Tag::Byte(1))].into();
        assert_eq!(deconstructed(&building), Some(true));
        building.insert("deconstructed".into(), Tag::Byte(0));
        assert_eq!(deconstructed(&building), Some(false));
        building.insert("deconstructed".into(), Tag::Int(1));
        assert_eq!(deconstructed(&building), None);
    }
    #[test]
    fn shipped_window_has_the_three_request_buttons() {
        use blockui::blockui::{PaneParams, Resources, layout_window};
        let guis = [(
            WINDOW.to_owned(),
            PaneParams::parse(include_str!(
                "../assets/minecolonies/gui/windowbuildbuilding.xml"
            ))
            .unwrap(),
        )]
        .into();
        let layout = layout_window(
            WINDOW,
            &Resources {
                guis: &guis,
                texture_size: &|_| None,
            },
        )
        .unwrap();
        for id in ["build", "repair", "deconstruct", "cancel"] {
            assert!(layout.find(id).is_some(), "missing {id}");
        }
        let worker = layout.find("worker").unwrap();
        let button = layout.nodes[worker].button.expect("dropdown button");
        assert_eq!(layout.nodes[button].id, "worker");
    }
}
