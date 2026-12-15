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

pub fn send_wheel_pick(host: &mut dyn mod_api::ClientHost, data: Vec<u8>) -> Result<(), String> {
    let token = WHEEL_PICK.get().ok_or("wheel_pick not installed")?;
    ClientPlayNetworking::send(host, token, &data).map_err(|e| format!("{e:?}"))?;
    Ok(())
}

pub fn register(registrar: &mut dyn Registrar) -> Result<(), String> {
    let mut registry = PayloadTypeRegistry::default();
    let mut marks = None;
    let mut zones = None;
    for id in S2C {
        let ty = PayloadType::new(id);
        let endpoint = registry.play_s2c().register(ty, RAW)?;
        if id == "mcfriend:placed_marks" {
            marks = Some(std::sync::Arc::new(endpoint));
        } else if id == "mcfriend:home_zones" {
            zones = Some(std::sync::Arc::new(endpoint));
        }
        ClientPlayNetworking::register_global_receiver(&mut registry, ty, move |data, cx| {
            if id == "mcfriend:wheel_show" {
                let host = cx.client_host().map_err(|e| format!("{e:?}"))?;
                crate::client_wheel::on_wheel_show(host, &data)?;
            }
            Ok(())
        })?;
    }
    let marks = marks.ok_or("missing placed_marks")?;
    let zones = zones.ok_or("missing home_zones")?;
    let mut wheel_pick = None;
    for id in C2S {
        let ty = PayloadType::new(id);
        let endpoint = registry.play_c2s().register(ty, RAW)?;
        if id == "mcfriend:wheel_pick" {
            wheel_pick = Some(endpoint);
        }
        let marks = marks.clone();
        let zones = zones.clone();
        ServerPlayNetworking::register_global_receiver(&mut registry, ty, move |data, cx| {
            match id {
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
    WHEEL_PICK
        .set(token)
        .map_err(|_| "wheel_pick already installed".to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
