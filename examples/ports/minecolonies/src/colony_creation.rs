//! The wire fields and pure checks of Java's `CreateColonyMessage`.
//!
//! Chunk loading is asynchronous; founding finishes on a later level tick.
//!
//! TODO(Library): `ModStateHost::attachments` uses the current dimension's
//! `Holder::Level`; a scoped overworld attachment cannot be accessed from a
//! different dimension. The player attachment is a best-effort ownership
//! index, not a substitute for scanning all levels. TODO(Port): connect
//! WindowTownHallColonyManage and the colony/building managers.

use std::sync::{Arc, Mutex};
use mod_api::{Compound, Tag};

const INITIAL_SIZE: i32 = 4;
const MIN_DISTANCE: i32 = 8 * 16;
const MAX_WAIT_TICKS: u32 = 1200;
type Queue = Arc<Mutex<Vec<ClaimRequest>>>;

pub(crate) struct ClaimRequest {
    level: mod_api::LevelRef,
    player: u128,
    message: CreateColonyMessage,
    hut: mod_api::BlockEntityTypeKey,
    chunks: Vec<[i32; 2]>,
    tickets: Vec<mod_api::ChunkRequestTicket>,
    ticks: u32,
}

/// Java writes a packed BlockPos, followed by a boolean and three UTF strings.
#[derive(Debug, Clone, PartialEq, Eq, mod_api::PayloadCodec)]
pub(crate) struct CreateColonyMessage {
    pub town_hall: i64,
    pub claim: bool,
    pub colony_name: String,
    pub pack_name: String,
    pub path_name: String,
}

impl CreateColonyMessage {
    pub fn position(&self) -> [i32; 3] {
        let packed = self.town_hall;
        [
            (packed >> 38) as i32,
            (packed << 52 >> 52) as i32,
            (packed << 26 >> 38) as i32,
        ]
    }
}

/// `IRangeRestrictedPacket::isInRange`: block positions, including height.
pub(crate) fn in_range(player: [i32; 3], target: [i32; 3]) -> bool {
    let squared: i128 = player
        .iter()
        .zip(target)
        .map(|(&a, b)| {
            let d = i128::from(a) - i128::from(b);
            d * d
        })
        .sum();
    squared <= 15 * 15
}

/// `CreateColonyMessage::onExecute` compares horizontal distance to world spawn.
pub(crate) fn spawn_distance(target: [i32; 3], spawn: [i32; 3]) -> f64 {
    let x = f64::from(target[0]) - f64::from(spawn[0]);
    let z = f64::from(target[2]) - f64::from(spawn[2]);
    (x * x + z * z).sqrt()
}

/// Java's `ChunkDataHelper.canClaimChunksInRange` visits the inclusive square.
pub(crate) fn claim_chunks(target: [i32; 3], radius: i32) -> Vec<[i32; 2]> {
    let [x, _, z] = target;
    let (x, z) = (x.div_euclid(16), z.div_euclid(16));
    let mut chunks = Vec::new();
    for cx in x - radius..=x + radius {
        for cz in z - radius..=z + radius {
            chunks.push([cx, cz]);
        }
    }
    chunks
}

pub(crate) fn register(r: &mut dyn mod_api::Registrar, hut: mod_api::BlockEntityTypeKey,
    controller: mod_api::TicketController, queue: Queue) {
    r.payload_handlers()
        .registrar("1")
        .optional()
        .play_to_server_typed::<CreateColonyMessage>(
            mod_api::PayloadId("minecolonies:create_colony".into()),
            move |message, context| {
                let player = context.player().map_err(|e| format!("{e:?}"))?;
                let host = context.server_host().map_err(|e| format!("{e:?}"))?;
                let Some(pos) = player.entity().position(host) else {
                    return Ok(());
                };
                let player_pos = pos.map(|v| v.floor() as i32);
                let target = message.position();
                if !in_range(player_pos, target) {
                    return Ok(());
                }
                let Some(level) = player.entity().level(host) else {
                    return Ok(());
                };
                if host.dimension_key_id(level.dimension()).as_deref() != Some(host.dimension()) {
                    return Ok(());
                }
                let valid_hut = host.block_entity(level, target)
                    .and_then(|entity| entity.kind(host))
                    == Some(hut);
                if !valid_hut {
                    let _ = player.tell(host, mod_api::Text::translate(
                        "com.minecolonies.coremod.gui.colony.create.notileentity",
                        vec![],
                    ));
                    return Ok(());
                }
                let level_colonies = crate::colony_manager::read_level(host)
                    .map_err(|e| format!("read colony manager: {e:?}"))?;
                let indexed_owner = crate::colony_manager::read_owner(host, player)
                    .map_err(|e| format!("read owner index: {e:?}"))?;
                if level_colonies.has_owner(player.uuid()) || indexed_owner.is_some() {
                    let _ = player.tell(host, mod_api::Text::translate(
                        "com.minecolonies.coremod.gui.colony.create.failed",
                        vec![],
                    ));
                    return Ok(());
                }
                match level_colonies.nearby(target, MIN_DISTANCE) {
                    Ok(Some(name)) => {
                        tell(host, player, "com.minecolonies.coremod.gui.colony.denied.tooclose",
                            vec![mod_api::Text::literal(name)]);
                        return Ok(());
                    }
                    Err(()) => return Err("invalid colony center".into()),
                    Ok(None) => {}
                }
                let mut pending = queue.lock().map_err(|e| format!("{e}"))?;
                if pending.iter().any(|request| request.player == player.uuid()) {
                    return Ok(());
                }
                let chunks = claim_chunks(target, INITIAL_SIZE);
                let mut tickets = Vec::new();
                for &chunk in &chunks {
                    match host.level_request_chunk(level, chunk, controller, true) {
                        Some(ticket) => tickets.push(ticket),
                        None => {
                            for ticket in tickets { host.chunk_request_ticket_release(ticket); }
                            tell(host, player, "com.minecolonies.coremod.gui.colony.create.failed", vec![]);
                            return Ok(());
                        }
                    }
                }
                pending.push(ClaimRequest { level, player: player.uuid(), message, hut, chunks, tickets, ticks: 0 });
                Ok(())
            },
        );
}

fn tell(host: &mut dyn mod_api::ServerHost, player: mod_api::PlayerRef, key: &str, args: Vec<mod_api::Text>) {
    let _ = player.tell(host, mod_api::Text::translate(key, args));
}

fn position_tag(pos: [i32; 3]) -> Compound {
    [("x".into(), Tag::Int(pos[0])), ("y".into(), Tag::Int(pos[1])),
     ("z".into(), Tag::Int(pos[2]))].into()
}

fn finish(host: &mut dyn mod_api::ServerHost, req: &ClaimRequest) -> Result<(), String> {
    use crate::colony_manager as manager;
    let player = host.player(req.player).ok_or("player disconnected")?;
    let level = req.level;
    let pos = req.message.position();
    if player.entity().level(host) != Some(level)
        || !player.entity().position(host).is_some_and(|p| in_range(p.map(|n| n.floor() as i32), pos))
        || host.block_entity(level, pos).and_then(|e| e.kind(host)) != Some(req.hut) {
        return Err("player or town hall moved".into());
    }
    let mut colonies = manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    if colonies.has_owner(req.player) || manager::read_owner(host, player).map_err(|e| format!("{e:?}"))?.is_some() {
        return Err("player already owns a colony".into());
    }
    if let Some(name) = colonies.nearby(pos, MIN_DISTANCE).map_err(|()| "invalid colony center")? {
        tell(host, player, "com.minecolonies.coremod.gui.colony.denied.tooclose", vec![mod_api::Text::literal(name)]);
        return Err("too close".into());
    }
    for &chunk in &req.chunks {
        if manager::read_claim(host, chunk).map_err(|e| format!("{e:?}"))?.is_some() {
            return Err("chunk already claimed".into());
        }
    }
    let id = colonies.next_id().ok_or("invalid or exhausted colony ids")?;
    let dimension = host.dimension_key_id(level.dimension()).ok_or("unknown dimension")?;
    let building: Compound = [
        ("type".into(), Tag::String("minecolonies:townhall".into())),
        ("location".into(), Tag::Compound(position_tag(pos))),
        ("pack".into(), Tag::String(req.message.pack_name.as_str().into())),
        ("path".into(), Tag::String(req.message.path_name.as_str().into())),
    ].into();
    let buildings: Compound = [("buildings".into(), Tag::List(vec![Tag::Compound(building)]))].into();
    let colony: Compound = [
        ("id".into(), Tag::Int(id)),
        ("name".into(), Tag::String(req.message.colony_name.as_str().into())),
        ("dimension".into(), Tag::String(dimension.as_str().into())),
        ("center".into(), Tag::Compound(position_tag(pos))),
        ("ownerid".into(), Tag::String(manager::uuid_string(req.player).as_str().into())),
        ("pack".into(), Tag::String(req.message.pack_name.as_str().into())),
        ("buildingManager".into(), Tag::Compound(buildings)),
    ].into();
    let original = colonies.clone();
    colonies.colonies.push(colony);
    let mut written = Vec::new();
    let result: Result<(), String> = (|| {
        for &chunk in &req.chunks {
            manager::write_claim(host, chunk, id).map_err(|e| format!("{e:?}"))?;
            written.push(chunk);
        }
        manager::write_owner(host, player, manager::OwnedColony { dimension, id })
            .map_err(|e| format!("{e:?}"))?;
        manager::write_level(host, colonies).map_err(|e| format!("{e:?}"))?;
        Ok(())
    })();
    if result.is_err() {
        // Best-effort compensation: report a rollback error instead of silently hiding it.
        for chunk in written {
            if let Err(e) = manager::remove_claim(host, chunk) { eprintln!("minecolonies: claim rollback: {e:?}"); }
        }
        if let Err(e) = manager::remove_owner(host, player) { eprintln!("minecolonies: owner rollback: {e:?}"); }
        if let Err(e) = manager::write_level(host, original) { eprintln!("minecolonies: manager rollback: {e:?}"); }
        return result;
    }
    tell(host, player, "com.minecolonies.coremod.progress.colony_founded", vec![]);
    Ok(())
}

pub(crate) fn tick(host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef, queue: &Queue) {
    if host.dimension_key_id(level.dimension()).as_deref() != Some(host.dimension()) { return; }
    let Ok(mut pending) = queue.lock() else { return };
    let mut i = 0;
    while i < pending.len() {
        if pending[i].level != level { i += 1; continue; }
        pending[i].ticks += 1;
        let mut ready = true;
        let mut failed = pending[i].ticks >= MAX_WAIT_TICKS || host.player(pending[i].player).is_none();
        for &ticket in &pending[i].tickets {
            match host.chunk_request_ticket_state(ticket) {
                Some(mod_api::ChunkTicketState::Ready) => {}
                Some(mod_api::ChunkTicketState::Pending) => ready = false,
                _ => failed = true,
            }
        }
        if !ready && !failed { i += 1; continue; }
        let req = pending.remove(i);
        let result = if failed { Err("chunk loading failed or timed out".into()) } else { finish(host, &req) };
        if let Err(error) = result {
            eprintln!("minecolonies: founding failed: {error}");
            if let Some(player) = host.player(req.player) {
                tell(host, player, "com.minecolonies.coremod.gui.colony.create.failed", vec![]);
            }
        }
        for ticket in req.tickets { host.chunk_request_ticket_release(ticket); }
    }
}

pub(crate) fn unload(host: &mut dyn mod_api::ServerHost, dimension: &str, queue: &Queue) {
    let Ok(mut pending) = queue.lock() else { return };
    let mut i = 0;
    while i < pending.len() {
        if host.dimension_key_id(pending[i].level.dimension()).as_deref() != Some(dimension) { i += 1; continue; }
        for ticket in pending.remove(i).tickets { host.chunk_request_ticket_release(ticket); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_position_sign_extends_each_coordinate() {
        let msg = CreateColonyMessage {
            town_hall: (((-2_i64 & 0x3ffffff) << 38)
                | ((-3_i64 & 0x3ffffff) << 12)
                | (-64_i64 & 0xfff)),
            claim: false,
            colony_name: String::new(),
            pack_name: String::new(),
            path_name: String::new(),
        };
        assert_eq!(msg.position(), [-2, -64, -3]);
    }

    #[test]
    fn packet_range_is_spherical_and_inclusive() {
        assert!(in_range([0, 0, 0], [9, 12, 0]));
        assert!(!in_range([0, 0, 0], [9, 13, 0]));
        assert!(!in_range([i32::MIN, 0, 0], [i32::MAX, 0, 0]));
    }

    #[test]
    fn spawn_distance_ignores_height() {
        assert_eq!(spawn_distance([3, 1000, 4], [0, -64, 0]), 5.0);
    }

    #[test]
    fn claim_square_is_inclusive_and_handles_negative_coordinates() {
        let chunks = claim_chunks([-1, 64, -17], 1);
        assert_eq!(chunks.len(), 9);
        assert_eq!(chunks.first(), Some(&[-2, -3]));
        assert_eq!(chunks.last(), Some(&[0, -1]));
        assert!(chunks.contains(&[-1, -2]));
    }

    #[test]
    fn fields_follow_java_wire_order() {
        let msg = CreateColonyMessage {
            town_hall: 1,
            claim: true,
            colony_name: "A".into(),
            pack_name: "B".into(),
            path_name: "C".into(),
        };
        let bytes = mod_api::encode_payload(&msg, 64).unwrap();
        assert_eq!(bytes, [0, 0, 0, 0, 0, 0, 0, 1, 1, 1, b'A', 1, b'B', 1, b'C']);
        assert_eq!(mod_api::decode_payload::<CreateColonyMessage>(&bytes).unwrap(), msg);
    }
}
