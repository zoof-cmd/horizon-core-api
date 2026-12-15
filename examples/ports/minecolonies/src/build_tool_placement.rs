//! Server-side survival placement for a colony hut.
use mod_api::{Compound, HostTransaction, ServerHost, Tag};
use structurize::build_tool::BuildToolPlacementMessage;
use structurize::structurize_blueprint::Blueprint;

fn chunks(pos: [i32; 3], blueprint: &Blueprint) -> Result<Vec<[i32; 2]>, String> {
    let anchor = blueprint.primary_offset();
    let (sx, sy, sz) = blueprint.size();
    if sx == 0 || sy == 0 || sz == 0 || blueprint.volume() > 100_000 {
        return Err("invalid blueprint size".into());
    }
    let x0 = i64::from(pos[0]) - i64::from(anchor.x);
    let z0 = i64::from(pos[2]) - i64::from(anchor.z);
    let x1 = x0 + i64::from(sx) - 1;
    let z1 = z0 + i64::from(sz) - 1;
    let (x0, z0, x1, z1) = (
        i32::try_from(x0)
            .map_err(|_| "blueprint position overflow")?
            .div_euclid(16),
        i32::try_from(z0)
            .map_err(|_| "blueprint position overflow")?
            .div_euclid(16),
        i32::try_from(x1)
            .map_err(|_| "blueprint position overflow")?
            .div_euclid(16),
        i32::try_from(z1)
            .map_err(|_| "blueprint position overflow")?
            .div_euclid(16),
    );
    let count = (i64::from(x1) - i64::from(x0) + 1) * (i64::from(z1) - i64::from(z0) + 1);
    if count > 256 {
        return Err("blueprint spans too many chunks".into());
    }
    let mut chunks = Vec::with_capacity(count as usize);
    for x in x0..=x1 {
        for z in z0..=z1 {
            chunks.push([x, z]);
        }
    }
    Ok(chunks)
}

fn work_order_path(colony: &Compound) -> Option<String> {
    let Tag::Compound(work) = colony.get(&"work".into())? else {
        return None;
    };
    let Tag::List(orders) = work.get(&"workOrders".into())? else {
        return None;
    };
    let Tag::Compound(order) = orders.last()? else {
        return None;
    };
    let Tag::String(path) = order.get(&"structurePath".into())? else {
        return None;
    };
    path.to_string().ok()
}

pub(crate) fn place(
    host: &mut dyn ServerHost,
    player: mod_api::PlayerRef,
    message: &BuildToolPlacementMessage,
    mut blueprint: Blueprint,
) -> Result<(), String> {
    if message.kind == 0 {
        return crate::build_tool_creative::place(host, player, message, blueprint);
    }
    if message.kind != 2 {
        return Err("creative colony-building placement is not yet implemented".into());
    }
    let original_anchor = blueprint.primary_offset();
    let original_state = blueprint
        .block_at(
            u16::try_from(original_anchor.x).map_err(|_| "invalid anchor")?,
            u16::try_from(original_anchor.y).map_err(|_| "invalid anchor")?,
            u16::try_from(original_anchor.z).map_err(|_| "invalid anchor")?,
        )
        .ok_or("invalid anchor")?;
    let original_facing = original_state
        .properties
        .get("facing")
        .ok_or("hut blueprint has no facing property")?
        .clone();
    let orientation = message.orientation().ok_or("invalid orientation")?;
    blueprint.set_rotation_mirror(orientation);
    let level = player
        .entity()
        .level(host)
        .ok_or("player level unavailable")?;
    if level.dimension().id(host).as_deref() != Some(host.dimension()) {
        return Err("player is in another dimension".into());
    }
    // TODO(Library) build_tool_placement::place: read MineColonies'
    // allowOtherDimColonies setting and the world's overworld dimension type.
    if host.dimension() != "minecraft:overworld" {
        return Err("hut placement outside the overworld is not yet supported".into());
    }
    let pos = message.pos();
    let player_pos = player
        .entity()
        .position(host)
        .ok_or("player position unavailable")?
        .map(|v| v.floor() as i32);
    if !crate::colony_creation::in_range(player_pos, pos) {
        return Err("target is too far away".into());
    }
    if !level.is_loaded(host, pos) {
        return Err("target chunk is not loaded".into());
    }
    let anchor = blueprint.primary_offset();
    let (_, sy, _) = blueprint.size();
    let (min_y, height) = level.height(host).ok_or("level height unavailable")?;
    let low = i64::from(pos[1]) - i64::from(anchor.y);
    let high = low + i64::from(sy);
    if low < i64::from(min_y) || high > i64::from(min_y) + i64::from(height) {
        return Err("blueprint is outside build height".into());
    }
    let claim =
        crate::colony_manager::read_claim(host, [pos[0].div_euclid(16), pos[2].div_euclid(16)])
            .map_err(|e| format!("read claim: {e:?}"))?
            .ok_or("target is not in a colony")?;
    for chunk in chunks(pos, &blueprint)? {
        if crate::colony_manager::read_claim(host, chunk)
            .map_err(|e| format!("read claim: {e:?}"))?
            != Some(claim)
        {
            return Err("blueprint extends outside the colony".into());
        }
    }
    let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let index = manager
        .colonies
        .iter()
        .position(|c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == claim))
        .ok_or("claimed colony does not exist")?;
    let permissions = crate::permissions::read(&manager.colonies[index])
        .map_err(|_| "invalid colony permissions")?;
    let bypass = player.permission_level(host).is_some_and(|n| n >= 2)
        && player.game_mode(host) == Some(mod_api::GameMode::Creative);
    if !crate::permissions::allowed(
        &permissions,
        player.uuid(),
        minecolonies_colony::permissions::Action::ManageHuts,
        bypass,
    ) || !crate::permissions::allowed(
        &permissions,
        player.uuid(),
        minecolonies_colony::permissions::Action::PlaceHuts,
        bypass,
    ) {
        return Err("player cannot manage colony buildings".into());
    }

    let state = blueprint
        .block_at(
            u16::try_from(anchor.x).map_err(|_| "invalid anchor")?,
            u16::try_from(anchor.y).map_err(|_| "invalid anchor")?,
            u16::try_from(anchor.z).map_err(|_| "invalid anchor")?,
        )
        .ok_or("invalid anchor")?;
    let state_id = host
        .block_state_id(&state.to_string())
        .ok_or("unknown hut state")?;
    let old = level
        .block_state(host, pos)
        .ok_or("target block unavailable")?;
    if !host
        .block_state_string(old)
        .is_some_and(|s| s == "minecraft:air")
    {
        // TODO(Library) build_tool_placement::place: safely preserve vanilla
        // destruction/drop semantics and rollback for a non-air target.
        return Err("target must be air".into());
    }
    let facing = state
        .properties
        .get("facing")
        .ok_or("hut state has no facing property")?;
    let rotation = rotation_from_facing(&original_facing, facing).ok_or("invalid hut facing")?;
    let mut prepared = crate::build_tool_orders::prepare(
        &manager.colonies[index],
        &state.name,
        &message.pack,
        &message.path,
        pos,
        rotation,
        orientation.mirrored,
    )?;
    let next_path = work_order_path(&prepared).ok_or("invalid new work order")?;
    if !structurize::build_tool::blueprint_exists(&message.pack, &next_path) {
        return Err("level-one blueprint not found".into());
    }
    let tape = match crate::construction_tape::prepare_order(host, &mut prepared, pos) {
        Ok(corners) => corners,
        Err(error) => { crate::construction_tape::warn(host, &error); None }
    };
    manager.colonies[index] = prepared;

    let creative = player.is_creative(host) == Some(true);
    let inventory = if creative {
        None
    } else {
        Some(
            player
                .entity()
                .capability(host, &mod_api::ENTITY_ITEMS, ())
                .ok_or("player inventory unavailable")?,
        )
    };
    let mut selected = None;
    if let Some(inventory) = &inventory {
        let item = host
            .item_key(&mod_api::Identifier::parse(&state.name).map_err(|e| e.to_string())?)
            .ok_or("hut item unavailable")?;
        for slot in 0..inventory.size(host) {
            if let Some(resource) = inventory.resource(host, slot)
                && resource.item() == item
                && inventory.amount(host, slot) > 0
            {
                if let Some(data) =
                    resource.component(&mod_api::ComponentId::new("minecraft:custom_data").unwrap())
                {
                    let Tag::Compound(data) = data else {
                        return Err("invalid hut item data".into());
                    };
                    if let Some(tag) = data.get(&"colony".into()) {
                        if !matches!(tag, Tag::Int(id) if *id == claim) {
                            return Err("hut item belongs to another colony".into());
                        }
                    }
                }
                selected = Some((slot, resource));
                break;
            }
        }
        if selected.is_none() {
            return Err("hut item is missing".into());
        }
    }
    let data: Compound = [
        ("colony".into(), Tag::Int(claim)),
        ("mirror".into(), Tag::Byte(i8::from(orientation.mirrored))),
        ("pack".into(), Tag::String(message.pack.as_str().into())),
        ("path".into(), Tag::String(message.path.as_str().into())),
    ]
    .into();
    let mut placed = false;
    let result: Result<(), String> = host.transaction(|host, tx| {
        if let Some((slot, resource)) = &selected {
            let inventory = inventory.as_ref().ok_or("player inventory unavailable")?;
            if inventory.extract(host, tx, *slot, resource, 1) != 1 {
                return Err("hut item could not be consumed".into());
            }
        }
        crate::colony_manager::write_level(host, manager)
            .map_err(|e| format!("save colony: {e:?}"))?;
        match level.set_block(
            host,
            pos,
            state_id,
            mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS,
        ) {
            Ok(true) => placed = true,
            Ok(false) => return Err("hut block placement was refused".into()),
            Err(e) => return Err(format!("hut block placement failed: {e:?}")),
        }
        let entity = host
            .block_entity(level, pos)
            .ok_or("hut block entity was not created")?;
        crate::rack::merge_data(host, entity, data.clone())
            .map_err(|e| format!("write hut data: {e:?}"))?;
        let saved = entity
            .data(host)
            .ok_or("hut data unavailable after write")?;
        if !data
            .iter()
            .all(|(key, value)| saved.get(key) == Some(value))
        {
            return Err("hut data did not survive loading".into());
        }
        Ok(())
    });
    if let Err(error) = result {
        if placed {
            let restored = level.set_block(
                host,
                pos,
                old,
                mod_api::BlockUpdateFlags::NEIGHBORS | mod_api::BlockUpdateFlags::CLIENTS,
            );
            if !matches!(restored, Ok(true)) && level.block_state(host, pos) != Some(old) {
                return Err(format!("{error}; restoring the original block also failed"));
            }
        }
        return Err(error);
    }
    crate::construction_tape::place_order(host, Some(level), tape);
    if let Err(error) = crate::build_request::notify_order_created(host, level, claim, pos) {
        let _ = host.messages().console_log("minecolonies", mod_api::ConsoleLevel::Warn, &format!("work order notification: {error}"));
    }
    let _ = player.tell(
        host,
        mod_api::Text::literal("Building registered; build order created"),
    );
    Ok(())
}

pub(crate) fn rotation_from_facing(original: &str, placed: &str) -> Option<i32> {
    let direction = |name| match name {
        "south" => Some(0),
        "west" => Some(1),
        "north" => Some(2),
        "east" => Some(3),
        _ => None,
    };
    Some((4 + direction(placed)? - direction(original)?) % 4)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunk_footprint_includes_negative_and_boundary_chunks() {
        let mut bp = Blueprint::new(17, 1, 17);
        bp.stored_primary_offset = Some(structurize::structurize_blueprint::Pos::new(0, 0, 0));
        assert_eq!(
            chunks([-1, 64, -1], &bp).unwrap(),
            vec![[-1, -1], [-1, 0], [0, -1], [0, 0]]
        );
        assert!(chunks([i32::MAX, 64, 0], &bp).is_err());
    }

    #[test]
    fn java_hut_rotation_is_relative_to_the_original_facing() {
        assert_eq!(rotation_from_facing("east", "west"), Some(2));
        assert_eq!(rotation_from_facing("north", "east"), Some(1));
        assert_eq!(rotation_from_facing("north", "up"), None);
    }
}
