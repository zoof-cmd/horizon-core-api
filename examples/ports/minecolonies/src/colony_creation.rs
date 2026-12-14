//! The wire fields and pure checks of Java's `CreateColonyMessage`.
//!
//! The server handler currently fails closed: founding is not available until
//! chunk claims, building creation and cross-dimension ownership are implemented.
//!
//! TODO(Library): `ModStateHost::attachments` uses the current dimension's
//! `Holder::Level`; a scoped overworld attachment cannot be accessed from a
//! different dimension. The player attachment is a best-effort ownership
//! index, not a substitute for scanning all levels. TODO(Port): connect
//! WindowTownHallColonyManage and the colony/building managers.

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

pub(crate) fn register(r: &mut dyn mod_api::Registrar, hut: mod_api::BlockEntityTypeKey) {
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
                // TODO(Port): validate spawn/config/claims and create the colony,
                // town-hall building and their links atomically before reporting success.
                // TODO(Library): cross-level attachment reads are required for owner checks.
                let _ = player.tell(host, mod_api::Text::translate(
                    "com.minecolonies.coremod.gui.colony.create.failed",
                    vec![],
                ));
                Ok(())
            },
        );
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
