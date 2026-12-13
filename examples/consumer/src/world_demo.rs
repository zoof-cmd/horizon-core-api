use horizon_core_api::fabric::ServerPlayConnectionEvents;
use horizon_core_api::world::{ItemStackExt, Level, Player};
use mod_api::{ServerHost, Text};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static PLAYER: Mutex<Option<u128>> = Mutex::new(None);
static REPORTED: AtomicBool = AtomicBool::new(false);

pub fn register() {
    ServerPlayConnectionEvents::JOIN.register(|host, uuid, _| {
        *PLAYER.lock().unwrap() = Some(uuid);
        let Some(handle) = host.player(uuid) else { return };
        let player = Player::new(host, handle);
        let held = player.get_main_hand_item();
        if !held.is_empty() {
            println!("hca_consumer: main hand count {}", held.get_count());
        }
    });
}

pub fn tick(host: &mut dyn ServerHost) {
    if REPORTED.load(Ordering::Acquire) { return; }
    let Some(uuid) = *PLAYER.lock().unwrap() else { return };
    let Some(handle) = host.player(uuid) else { return };
    let Some(level) = host.level("minecraft:overworld") else { return };
    let time_available = Level::server(host, level).get_game_time().is_some();
    let player = Player::new(host, handle);
    let creative = player.is_creative() == Some(true);
    let count = player.get_main_hand_item().get_count();
    if time_available && creative && count == 3 {
        REPORTED.store(true, Ordering::Release);
        let _ = host.messages().broadcast(Text::literal("hca_consumer: world-items facade level=ok creative=true count=3"));
    }
}
