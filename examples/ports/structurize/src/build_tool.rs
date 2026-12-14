//! BuildToolPlacementMessage fields and strict server-side validation.
use std::sync::OnceLock;
use structurize_blueprint::{Mirror, Rotation, RotationMirror};

const LIST_REQUEST: &str = "structurize:build_tool_list";
const LIST_REPLY: &str = "structurize:build_tool_list_reply";
const PLACE_REQUEST: &str = "structurize:build_tool_placement";
const PAGE_SIZE: usize = 8;
static LIST_SEND: OnceLock<mod_api::ToClient<BlueprintPage>> = OnceLock::new();

#[derive(Clone, Debug, mod_api::PayloadCodec)]
struct BlueprintPageRequest {
    pack: String,
    page: i32,
}

#[derive(Clone, Debug, mod_api::PayloadCodec)]
struct BlueprintPage {
    pack: String,
    page: i32,
    pages: i32,
    entries: Vec<String>,
}

fn page(packs: &crate::packs::ResourcePacks, pack: &str, page: i32) -> Option<BlueprintPage> {
    if page < 0 || pack.len() > 256 {
        return None;
    }
    let entries: Vec<String> = if pack.is_empty() {
        packs.registry.packs.keys().cloned().collect()
    } else {
        if !packs.registry.has_pack(pack) {
            return None;
        }
        packs.blueprint_paths(pack)
    };
    let pages = entries.len().div_ceil(PAGE_SIZE).max(1);
    let page = usize::try_from(page).ok()?;
    if page >= pages {
        return None;
    }
    Some(BlueprintPage {
        pack: pack.to_owned(),
        page: i32::try_from(page).ok()?,
        pages: i32::try_from(pages).ok()?,
        entries: entries
            .into_iter()
            .skip(page * PAGE_SIZE)
            .take(PAGE_SIZE)
            .collect(),
    })
}

pub(crate) fn register(r: &mut dyn mod_api::Registrar) {
    let mut payloads = r.payload_handlers();
    let mut reg = payloads.registrar("1").optional();
    let token = reg.play_to_client_typed::<BlueprintPage>(
        mod_api::PayloadId(LIST_REPLY.into()),
        |_message, _| Ok(()),
    );
    let _ = LIST_SEND.set(token);
    reg.play_to_server_typed::<BlueprintPageRequest>(
        mod_api::PayloadId(LIST_REQUEST.into()),
        |message, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let Some(packs) = crate::packs::snapshot() else {
                return Ok(());
            };
            let Some(reply) = page(&packs, &message.pack, message.page) else {
                return Ok(());
            };
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            if let Some(token) = LIST_SEND.get() {
                let _ = token.send(host, player, &reply);
            }
            Ok(())
        },
    );
    reg.play_to_server_typed::<BuildToolPlacementMessage>(
        mod_api::PayloadId(PLACE_REQUEST.into()),
        |message, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            if !message.valid() || message.kind == 2 || player.is_creative(host) != Some(true) {
                return Ok(());
            }
            let Some(packs) = crate::packs::snapshot() else {
                return Ok(());
            };
            let Some(blueprint) = packs.blueprint(&message.pack, &message.path) else {
                return Ok(());
            };
            // TODO(Library) build_tool::register: MineColonies hut anchors need
            // their special creative handler to register and complete the building.
            let anchor = blueprint.primary_offset();
            let hut = u16::try_from(anchor.x)
                .ok()
                .zip(u16::try_from(anchor.y).ok())
                .zip(u16::try_from(anchor.z).ok())
                .and_then(|((x, y), z)| blueprint.block_at(x, y, z))
                .is_some_and(|state| state.name.starts_with("minecolonies:blockhut"));
            if hut {
                let _ = player.tell(
                    host,
                    mod_api::Text::literal(
                        "Creative building placement is not yet supported for colony huts",
                    ),
                );
                return Ok(());
            }
            let Some(level) = player.entity().level(host) else {
                return Ok(());
            };
            if level.dimension().id(host).as_deref() != Some(host.dimension()) {
                return Ok(());
            }
            let [x, y, z] = message.pos();
            if let Err(error) = crate::placement::place(
                host,
                level,
                blueprint,
                structurize_blueprint::Pos::new(x, y, z),
                message.orientation().expect("validated"),
                message.kind == 1,
            ) {
                let _ = player.tell(host, mod_api::Text::literal(format!("Build tool: {error}")));
            }
            Ok(())
        },
    );
}

/// Java writes enum ordinals as i32, three UTF strings, packed BlockPos, then
/// Rotation and Mirror ordinals. This type preserves that order.
#[derive(Clone, Debug, PartialEq, Eq, mod_api::PayloadCodec)]
pub(crate) struct BuildToolPlacementMessage {
    pub kind: i32,
    pub handler_id: String,
    pub pack: String,
    pub path: String,
    pub position: i64,
    pub rotation: i32,
    pub mirror: i32,
}

impl BuildToolPlacementMessage {
    /// Java `RotationMirror.of`: mirror first, then rotate.
    pub(crate) fn orientation(&self) -> Option<RotationMirror> {
        let rotation = match self.rotation {
            0 => Rotation::None,
            1 => Rotation::Clockwise90,
            2 => Rotation::Clockwise180,
            3 => Rotation::CounterClockwise90,
            _ => return None,
        };
        let mirror = match self.mirror {
            0 => Mirror::None,
            1 => Mirror::LeftRight,
            2 => Mirror::FrontBack,
            _ => return None,
        };
        Some(RotationMirror::NONE.mirrorate(mirror).rotate(rotation))
    }

    pub(crate) fn pos(&self) -> [i32; 3] {
        let p = self.position;
        [
            (p >> 38) as i32,
            (p << 52 >> 52) as i32,
            (p << 26 >> 38) as i32,
        ]
    }

    pub(crate) fn valid(&self) -> bool {
        (0..=2).contains(&self.kind)
            && self.orientation().is_some()
            && self.handler_id.len() <= 256
            && self.pack.len() <= 256
            && self.path.len() <= 2048
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_packet_roundtrip_and_validation() {
        let message = BuildToolPlacementMessage {
            kind: 2,
            handler_id: "survival".into(),
            pack: "Oak".into(),
            path: "huts/builder1.blueprint".into(),
            position: -1,
            rotation: 3,
            mirror: 2,
        };
        let bytes = mod_api::encode_payload(&message, 4096).unwrap();
        let mut java = vec![0, 0, 0, 2, 8];
        java.extend_from_slice(b"survival");
        java.push(3);
        java.extend_from_slice(b"Oak");
        java.push(message.path.len() as u8);
        java.extend_from_slice(message.path.as_bytes());
        java.extend_from_slice(&(-1_i64).to_be_bytes());
        java.extend_from_slice(&3_i32.to_be_bytes());
        java.extend_from_slice(&2_i32.to_be_bytes());
        assert_eq!(bytes, java);
        let decoded: BuildToolPlacementMessage = mod_api::decode_payload(&bytes).unwrap();
        assert_eq!(decoded, message);
        assert_eq!(decoded.pos(), [-1, -1, -1]);
        assert!(decoded.valid());
        assert!(
            BuildToolPlacementMessage {
                mirror: 1,
                ..decoded.clone()
            }
            .valid()
        );
        assert!(
            !BuildToolPlacementMessage {
                mirror: 3,
                ..decoded.clone()
            }
            .valid()
        );
        assert!(
            !BuildToolPlacementMessage {
                kind: 3,
                ..decoded.clone()
            }
            .valid()
        );
        assert!(
            !BuildToolPlacementMessage {
                rotation: -1,
                ..decoded
            }
            .valid()
        );
    }
}
