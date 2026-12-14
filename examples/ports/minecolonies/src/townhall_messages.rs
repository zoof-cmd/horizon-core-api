//! Serverbound town-hall messages. Wire fields follow the corresponding Java messages.
use minecolonies_colony::permissions::{Action, Permissions, OWNER_RANK_ID};
use mod_api::{Compound, PayloadCodec, PayloadId, PlayerRef, Registrar, ServerHost, Tag};

#[derive(PayloadCodec)]
struct Rename {
    dimension: String,
    colony_id: i32,
    name: String,
}

#[derive(PayloadCodec)]
struct Permission {
    colony_id: i32,
    enable: bool,
    rank: i32,
    action: String,
    dimension: String,
}

#[derive(PayloadCodec)]
struct PlayerRank {
    colony_id: i32,
    uuid_least: i64,
    uuid_most: i64,
    dimension: String,
    rank: i32,
}

#[derive(PayloadCodec)]
struct AddPlayer {
    colony_id: i32,
    player_name: String,
    dimension: String,
}

#[derive(PayloadCodec)]
struct RemovePlayer {
    colony_id: i32,
    uuid_least: i64,
    uuid_most: i64,
    dimension: String,
}

fn target_uuid(high: i64, low: i64) -> String {
    crate::colony_manager::uuid_string(((high as u64 as u128) << 64) | low as u64 as u128)
}

fn edit<F>(host: &mut dyn ServerHost, player: PlayerRef, dimension: &str, id: i32, f: F) -> Result<(), String>
where F: FnOnce(&mut Compound, &mut Permissions, &str) -> Result<bool, String> {
    // Holder::Level is scoped to the currently active host dimension. Do not
    // use a dimension supplied by the client to select this storage.
    if dimension != host.dimension()
        || player.dimension(host).map(|v| v.to_string()).as_deref() != Some(dimension) {
        return Ok(());
    }
    let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let Some(colony) = manager.colonies.iter_mut().find(|c|
        matches!(c.get(&"id".into()), Some(Tag::Int(n)) if *n == id)) else { return Ok(()) };
    let mut permissions = crate::permissions::read(colony).map_err(|_| "invalid colony permissions")?;
    let actor = crate::colony_manager::uuid_string(player.uuid());
    if f(colony, &mut permissions, &actor)? {
        crate::permissions::write(colony, &permissions).map_err(|_| "encode permissions")?;
        crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))?;
    }
    Ok(())
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut reg = payloads.registrar("1").optional();
    reg.play_to_server_typed::<Rename>(PayloadId("minecolonies:town_hall_rename".into()), |m, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        edit(host, player, &m.dimension, m.colony_id, |colony, permissions, actor| {
            if !permissions.player_has_permission(actor, Action::ManageHuts, false) { return Ok(false); }
            // Java truncates to 24 UTF-16 units when the name exceeds 25.
            let mut name = String::new();
            let units: usize = m.name.encode_utf16().count();
            for ch in m.name.chars() {
                if units > 25 && name.encode_utf16().count() + ch.len_utf16() > 24 { break; }
                name.push(ch);
            }
            colony.insert("name".into(), Tag::String(name.as_str().into()));
            Ok(true)
        })
    });
    reg.play_to_server_typed::<Permission>(PayloadId("minecolonies:permission".into()), |m, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        let Some(action) = Action::from_name(&m.action) else { return Ok(()) };
        edit(host, player, &m.dimension, m.colony_id, |_, permissions, actor| {
            let rank = permissions.rank_of(actor);
            Ok(permissions.alter_permission(rank, m.rank, action, m.enable))
        })
    });
    reg.play_to_server_typed::<PlayerRank>(PayloadId("minecolonies:change_player_rank".into()), |m, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        let target = target_uuid(m.uuid_most, m.uuid_least);
        edit(host, player, &m.dimension, m.colony_id, |_, permissions, actor| {
            if !permissions.player_has_permission(actor, Action::EditPermissions, false)
                || m.rank == OWNER_RANK_ID || permissions.rank(m.rank).is_none()
                || permissions.owner_uuid.as_deref() == Some(target.as_str())
                || !permissions.players.contains_key(&target) {
                return Ok(false);
            }
            Ok(permissions.set_player_rank(&target, m.rank, None))
        })
    });
    reg.play_to_server_typed::<AddPlayer>(PayloadId("minecolonies:add_permission_player".into()), |m, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        let Some(target) = host.players().player_by_name(&m.player_name) else { return Ok(()) };
        let name = target.name(host).unwrap_or_default();
        let uuid = crate::colony_manager::uuid_string(target.uuid());
        edit(host, player, &m.dimension, m.colony_id, |_, permissions, actor| {
            if !permissions.player_has_permission(actor, Action::EditPermissions, false) { return Ok(false); }
            Ok(permissions.add_player_by_name(Some((&uuid, &name)), minecolonies_colony::permissions::NEUTRAL_RANK_ID))
        })
    });
    reg.play_to_server_typed::<RemovePlayer>(PayloadId("minecolonies:remove_permission_player".into()), |m, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        let target = target_uuid(m.uuid_most, m.uuid_least);
        edit(host, player, &m.dimension, m.colony_id, |_, permissions, actor| {
            if actor != target {
                let editor = permissions.rank(permissions.rank_of(actor));
                let target_rank = permissions.players.get(&target).and_then(|p| permissions.rank(p.rank));
                if !permissions.player_has_permission(actor, Action::EditPermissions, false)
                    || !target_rank.is_some_and(|r| r.hostile)
                        && !editor.is_some_and(|r| r.colony_manager) {
                    return Ok(false);
                }
            }
            Ok(permissions.remove_player(&target))
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uuid_fields_keep_java_bit_order() {
        assert_eq!(target_uuid(0x0011223344556677, 0x8899aabbccddeeff_u64 as i64),
            "00112233-4455-6677-8899-aabbccddeeff");
    }

    #[test]
    fn rank_message_decodes_java_least_then_most() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&7_i32.to_be_bytes());
        bytes.extend_from_slice(&0x8899aabbccddeeff_u64.to_be_bytes());
        bytes.extend_from_slice(&0x0011223344556677_u64.to_be_bytes());
        bytes.extend_from_slice(&[3, b'a', b':', b'b']);
        bytes.extend_from_slice(&2_i32.to_be_bytes());
        let message = mod_api::decode_payload::<PlayerRank>(&bytes).unwrap();
        assert_eq!(target_uuid(message.uuid_most, message.uuid_least),
            "00112233-4455-6677-8899-aabbccddeeff");
    }
}
