//! BuildToolPlacementMessage fields and strict server-side validation.
use std::sync::OnceLock;
use structurize_blueprint::{Mirror, Rotation, RotationMirror};

const LIST_REQUEST: &str = "structurize:build_tool_list";
const LIST_REPLY: &str = "structurize:build_tool_list_reply";
const PLACE_REQUEST: &str = "structurize:build_tool_placement";
const PREVIEW_REQUEST: &str = "structurize:build_tool_preview";
const PREVIEW_REPLY: &str = "structurize:build_tool_preview_reply";
const PAGE_SIZE: usize = 3;
static LIST_SEND: OnceLock<mod_api::ToClient<BlueprintPage>> = OnceLock::new();
static PREVIEW_SEND: OnceLock<mod_api::ToClient<BlueprintBounds>> = OnceLock::new();

/// MineColonies' special hut handling, installed by that mod during registration.
pub type BuildingHandler = fn(
    &mut dyn mod_api::ServerHost,
    mod_api::PlayerRef,
    &BuildToolPlacementMessage,
    structurize_blueprint::Blueprint,
) -> Result<(), String>;
static BUILDING_HANDLER: OnceLock<BuildingHandler> = OnceLock::new();

/// Register the colony placement adapter once. A duplicate is refused.
pub fn register_building_handler(handler: BuildingHandler) -> Result<(), &'static str> {
    match BUILDING_HANDLER.set(handler) {
        Ok(()) => Ok(()),
        Err(handler)
            if BUILDING_HANDLER
                .get()
                .is_some_and(|old| std::ptr::fn_addr_eq(*old, handler)) =>
        {
            Ok(())
        }
        Err(_) => Err("building handler already registered"),
    }
}

/// Whether a blueprint is present in the current server resource snapshot.
pub fn blueprint_exists(pack: &str, path: &str) -> bool {
    crate::packs::snapshot().is_some_and(|packs| packs.blueprint_data(pack, path).is_some())
}

/// Load and migrate a blueprint from the current server resource snapshot.
pub fn load_blueprint(
    host: &mut dyn mod_api::ServerHost,
    pack: &str,
    path: &str,
) -> Result<structurize_blueprint::Blueprint, String> {
    let mut blueprint = crate::packs::snapshot()
        .and_then(|packs| packs.blueprint(pack, path))
        .ok_or("blueprint not found")?;
    crate::migration::upgrade(host, &mut blueprint)?;
    Ok(blueprint)
}

/// Load and orient a server-owned blueprint and return its inclusive world corners.
pub fn blueprint_corners(
    host: &mut dyn mod_api::ServerHost,
    pack: &str,
    path: &str,
    anchor: [i32; 3],
    orientation: RotationMirror,
) -> Result<([i32; 3], [i32; 3]), String> {
    let mut blueprint = crate::packs::snapshot()
        .and_then(|packs| packs.blueprint(pack, path))
        .ok_or("blueprint not found")?;
    crate::migration::upgrade(host, &mut blueprint)?;
    blueprint.set_rotation_mirror(orientation);
    let offset = blueprint.primary_offset();
    let (x, y, z) = blueprint.size();
    let size = [x, y, z];
    let offsets = [offset.x, offset.y, offset.z];
    let mut first = [0; 3];
    let mut last = [0; 3];
    for axis in 0..3 {
        if size[axis] == 0 || offsets[axis] < 0 || offsets[axis] >= i32::from(size[axis]) {
            return Err("invalid blueprint bounds".into());
        }
        first[axis] = anchor[axis].checked_sub(offsets[axis]).ok_or("blueprint bounds overflow")?;
        last[axis] = first[axis].checked_add(i32::from(size[axis]) - 1).ok_or("blueprint bounds overflow")?;
    }
    Ok((first, last))
}

/// Scan a server-owned blueprint against the current world for build-window resources.
pub fn blueprint_requirements(
    host: &mut dyn mod_api::ServerHost,
    level: mod_api::LevelRef,
    pack: &str,
    path: &str,
    anchor: [i32; 3],
    orientation: RotationMirror,
) -> Result<Vec<structurize_placement::ItemStack>, String> {
    let mut blueprint = crate::packs::snapshot()
        .and_then(|packs| packs.blueprint(pack, path))
        .ok_or("blueprint not found")?;
    crate::migration::upgrade(host, &mut blueprint)?;
    blueprint.set_rotation_mirror(orientation);
    crate::placement::requirements(host, level, &blueprint, structurize_blueprint::Pos::new(anchor[0], anchor[1], anchor[2]))
}

fn within_interaction_range(player: [f64; 3], pos: [i32; 3]) -> bool {
    if player.iter().any(|v| !v.is_finite()) {
        return false;
    }
    player
        .into_iter()
        .zip(pos)
        .map(|(a, b)| {
            let d = i128::from(a.floor() as i32) - i128::from(b);
            d * d
        })
        .sum::<i128>()
        <= 15 * 15
}

/// Complete-mode paste for a colony handler, only for a creative player.
pub fn paste_complete(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
    message: &BuildToolPlacementMessage,
    blueprint: structurize_blueprint::Blueprint,
) -> Result<(), String> {
    if message.kind != 0 || player.is_creative(host) != Some(true) {
        return Err("complete paste requires creative mode".into());
    }
    let level = player
        .entity()
        .level(host)
        .ok_or("player level unavailable")?;
    if level.dimension().id(host).as_deref() != Some(host.dimension()) {
        return Err("player is in another dimension".into());
    }
    let [x, y, z] = message.pos();
    crate::placement::place(
        host,
        level,
        blueprint,
        structurize_blueprint::Pos::new(x, y, z),
        message.orientation().ok_or("invalid orientation")?,
        false,
    )
}

#[derive(Clone, Debug, mod_api::PayloadCodec)]
pub(crate) struct BlueprintPageRequest {
    pub pack: String,
    pub folder: String,
    pub page: i32,
}

#[derive(Clone, Debug, mod_api::PayloadCodec)]
pub(crate) struct BlueprintPage {
    pub pack: String,
    pub folder: String,
    pub page: i32,
    pub pages: i32,
    pub entries: Vec<String>,
}

#[derive(Clone, Debug, mod_api::PayloadCodec)]
pub(crate) struct BlueprintBoundsRequest {
    pub pack: String,
    pub path: String,
}

#[derive(Clone, Debug, mod_api::PayloadCodec)]
pub(crate) struct BlueprintBounds {
    pub pack: String,
    pub path: String,
    pub sx: i32,
    pub sy: i32,
    pub sz: i32,
    pub ax: i32,
    pub ay: i32,
    pub az: i32,
}

fn folder_entries(paths: &[String], folder: &str) -> Option<Vec<String>> {
    if !folder.is_empty()
        && (!folder.ends_with('/')
            || folder.contains('\\')
            || folder[..folder.len() - 1]
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == ".."))
    {
        return None;
    }
    let mut entries = std::collections::BTreeSet::new();
    for path in paths {
        let Some(relative) = path.strip_prefix(folder) else {
            continue;
        };
        if let Some((child, _)) = relative.split_once('/') {
            entries.insert(format!("{child}/"));
        } else if !relative.is_empty() {
            entries.insert(relative.to_owned());
        }
    }
    Some(entries.into_iter().collect())
}

fn page(
    packs: &crate::packs::ResourcePacks,
    pack: &str,
    folder: &str,
    page: i32,
) -> Option<BlueprintPage> {
    if page < 0 || pack.len() > 256 {
        return None;
    }
    if folder.len() > 2048 {
        return None;
    }
    let entries: Vec<String> = if pack.is_empty() {
        if !folder.is_empty() {
            return None;
        }
        packs.registry.packs.keys().cloned().collect()
    } else {
        if !packs.registry.has_pack(pack) {
            return None;
        }
        folder_entries(packs.blueprint_paths(pack), folder)?
    };
    let pages = entries.len().div_ceil(PAGE_SIZE).max(1);
    let page = usize::try_from(page).ok()?;
    if page >= pages {
        return None;
    }
    Some(BlueprintPage {
        pack: pack.to_owned(),
        folder: folder.to_owned(),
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
        |message, _| crate::build_tool_client::receive(message),
    );
    let _ = LIST_SEND.set(token);
    let preview_token = reg.play_to_client_typed::<BlueprintBounds>(
        mod_api::PayloadId(PREVIEW_REPLY.into()),
        |message, _| crate::build_tool_client::receive_bounds(message),
    );
    let _ = PREVIEW_SEND.set(preview_token);
    reg.play_to_server_typed::<BlueprintPageRequest>(
        mod_api::PayloadId(LIST_REQUEST.into()),
        |message, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let Some(packs) = crate::packs::snapshot() else {
                return Ok(());
            };
            let Some(reply) = page(&packs, &message.pack, &message.folder, message.page) else {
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
            if !message.valid() {
                return Ok(());
            }
            if message.kind == 2
                && !player
                    .entity()
                    .position(host)
                    .is_some_and(|pos| within_interaction_range(pos, message.pos()))
            {
                return Ok(());
            }
            if message.kind != 2 && player.is_creative(host) != Some(true) {
                return Ok(());
            }
            let Some(packs) = crate::packs::snapshot() else {
                return Ok(());
            };
            let Some(blueprint) = packs.blueprint(&message.pack, &message.path) else {
                return Ok(());
            };
            if blueprint.volume() == 0 || blueprint.volume() > 100_000 {
                return Ok(());
            }
            // TODO(Library) build_tool::register: MineColonies hut anchors need
            // their special creative handler to register and complete the building.
            let hut = blueprint
                .palette
                .iter()
                .any(|state| state.name.starts_with("minecolonies:blockhut"));
            if message.kind == 2 || hut {
                if message.kind == 2 && message.handler_id != "minecolonies" {
                    return Ok(());
                }
                let mut blueprint = blueprint;
                if let Err(error) = crate::migration::upgrade(host, &mut blueprint) {
                    let _ =
                        player.tell(host, mod_api::Text::literal(format!("Build tool: {error}")));
                    return Ok(());
                }
                let result = match BUILDING_HANDLER.get() {
                    Some(handler) => handler(host, player, &message, blueprint),
                    None => Err("MineColonies building handler is unavailable".into()),
                };
                if let Err(error) = result {
                    let _ =
                        player.tell(host, mod_api::Text::literal(format!("Build tool: {error}")));
                }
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
    reg.play_to_server_typed::<BlueprintBoundsRequest>(
        mod_api::PayloadId(PREVIEW_REQUEST.into()),
        |message, cx| {
            if message.pack.len() > 256 || message.path.len() > 2048 {
                return Ok(());
            }
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let Some(packs) = crate::packs::snapshot() else {
                return Ok(());
            };
            let Some(blueprint) = packs.blueprint(&message.pack, &message.path) else {
                return Ok(());
            };
            let (sx, sy, sz) = blueprint.size();
            if sx == 0 || sy == 0 || sz == 0 || blueprint.volume() > 100_000 {
                return Ok(());
            }
            let offset = blueprint.primary_offset();
            let reply = BlueprintBounds {
                pack: message.pack,
                path: message.path,
                sx: sx.into(),
                sy: sy.into(),
                sz: sz.into(),
                ax: offset.x,
                ay: offset.y,
                az: offset.z,
            };
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            if let Some(token) = PREVIEW_SEND.get() {
                let _ = token.send(host, player, &reply);
            }
            Ok(())
        },
    );
}

/// Java writes enum ordinals as i32, three UTF strings, packed BlockPos, then
/// Rotation and Mirror ordinals. This type preserves that order.
#[derive(Clone, Debug, PartialEq, Eq, mod_api::PayloadCodec)]
pub struct BuildToolPlacementMessage {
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
    pub fn orientation(&self) -> Option<RotationMirror> {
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

    pub fn pos(&self) -> [i32; 3] {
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
    fn catalogue_lists_immediate_children_without_path_traversal() {
        let paths = vec![
            "huts/builder1.blueprint".into(),
            "huts/builder2.blueprint".into(),
            "huts/small/well.blueprint".into(),
            "other/a.blueprint".into(),
        ];
        assert_eq!(folder_entries(&paths, "").unwrap(), vec!["huts/", "other/"]);
        assert_eq!(
            folder_entries(&paths, "huts/").unwrap(),
            vec!["builder1.blueprint", "builder2.blueprint", "small/"]
        );
        assert!(folder_entries(&paths, "../").is_none());
        assert!(folder_entries(&paths, "huts//").is_none());
        assert!(folder_entries(&paths, "huts").is_none());
        let packs = crate::packs::ResourcePacks::default();
        assert!(page(&packs, "", "", -1).is_none());
        assert!(page(&packs, "", "../", 0).is_none());
        assert!(page(&packs, "unknown", "", 0).is_none());
        let empty = page(&packs, "", "", 0).unwrap();
        assert_eq!((empty.page, empty.pages, empty.entries.len()), (0, 1, 0));
    }

    #[test]
    fn survival_rejects_distant_and_nonfinite_players() {
        assert!(within_interaction_range([0.0, 64.0, 0.0], [15, 64, 0]));
        assert!(!within_interaction_range([0.0, 64.0, 0.0], [16, 64, 0]));
        assert!(!within_interaction_range([f64::NAN, 64.0, 0.0], [0, 64, 0]));
    }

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
        assert_eq!(
            BuildToolPlacementMessage {
                mirror: 1,
                rotation: 0,
                ..decoded.clone()
            }
            .orientation(),
            Some(RotationMirror::new(Rotation::Clockwise180, true)),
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
