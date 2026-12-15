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

pub fn register(registrar: &mut dyn Registrar) -> Result<(), String> {
    let mut registry = PayloadTypeRegistry::default();
    for id in C2S {
        let ty = PayloadType::new(id);
        registry.play_c2s().register(ty, RAW)?;
        ServerPlayNetworking::register_global_receiver(&mut registry, ty, |_data, _cx| {
            // TODO: validate and implement group home/wheel/connection handlers.
            Ok(())
        })?;
    }
    for id in S2C {
        let ty = PayloadType::new(id);
        registry.play_s2c().register(ty, RAW)?;
        ClientPlayNetworking::register_global_receiver(&mut registry, ty, |_data, _cx| {
            // TODO: implement client handlers in the relevant feature groups.
            Ok(())
        })?;
    }
    registry.install(registrar, "mcfriend-registration-1")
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
