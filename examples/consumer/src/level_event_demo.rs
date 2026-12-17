use horizon_core_api::world::{BlockPos, Level};
use mod_api::{ServerHost, Text};
use std::sync::atomic::{AtomicU64, Ordering};

static TICKS: AtomicU64 = AtomicU64::new(0);

pub fn tick(host: &mut dyn ServerHost) {
    if TICKS.fetch_add(1, Ordering::Relaxed) % 80 != 0 { return; }
    let Some(player) = host.players().server_players().into_iter().find(|player| {
        player.entity().tags(host).is_some_and(|tags| tags.iter().any(|tag| tag == "hca_level_event_test"))
    }) else { return };
    let Some(handle) = host.level("minecraft:overworld") else { return };
    let pos = BlockPos::new(160, 150, 160);
    let mut level = Level::server(host, handle);
    let all = level.play_level_event(2000, pos, 0);
    let except = level.play_level_event_except(Some(player), 2000, pos, 0);
    let none = level.play_level_event_except(None, 2000, pos, 0);
    let effect = level.play_level_event(2001, pos, 0);
    let invalid = level.play_level_event(2001, pos, -1);
    let invalid_except = level.play_level_event_except(Some(player), 2001, pos, -1);
    let line = format!("hca_consumer: level_event id=2000 all={all} except={except} none={none} effect={effect} invalid={invalid} invalid_except={invalid_except}");
    let _ = host.messages().broadcast(Text::literal(line));
}
