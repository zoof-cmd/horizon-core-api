//! Naming packets. Types and receivers are installed together per mod.
use horizon_core_api::fabric::{ClientPlayNetworking, PayloadTypeRegistry, ServerPlayNetworking};
use horizon_core_api::network::{ByteBufError, FriendlyByteBuf, PayloadType, StreamCodec};
use horizon_core_api::pure::payload::Endpoint;
use mod_api::{ClientHost, PlayerRef, Registrar, ServerHost, ToClient, ToServer};
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamePacket {
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamingPacket {
    pub required: bool,
    pub message: String,
}

const NAME: PayloadType<NamePacket> = PayloadType::new("borya_colors:name");
const NAMING: PayloadType<NamingPacket> = PayloadType::new("borya_colors:naming");

fn encode_name(buf: &mut FriendlyByteBuf, packet: &NamePacket) -> Result<(), ByteBufError> {
    buf.write_utf(&packet.value, 96)
}
fn decode_name(buf: &mut FriendlyByteBuf) -> Result<NamePacket, ByteBufError> {
    Ok(NamePacket {
        value: buf.read_utf(96)?,
    })
}
fn encode_naming(buf: &mut FriendlyByteBuf, packet: &NamingPacket) -> Result<(), ByteBufError> {
    buf.write_bytes(&[u8::from(packet.required)]);
    buf.write_utf(&packet.message, 160)
}
fn decode_naming(buf: &mut FriendlyByteBuf) -> Result<NamingPacket, ByteBufError> {
    Ok(NamingPacket {
        required: buf.read_bytes(1)?[0] != 0,
        message: buf.read_utf(160)?,
    })
}

const NAME_CODEC: StreamCodec<NamePacket> = StreamCodec::new(encode_name, decode_name);
const NAMING_CODEC: StreamCodec<NamingPacket> = StreamCodec::new(encode_naming, decode_naming);

static NAMING_ENDPOINT: OnceLock<Endpoint<NamingPacket, ToClient<Vec<u8>>>> = OnceLock::new();
static NAME_ENDPOINT: OnceLock<Endpoint<NamePacket, ToServer<Vec<u8>>>> = OnceLock::new();
static LAST_NAMING: Mutex<Option<NamingPacket>> = Mutex::new(None);

/// Most recent server naming state, for the client screen.
pub fn take_naming() -> Option<NamingPacket> {
    LAST_NAMING.lock().unwrap_or_else(|e| e.into_inner()).take()
}

pub fn send_naming(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    packet: NamingPacket,
) -> Result<(), String> {
    let endpoint = NAMING_ENDPOINT
        .get()
        .ok_or("naming endpoint not installed")?;
    ServerPlayNetworking::send_frame(host, player, endpoint, &packet)?;
    Ok(())
}

pub fn send_name(host: &mut dyn ClientHost, name: String) -> Result<(), String> {
    let endpoint = NAME_ENDPOINT.get().ok_or("name endpoint not installed")?;
    ClientPlayNetworking::send_frame(host, endpoint, &NamePacket { value: name })?;
    Ok(())
}

pub fn register(registrar: &mut dyn Registrar) -> Result<(), String> {
    let mut registry = PayloadTypeRegistry::default();
    let name = registry.play_c2s().register(NAME, NAME_CODEC)?;
    let naming = registry.play_s2c().register(NAMING, NAMING_CODEC)?;
    ServerPlayNetworking::register_global_receiver(&mut registry, NAME, |packet, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        crate::companions::manager::confirm_name(host, player, &packet.value);
        Ok(())
    })?;
    ClientPlayNetworking::register_global_receiver(&mut registry, NAMING, |packet, _cx| {
        // TODO(port): consume this state in the client naming screen.
        *LAST_NAMING.lock().unwrap_or_else(|e| e.into_inner()) = Some(packet);
        Ok(())
    })?;
    registry.install(registrar, "1")?;
    NAMING_ENDPOINT
        .set(naming)
        .map_err(|_| "naming endpoint already installed")?;
    NAME_ENDPOINT
        .set(name)
        .map_err(|_| "name endpoint already installed")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_roundtrip_and_bounds() {
        let name = NamePacket {
            value: "Боря".into(),
        };
        assert_eq!(
            NAME_CODEC
                .decode_frame(NAME_CODEC.encode_frame(&name).unwrap())
                .unwrap(),
            name
        );
        let naming = NamingPacket {
            required: true,
            message: "choose".into(),
        };
        assert_eq!(
            NAMING_CODEC
                .decode_frame(NAMING_CODEC.encode_frame(&naming).unwrap())
                .unwrap(),
            naming
        );
        let long = NamePacket {
            value: "x".repeat(97),
        };
        assert!(NAME_CODEC.encode_frame(&long).is_err());
    }
}
