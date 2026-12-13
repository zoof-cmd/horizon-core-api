//! Server-side Mojang-shaped adapters over Horizon's custom boss bars and teams.
use mod_api::{BossBarRef, PlayerRef, ServerHost, Text, TextFormError};
pub use mod_api::{BossBarColor, BossBarOverlay};
pub use crate::pure::server_ui::health_progress;

#[allow(non_snake_case)]
pub mod BossEvent {
    pub use mod_api::{BossBarColor, BossBarOverlay};
}

/// A persistent named custom boss bar; unlike Java's mob-owned bar this is saved.
#[derive(Clone, Copy)]
pub struct ServerBossEvent { bar: BossBarRef }
impl ServerBossEvent {
    pub fn existing(host: &dyn ServerHost, id: &str) -> Option<Self> {
        Some(Self { bar: host.boss_bar(id)? })
    }
    /// The SDK requires a unique namespaced ID and creates a persistent custom bar.
    pub fn new(host: &mut dyn ServerHost, id: &str, name: Text, color: BossBarColor, overlay: BossBarOverlay) -> Result<Option<Self>, TextFormError> {
        let Some(bar) = host.create_boss_bar(id, name)? else { return Ok(None) };
        bar.set_color(host, color);
        bar.set_overlay(host, overlay);
        bar.set_max(host, 1_000_000);
        bar.set_value(host, 1_000_000);
        Ok(Some(Self { bar }))
    }
    pub fn add_player(&self, host: &mut dyn ServerHost, player: PlayerRef) -> bool { self.bar.add_player(host, player) }
    pub fn remove_player(&self, host: &mut dyn ServerHost, player: PlayerRef) -> bool { self.bar.remove_player(host, player) }
    pub fn set_name(&self, host: &mut dyn ServerHost, name: Text) -> Result<bool, TextFormError> { self.bar.set_name(host, name) }
    pub fn set_visible(&self, host: &mut dyn ServerHost, visible: bool) -> bool { self.bar.set_visible(host, visible) }
    pub fn set_darken_screen(&self, host: &mut dyn ServerHost, on: bool) -> bool { self.bar.set_darken_screen(host, on) }
    pub fn set_play_boss_music(&self, host: &mut dyn ServerHost, on: bool) -> bool { self.bar.set_play_boss_music(host, on) }
    pub fn set_create_world_fog(&self, host: &mut dyn ServerHost, on: bool) -> bool { self.bar.set_create_world_fog(host, on) }
    pub fn set_progress(&self, host: &mut dyn ServerHost, progress: f32) -> bool {
        let Some(value) = crate::pure::server_ui::progress_units(progress) else { return false };
        self.bar.set_max(host, 1_000_000) && self.bar.set_value(host, value)
    }
    /// The caller updates this when health changes; the SDK does not bind it automatically.
    pub fn set_health(&self, host: &mut dyn ServerHost, health: f32, max_health: f32) -> bool {
        health_progress(health, max_health).is_some_and(|progress| self.set_progress(host, progress))
    }
    /// Remove the saved custom bar and invalidate this handle.
    pub fn remove(&self, host: &mut dyn ServerHost) -> bool { self.bar.remove(host) }
}

pub use mod_api::{ScoreHolder, TeamColor, TeamError};
/// Parse a vanilla team colour. `reset` maps to no colour.
pub fn team_color(name: &str) -> Option<Option<TeamColor>> {
    use TeamColor::*;
    Some(match crate::pure::server_ui::team_color(name)? {
        "black" => Some(Black), "dark_blue" => Some(DarkBlue),
        "dark_green" => Some(DarkGreen), "dark_aqua" => Some(DarkAqua),
        "dark_red" => Some(DarkRed), "dark_purple" => Some(DarkPurple),
        "gold" => Some(Gold), "gray" => Some(Gray), "dark_gray" => Some(DarkGray),
        "blue" => Some(Blue), "green" => Some(Green), "aqua" => Some(Aqua),
        "red" => Some(Red), "light_purple" => Some(LightPurple),
        "yellow" => Some(Yellow), "white" => Some(White), "reset" => None,
        _ => return None,
    })
}
pub struct Scoreboard;
impl Scoreboard {
    pub fn add_player_team(host: &mut dyn ServerHost, name: &str) -> Result<PlayerTeam, TeamError> {
        host.add_team(name).map(|team| PlayerTeam { team })
    }
    pub fn add_player_to_team(host: &mut dyn ServerHost, holder: ScoreHolder, team: &PlayerTeam) -> Result<bool, TeamError> {
        host.team_join(team.team.clone(), holder)
    }
}
pub struct PlayerTeam { team: mod_api::TeamRef }
impl PlayerTeam {
    pub fn set_color(&self, host: &mut dyn ServerHost, color: Option<TeamColor>) -> bool {
        host.team_set_color(self.team.clone(), color)
    }
}

/// The SDK exposes an action bar, but not title/subtitle or their timing packets.
pub fn send_action_bar(host: &mut dyn ServerHost, player: PlayerRef, message: Text) -> Result<bool, TextFormError> {
    player.action_bar(host, message)
}
