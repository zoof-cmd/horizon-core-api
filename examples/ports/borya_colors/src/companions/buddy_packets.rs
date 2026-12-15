//! BuddyPackets — network packets for naming screen (S2C) and name submission (C2S).
use horizon_core_api::fabric::{
    ClientPlayNetworking, PayloadTypeRegistry, ServerPlayNetworking,
};
use horizon_core_api::network::{ByteBuf, PacketCodec, StreamCodec};
use mod_api::{Identifier, Packet, Registrar};

const NAMESPACE: &str = "borya_colors";

/// C2S: Player submits a name from the naming screen.
#[derive(Debug, Clone, PartialEq)]
pub struct NamePacket {
    pub value: String,
}

impl Packet for NamePacket {
    fn id(&self) -> Identifier {
        Identifier::new(NAMESPACE, "name")
    }
}

impl StreamCodec for NamePacket {
    fn encode(&self, buf: &mut ByteBuf) {
        buf.write_string_max(96, &self.value);
    }

    fn decode(buf: &mut ByteBuf) -> Result<Self, horizon_core_api::network::PacketError> {
        Ok(Self {
            value: buf.read_string_max(96)?,
        })
    }
}

/// S2C: Server opens/closes the naming screen with a message.
#[derive(Debug, Clone, PartialEq)]
pub struct NamingPacket {
    pub required: bool,
    pub message: String,
}

impl Packet for NamingPacket {
    fn id(&self) -> Identifier {
        Identifier::new(NAMESPACE, "naming")
    }
}

impl StreamCodec for NamingPacket {
    fn encode(&self, buf: &mut ByteBuf) {
        buf.write_bool(self.required);
        buf.write_string_max(160, &self.message);
    }

    fn decode(buf: &mut ByteBuf) -> Result<Self, horizon_core_api::network::PacketError> {
        Ok(Self {
            required: buf.read_bool()?,
            message: buf.read_string_max(160)?,
        })
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    // Register packet codecs
    PayloadTypeRegistry::play_c2s().register(NamePacket::CODEC);
    PayloadTypeRegistry::play_s2c().register(NamingPacket::CODEC);

    // Register global receiver for C2S name packet
    ServerPlayNetworking::register_global_receiver(NamePacket::ID, |packet, context| {
        context.server().execute(move || {
            if let Some(player) = context.player() {
                crate::companions::manager::CompanionManager::confirm_name(player, &packet.value);
            }
        });
    });

    tracing::debug!("borya_colors: BuddyPackets registered");
}