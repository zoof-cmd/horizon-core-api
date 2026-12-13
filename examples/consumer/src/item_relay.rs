//! Place a diamond block at 174 150 164 in the Overworld, between two chests.
//! Removing the marker stops the relay; the existing two-chest test is independent.
use horizon_core_api::fabric::{ItemStorage, ServerTickEvents, StorageUtil, Transaction};
use mod_api::{Direction, ServerHost};

pub fn register() {
    ServerTickEvents::END_SERVER_TICK.register(tick);
}

fn tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level("minecraft:overworld") else { return; };
    if !level.game_time(host).is_some_and(|time| time % 20 == 0) { return; }
    let [x, y, z] = [174, 150, 164];
    let Some(marker) = host.block_key("minecraft:diamond_block") else { return; };
    if level.block(host, [x, y, z]) != Some(marker) { return; }
    let Some(from) = ItemStorage::SIDED.find(host, level, [x, y + 1, z], Some(Direction::Down)) else { return; };
    let Some(to) = ItemStorage::SIDED.find(host, level, [x, y - 1, z], Some(Direction::Up)) else { return; };
    let mut tx = Transaction::open_outer(host);
    if let Ok(1) = StorageUtil::r#move(&from, &to, |_| true, 1, &mut tx) {
        tx.commit();
    }
}
