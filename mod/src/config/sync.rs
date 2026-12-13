//! One negotiated play packet per registered SERVER schema. No path or file I/O on receive.
use super::{CONFIGS, ConfigArgs, ConfigType, ModConfig, ModConfigEvent};
use crate::network::{self, PayloadCodec, PayloadId, ToClient};
use mod_api::{PayloadDecodeError, PayloadReader, PayloadWriter, Registrar, ServerHost};
use std::sync::{OnceLock, atomic::{AtomicBool, Ordering}};

struct Packet { owner: String, text: String }
const LIMIT: usize = 256 * 1024;
static CHANNEL: OnceLock<ToClient<Packet>> = OnceLock::new();
// The integrated server and its client already share the very same handles.
static HOSTING: AtomicBool = AtomicBool::new(false);

impl PayloadCodec for Packet {
    fn encode(&self, out: &mut PayloadWriter) {
        out.string(&self.owner);
        out.str_within(&self.text, LIMIT);
    }
    fn decode(input: &mut PayloadReader<'_>) -> Result<Self, PayloadDecodeError> {
        Ok(Self { owner: input.string()?, text: input.str_within(LIMIT)?.into() })
    }
    fn schema(_: &mut Vec<std::any::TypeId>) -> u64 {
        mod_api::payload_schema_leaf("horizon_core_api:server_config/1")
    }
}

fn configs() -> Vec<&'static ModConfig> {
    CONFIGS.lock().expect("config registry").iter().copied()
        .filter(|c| c.kind == ConfigType::SERVER).collect()
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let channel = network::register(r, "1", |p| p.optional().play_to_client_typed::<Packet>(
        PayloadId("horizon_core_api:server_config".into()), |packet, _| {
            if HOSTING.load(Ordering::Acquire) { return Ok(()); }
            let Some(config) = configs().into_iter().find(|c| c.mod_id == packet.owner) else { return Ok(()) };
            let reload = config.spec.is_remote();
            let corrected = config.spec.apply_remote(&packet.text).map_err(|e| e.to_string())?;
            let args = ConfigArgs { config, corrected: &corrected };
            if reload { crate::post::<ModConfigEvent::Reloading>(args); }
            else { crate::post::<ModConfigEvent::Loading>(args); }
            Ok(())
        }));
    let _ = CHANNEL.set(channel);
}

pub(crate) fn hosting(active: bool) { HOSTING.store(active, Ordering::Release); }

fn packet(config: &ModConfig) -> Packet {
    Packet { owner: config.mod_id.into(), text: config.spec.to_toml() }
}

pub(crate) fn join(host: &mut dyn ServerHost, uuid: u128) {
    let Some(channel) = CHANNEL.get() else { return };
    let Some(player) = host.player(uuid) else { return };
    for config in configs() {
        if let Err(e) = channel.send(host, player, &packet(config)) {
            eprintln!("Cannot send {}: {e:?}", config.file());
        }
    }
}

pub(crate) fn broadcast(host: &mut dyn ServerHost, config: &ModConfig) {
    if config.kind != ConfigType::SERVER { return; }
    let Some(channel) = CHANNEL.get() else { return };
    if let Err(e) = channel.send_to_all(host, &packet(config)) {
        eprintln!("Cannot broadcast {}: {e:?}", config.file());
    }
}

pub(crate) fn logout() {
    for config in configs() {
        if config.spec.is_remote() {
            crate::post::<ModConfigEvent::Unloading>(ConfigArgs { config, corrected: &[] });
            config.spec.disconnect();
        }
    }
}
