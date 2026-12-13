//! `/hca_boss`: display the caller's health using the same pattern as a boss mob.
use horizon_core_api::server_ui::{BossBarColor, BossBarOverlay, ServerBossEvent};
use mod_api::{PlayerRef, ServerHost, Text};
use std::sync::Mutex;

static ACTIVE: Mutex<Option<(PlayerRef, ServerBossEvent)>> = Mutex::new(None);

pub fn run(host: &mut dyn ServerHost, event: &mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
    if event.command.literals.first().map(String::as_str) != Some("hca_boss") { return mod_api::Flow::Continue; }
    let mod_api::CommandSource::Player { player, .. } = event.source else { return mod_api::Flow::Cancel };
    let id = "hca_consumer:boss_demo";
    let bar = ServerBossEvent::existing(host, id).or_else(|| {
        ServerBossEvent::new(host, id, Text::literal("Health"), BossBarColor::Red, BossBarOverlay::Progress).ok().flatten()
    });
    if let Some(bar) = bar {
        let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((old_player, old_bar)) = active.take() { old_bar.remove_player(host, old_player); }
        if bar.add_player(host, *player) { *active = Some((*player, bar)); }
    }
    mod_api::Flow::Cancel
}

pub fn tick(host: &mut dyn ServerHost) {
    let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((player, bar)) = *active {
        let Some(living) = host.living(player.entity()) else { *active = None; return };
        if let (Some(health), Some(maximum)) = (living.health(host), living.max_health(host)) {
            bar.set_health(host, health, maximum);
        }
    }
}
