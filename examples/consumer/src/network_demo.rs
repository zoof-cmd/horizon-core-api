use horizon_core_api::network::{self, PayloadId, ToServer};
use horizon_core_api::fabric::{ClientPlayNetworking, ServerPlayNetworking};
use mod_api::{ClientHost, Registrar, Text, VarInt};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

static PING: OnceLock<ToServer<VarInt>> = OnceLock::new();
static SENT: AtomicBool = AtomicBool::new(false);
static PONG: AtomicI32 = AtomicI32::new(0);

pub fn register(r: &mut dyn Registrar) {
    use horizon_core_api::fabric::PayloadTypeRegistry;
    use network::{ByteBufCodecs, PayloadType};
    let mut registry = PayloadTypeRegistry::default();
    let id = PayloadType::new("hca_consumer:counter");
    registry.play_c2s().register(id, ByteBufCodecs::VAR_INT).expect("counter type");
    ServerPlayNetworking::register_global_receiver(&mut registry, id, |n, _| {
        if n < 0 { return Err("negative counter".into()); }
        Ok(())
    }).expect("counter receiver");
    registry.install(r, "1").expect("counter registration");
    let mut channel = horizon_core_api::forge::NetworkRegistry::new_simple_channel(
        "hca_consumer:legacy", "1", |v| v == "1", |v| v == "1",
    ).expect("legacy version");
    channel.message_builder::<bool>(0)
        .encoder(ByteBufCodecs::BOOL.encode)
        .decoder(ByteBufCodecs::BOOL.decode)
        .consumer_main_thread(|_flag, _cx| Ok(()))
        .add().expect("legacy flag");
    channel.install(r).expect("legacy registration");
    network::register(r, "1", |payloads| {
        let pong = ClientPlayNetworking::register_typed_receiver::<VarInt>(payloads, PayloadId("hca_consumer:pong".into()), |value, _| {
            PONG.store(value.0, Ordering::Release);
            Ok(())
        });
        let ping = ServerPlayNetworking::register_typed_receiver::<VarInt>(payloads, PayloadId("hca_consumer:ping".into()), move |value, cx| {
            let next = value.0.checked_add(1).ok_or("ping overflow")?;
            pong.reply(cx, &VarInt(next)).map(drop).map_err(|e| format!("{e:?}"))
        });
        let _ = PING.set(ping);
    });
}

pub fn tick(host: &mut dyn ClientHost) {
    if !SENT.load(Ordering::Acquire) {
        if let Some(ping) = PING.get() {
            if ClientPlayNetworking::send(host, ping, &VarInt(41)).is_ok() { SENT.store(true, Ordering::Release); }
        }
    }
    let value = PONG.swap(0, Ordering::AcqRel);
    if value != 0 {
        let _ = host.chat_line(Text::literal(format!("hca_consumer: pong={value}")));
    }
}
