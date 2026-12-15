use horizon_core_api::fabric::{ClientPlayNetworking, PayloadTypeRegistry, ServerPlayNetworking};
use horizon_core_api::network::{ByteBufError, FriendlyByteBuf, PayloadType, StreamCodec};
use mod_api::Registrar;

// Fabric 1.0.0 ids and directions. These are inert placeholders, not Java wire compatibility.
const C2S: [&str; 5] = [
    "mcfriend:placed_ask",
    "mcfriend:wheel_ask",
    "mcfriend:wheel_pick",
    "mcfriend:world_loaded",
    "mcfriend:borya_window_open",
];
const S2C: [&str; 16] = [
    "mcfriend:paths",
    "mcfriend:route",
    "mcfriend:hold_keys",
    "mcfriend:chisel_mode",
    "mcfriend:trace_mode",
    "mcfriend:box",
    "mcfriend:table_show",
    "mcfriend:placed_marks",
    "mcfriend:home_zones",
    "mcfriend:wheel_show",
    "mcfriend:borya_beds",
    "mcfriend:mine_window_open",
    "mcfriend:borya_window_state",
    "mcfriend:borya_window_figure",
    "mcfriend:borya_window_world",
    "mcfriend:borya_window_beings",
];

fn encode(buf: &mut FriendlyByteBuf, data: &Vec<u8>) -> Result<(), ByteBufError> {
    buf.write_bytes(data);
    Ok(())
}
fn decode(buf: &mut FriendlyByteBuf) -> Result<Vec<u8>, ByteBufError> {
    Ok(buf.read_bytes(buf.remaining())?.to_vec())
}
const RAW: StreamCodec<Vec<u8>> = StreamCodec::new(encode, decode);
static WHEEL_PICK: std::sync::OnceLock<mod_api::ToServer<Vec<u8>>> = std::sync::OnceLock::new();
static WHEEL_ASK: std::sync::OnceLock<mod_api::ToServer<Vec<u8>>> = std::sync::OnceLock::new();
static BORYA_BEDS: std::sync::OnceLock<mod_api::ToClient<Vec<u8>>> = std::sync::OnceLock::new();
static CLIENT_BEDS: std::sync::Mutex<Vec<i64>> = std::sync::Mutex::new(Vec::new());

pub(crate) fn client_beds() -> Vec<i64> {
    CLIENT_BEDS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

fn encode_beds(heads: &[i64]) -> Result<Vec<u8>, String> {
    if heads.len() > 511 {
        return Err("too many Borya beds for one frame".into());
    }
    let mut buf = FriendlyByteBuf::bounded(4096);
    buf.write_var_int(heads.len() as i32);
    for head in heads {
        buf.write_bytes(&head.to_be_bytes());
    }
    buf.finish().map_err(|e| format!("{e:?}"))
}

fn decode_beds(data: Vec<u8>) -> Result<Vec<i64>, String> {
    let mut buf = FriendlyByteBuf::from_bytes(data);
    let count = buf.read_var_int().map_err(|e| format!("{e:?}"))?;
    if !(0..=511).contains(&count) || buf.remaining() != count as usize * 8 {
        return Err("invalid BoryaBeds frame".into());
    }
    let mut heads = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let bytes = buf.read_bytes(8).map_err(|e| format!("{e:?}"))?;
        heads.push(i64::from_be_bytes(
            bytes.try_into().map_err(|_| "invalid bed")?,
        ));
    }
    Ok(heads)
}

pub(crate) fn send_beds(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
    heads: &[i64],
) -> Result<(), String> {
    let token = BORYA_BEDS.get().ok_or("borya_beds not installed")?;
    let bytes = encode_beds(heads)?;
    ServerPlayNetworking::send(host, player, token, &bytes).map_err(|e| format!("{e:?}"))?;
    Ok(())
}

pub fn ask_wheel(host: &mut dyn mod_api::ClientHost) -> Result<(), String> {
    let token = WHEEL_ASK.get().ok_or("wheel_ask not installed")?;
    let target = match host.crosshair_target() {
        Some(mod_api::CrosshairTarget::Block { pos, .. }) => {
            crate::state::pack([pos.x, pos.y, pos.z])
        }
        _ => i64::MIN,
    };
    ClientPlayNetworking::send(host, token, &target.to_be_bytes().to_vec())
        .map_err(|e| format!("{e:?}"))?;
    Ok(())
}

pub fn send_wheel_pick(host: &mut dyn mod_api::ClientHost, data: Vec<u8>) -> Result<(), String> {
    let token = WHEEL_PICK.get().ok_or("wheel_pick not installed")?;
    ClientPlayNetworking::send(host, token, &data).map_err(|e| format!("{e:?}"))?;
    Ok(())
}

pub fn register(registrar: &mut dyn Registrar) -> Result<(), String> {
    horizon_core_api::fabric::ClientPlayConnectionEvents::DISCONNECT.register(|_, _| {
        CLIENT_BEDS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    });
    let mut registry = PayloadTypeRegistry::default();
    let mut marks = None;
    let mut zones = None;
    let mut wheel_show = None;
    let mut borya_beds = None;
    for id in S2C {
        let ty = PayloadType::new(id);
        let endpoint = registry.play_s2c().register(ty, RAW)?;
        if id == "mcfriend:placed_marks" {
            marks = Some(std::sync::Arc::new(endpoint));
        } else if id == "mcfriend:home_zones" {
            zones = Some(std::sync::Arc::new(endpoint));
        } else if id == "mcfriend:wheel_show" {
            wheel_show = Some(std::sync::Arc::new(endpoint));
        } else if id == "mcfriend:borya_beds" {
            borya_beds = Some(endpoint);
        }
        ClientPlayNetworking::register_global_receiver(&mut registry, ty, move |data, cx| {
            if id == "mcfriend:wheel_show" {
                let host = cx.client_host().map_err(|e| format!("{e:?}"))?;
                crate::client_wheel::on_wheel_show(host, &data)?;
            } else if id == "mcfriend:borya_beds" {
                *CLIENT_BEDS.lock().unwrap_or_else(|e| e.into_inner()) = decode_beds(data)?;
            }
            Ok(())
        })?;
    }
    let marks = marks.ok_or("missing placed_marks")?;
    let zones = zones.ok_or("missing home_zones")?;
    let wheel_show = wheel_show.ok_or("missing wheel_show")?;
    let mut wheel_pick = None;
    let mut wheel_ask = None;
    for id in C2S {
        let ty = PayloadType::new(id);
        let endpoint = registry.play_c2s().register(ty, RAW)?;
        if id == "mcfriend:wheel_pick" {
            wheel_pick = Some(endpoint);
        } else if id == "mcfriend:wheel_ask" {
            wheel_ask = Some(endpoint);
        }
        let marks = marks.clone();
        let zones = zones.clone();
        let wheel_show = wheel_show.clone();
        ServerPlayNetworking::register_global_receiver(&mut registry, ty, move |data, cx| {
            match id {
                "mcfriend:wheel_ask" => {
                    if data.len() != 8 {
                        return Err("wheel_ask must contain one long".into());
                    }
                    let player = cx.player().map_err(|e| format!("{e:?}"))?;
                    let looked_at = i64::from_be_bytes(
                        data.as_slice()
                            .try_into()
                            .map_err(|_| "invalid wheel_ask")?,
                    );
                    let (follow, bed) = {
                        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
                        let Some(borya) = crate::borya::nearby_owned(host, player) else {
                            return Ok(());
                        };
                        let bed = resolve_bed(host, player, looked_at)
                            .map(|pos| (crate::state::pack(pos), bed_reason(host, borya, pos)));
                        (crate::borya::follows(host, borya), bed)
                    };
                    let frame = wheel_response(follow, bed)?;
                    wheel_show
                        .token()?
                        .reply(cx, &frame)
                        .map_err(|e| format!("{e:?}"))?;
                }
                "mcfriend:wheel_pick" => {
                    let (choice, bed) = read_wheel_pick(data)?;
                    let player = cx.player().map_err(|e| format!("{e:?}"))?;
                    let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
                    if choice == "кровать" {
                        assign_bed(host, player, bed)?;
                    } else {
                        handle_wheel_pick(host, player, &choice)?;
                    }
                }
                "mcfriend:world_loaded" => {
                    if !data.is_empty() {
                        return Err("world_loaded must be empty".into());
                    }
                    let player = cx.player().map_err(|e| format!("{e:?}"))?;
                    crate::events::world_loaded(player.uuid());
                }
                "mcfriend:placed_ask" => {
                    let mut buf = FriendlyByteBuf::from_bytes(data);
                    let radius = buf
                        .read_var_int()
                        .map_err(|e| format!("{e:?}"))?
                        .clamp(8, 64);
                    if buf.remaining() != 0 {
                        return Err("placed_ask trailing data".into());
                    }
                    let player = cx.player().map_err(|e| format!("{e:?}"))?;
                    let cells = {
                        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
                        let entity = player.entity();
                        if entity.level(host) != host.level(host.dimension()) {
                            return Err("placed_ask level is not current".into());
                        }
                        let pos = entity.position(host).ok_or("player position unavailable")?;
                        let center = pos.map(|n| n.floor() as i32);
                        let state = crate::state::read(host, crate::state::PLACED)
                            .map_err(|e| format!("{e:?}"))?;
                        // Vec<u8> frames are limited to 4096 bytes: 511 longs and a VarInt.
                        crate::state::nearby(&state, center, radius, 511)
                    };
                    let mut response = FriendlyByteBuf::bounded(4096);
                    response.write_var_int(cells.len() as i32);
                    for value in cells {
                        response.write_bytes(&value.to_be_bytes());
                    }
                    let frame = response.finish().map_err(|e| format!("{e:?}"))?;
                    marks
                        .token()?
                        .reply(cx, &frame)
                        .map_err(|e| format!("{e:?}"))?;
                    // TODO(group home): replace empty zones with HomeGuess output.
                    zones
                        .token()?
                        .reply(cx, &vec![0])
                        .map_err(|e| format!("{e:?}"))?;
                }
                _ => { /* TODO(group client): wheel and window handlers. */ }
            }
            Ok(())
        })?;
    }
    registry.install(registrar, "mcfriend-registration-1")?;
    let token = wheel_pick.ok_or("missing wheel_pick")?.token()?.clone();
    let ask_token = wheel_ask.ok_or("missing wheel_ask")?.token()?.clone();
    let bed_token = borya_beds.ok_or("missing borya_beds")?.token()?.clone();
    WHEEL_PICK
        .set(token)
        .map_err(|_| "wheel_pick already installed".to_string())?;
    WHEEL_ASK
        .set(ask_token)
        .map_err(|_| "wheel_ask already installed".to_string())?;
    BORYA_BEDS
        .set(bed_token)
        .map_err(|_| "borya_beds already installed".to_string())?;
    Ok(())
}

fn wheel_response(follow: bool, bed: Option<(i64, &'static str)>) -> Result<Vec<u8>, String> {
    let (id, label) = if follow {
        ("не_ходи", "Можешь не ходить за мной")
    } else {
        ("иди", "Иди за мной")
    };
    let mut buf = FriendlyByteBuf::bounded(4096);
    buf.write_utf("Что попросить у Бори?", 32767)
        .map_err(|e| format!("{e:?}"))?;
    buf.write_var_int(if bed.is_some() { 3 } else { 2 });
    buf.write_utf(id, 32767).map_err(|e| format!("{e:?}"))?;
    buf.write_utf(label, 32767).map_err(|e| format!("{e:?}"))?;
    buf.write_bytes(&[1]);
    buf.write_utf("", 32767).map_err(|e| format!("{e:?}"))?;
    buf.write_utf("", 32767).map_err(|e| format!("{e:?}"))?;
    buf.write_utf("дерево", 32767)
        .map_err(|e| format!("{e:?}"))?;
    buf.write_utf("Добудь дерева", 32767)
        .map_err(|e| format!("{e:?}"))?;
    buf.write_bytes(&[1]);
    buf.write_utf("", 32767).map_err(|e| format!("{e:?}"))?;
    buf.write_utf("Попросить…", 32767)
        .map_err(|e| format!("{e:?}"))?;
    if let Some((_, reason)) = bed {
        buf.write_utf("кровать", 32767)
            .map_err(|e| format!("{e:?}"))?;
        buf.write_utf("Это твоя кровать", 32767)
            .map_err(|e| format!("{e:?}"))?;
        buf.write_bytes(&[u8::from(reason.is_empty())]);
        buf.write_utf(reason, 32767).map_err(|e| format!("{e:?}"))?;
        buf.write_utf("", 32767).map_err(|e| format!("{e:?}"))?;
    }
    buf.write_bytes(&bed.map_or(i64::MIN, |(pos, _)| pos).to_be_bytes());
    buf.finish().map_err(|e| format!("{e:?}"))
}

pub(crate) fn resolve_bed(
    host: &dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
    packed: i64,
) -> Option<[i32; 3]> {
    if packed == i64::MIN {
        return None;
    }
    let pos = crate::state::unpack(packed);
    let eye = player.entity().eye_position(host)?;
    if (0..3)
        .map(|i| (eye[i] - (f64::from(pos[i]) + 0.5)).powi(2))
        .sum::<f64>()
        > 36.0
    {
        return None;
    }
    let level = player.entity().level(host)?;
    if !level.is_loaded(host, pos) {
        return None;
    }
    let value = host.block_state_string(level.block_state(host, pos)?)?;
    let (name, props) = value.split_once('[')?;
    if host.block_in_tag(host.block_key(name)?, "minecraft:beds") != Some(true) {
        return None;
    }
    let parts: Vec<_> = props.trim_end_matches(']').split(',').collect();
    if parts.contains(&"part=head") {
        return Some(pos);
    }
    if !parts.contains(&"part=foot") {
        return None;
    }
    let delta = if parts.contains(&"facing=north") {
        [0, 0, -1]
    } else if parts.contains(&"facing=south") {
        [0, 0, 1]
    } else if parts.contains(&"facing=west") {
        [-1, 0, 0]
    } else if parts.contains(&"facing=east") {
        [1, 0, 0]
    } else {
        return None;
    };
    let head = [
        pos[0].checked_add(delta[0])?,
        pos[1],
        pos[2].checked_add(delta[2])?,
    ];
    if !level.is_loaded(host, head) {
        return None;
    }
    let other = host.block_state_string(level.block_state(host, head)?)?;
    let (other_name, other_props) = other.split_once('[')?;
    if other_name != name
        || !other_props
            .trim_end_matches(']')
            .split(',')
            .any(|p| p == "part=head")
    {
        return None;
    }
    Some(head)
}

fn bed_reason(
    host: &dyn mod_api::ServerHost,
    borya: mod_api::EntityRef,
    bed: [i32; 3],
) -> &'static str {
    let Some(home) = crate::borya::home_memory(host, borya).and_then(|memory| memory.home) else {
        return "Дома нет";
    };
    if !home.contains_bed(bed) {
        return "Кровать не в доме";
    }
    if crate::borya::bed_memory(host, borya).and_then(|memory| memory.head) == Some(bed) {
        return "Она и так его";
    }
    ""
}

fn assign_bed(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
    packed: i64,
) -> Result<(), String> {
    let borya = crate::borya::nearby_owned(host, player).ok_or("Боря не найден")?;
    let bed = resolve_bed(host, player, packed).ok_or("Кровать недоступна")?;
    let reason = bed_reason(host, borya, bed);
    if !reason.is_empty() {
        return Err(reason.into());
    }
    crate::borya::set_bed_memory(
        host,
        borya,
        crate::home::BedMemory {
            head: Some(bed),
            assigned: true,
        },
    )
}

pub(crate) fn handle_wheel_pick(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
    choice: &str,
) -> Result<(), String> {
    let borya = crate::borya::nearby_owned(host, player).ok_or("Боря не найден")?;
    match (choice, crate::borya::follows(host, borya)) {
        ("иди", false) => crate::borya::set_follow(host, borya, true),
        ("не_ходи", true) => crate::borya::set_follow(host, borya, false),
        ("дерево", _) => crate::wood::request_wood(host, player, borya),
        _ => Err("wheel choice unavailable".into()),
    }
}

fn read_wheel_pick(data: Vec<u8>) -> Result<(String, i64), String> {
    let mut buf = FriendlyByteBuf::from_bytes(data);
    let id = buf.read_utf(64).map_err(|e| format!("{e:?}"))?;
    let bed = i64::from_be_bytes(
        buf.read_bytes(8)
            .map_err(|e| format!("{e:?}"))?
            .try_into()
            .map_err(|_| "invalid bed")?,
    );
    if buf.remaining() != 0 {
        return Err("wheel_pick trailing data".into());
    }
    Ok((id, bed))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn borya_beds_frame_checks_length_and_round_trips() {
        let heads = [i64::MIN, 0, i64::MAX];
        let frame = encode_beds(&heads).unwrap();
        assert_eq!(decode_beds(frame.clone()).unwrap(), heads);
        let mut truncated = frame;
        truncated.pop();
        assert!(decode_beds(truncated).is_err());
        assert!(encode_beds(&vec![0; 512]).is_err());
    }

    #[test]
    fn channels_are_unique_and_directional() {
        let mut ids = std::collections::HashSet::new();
        for id in C2S.into_iter().chain(S2C) {
            assert!(id.starts_with("mcfriend:"));
            assert!(ids.insert(id));
        }
        assert_eq!(ids.len(), 21);
    }

    #[test]
    fn raw_frame_round_trips_and_limits_size() {
        let bytes = vec![0, 127, 128, 255];
        assert_eq!(
            RAW.decode_frame(RAW.encode_frame(&bytes).unwrap()).unwrap(),
            bytes
        );
        assert!(RAW.encode_frame(&vec![0; 4097]).is_err());
        assert!(RAW.decode_frame(vec![0; 4097]).is_err());
    }

    #[test]
    fn wheel_options_and_untrusted_picks_are_checked() {
        let show = crate::client_wheel::decode_show(&wheel_response(true, None).unwrap()).unwrap();
        assert_eq!(show.answers[0].id, "не_ходи");
        assert_eq!(show.answers[1].id, "дерево");
        assert_eq!(show.answers[1].folder, "Попросить…");
        assert!(!show.answers[1].disabled);
        assert_eq!(show.bed, i64::MIN);
        let show = crate::client_wheel::decode_show(&wheel_response(false, None).unwrap()).unwrap();
        assert_eq!(show.answers[0].id, "иди");
        let show = crate::client_wheel::decode_show(
            &wheel_response(false, Some((123, "Дома нет"))).unwrap(),
        )
        .unwrap();
        assert_eq!(show.bed, 123);
        assert_eq!(show.answers[2].id, "кровать");
        assert!(show.answers[2].disabled);
        let bytes = crate::client_wheel::encode_pick("иди", i64::MIN);
        assert_eq!(
            read_wheel_pick(bytes.clone()).unwrap(),
            ("иди".into(), i64::MIN)
        );
        let mut invalid = bytes;
        invalid.push(0);
        assert!(read_wheel_pick(invalid).is_err());
    }
}
