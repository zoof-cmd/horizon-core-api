use horizon_core_api::config::{ConfigType, ConfigValue, ModConfig, ModConfigSpec};
use mod_api::{ClientHost, ServerHost, Text};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

pub static SERVER: LazyLock<(ModConfig, ConfigValue<i32>)> = LazyLock::new(|| {
    let mut builder = ModConfigSpec::builder();
    let value = builder.define_in_range("probe", 7, 0, 100);
    (ModConfig { mod_id: "hca_consumer", kind: ConfigType::SERVER, spec: builder.build() }, value)
});
static LAST: AtomicI32 = AtomicI32::new(i32::MIN);
static SERVER_LAST: AtomicI32 = AtomicI32::new(i32::MIN);
static JOINED: AtomicBool = AtomicBool::new(false);

pub fn join() { JOINED.store(true, Ordering::Release); }

pub fn tick_server(host: &mut dyn ServerHost) {
    if !JOINED.load(Ordering::Acquire) { return; }
    let current = SERVER.1.get();
    if SERVER_LAST.swap(current, Ordering::AcqRel) != current {
        let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: config server server_probe={current}")));
    }
}

pub fn tick(host: &mut dyn ClientHost) {
    // Do not report before the client is in a world.
    if host.clock().is_none() { return; }
    let current = SERVER.1.get();
    if LAST.swap(current, Ordering::AcqRel) != current {
        let _ = host.chat_line(Text::literal(format!("hca_consumer: config client server_probe={current}")));
    }
}
