use horizon_core_api::fabric::ServerPlayConnectionEvents;
use horizon_core_api::world::{ItemStackExt, Player};

pub fn register() {
    ServerPlayConnectionEvents::JOIN.register(|host, uuid, _| {
        let Some(handle) = host.player(uuid) else { return };
        let player = Player::new(host, handle);
        let held = player.get_main_hand_item();
        if !held.is_empty() {
            println!("hca_consumer: main hand count {}", held.get_count());
        }
    });
}
