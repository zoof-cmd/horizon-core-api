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
static ENTITY_BARS: std::sync::Mutex<Vec<(String, u32, ServerBossEvent)>> = std::sync::Mutex::new(Vec::new());
impl ServerBossEvent {
    pub fn existing(host: &dyn ServerHost, id: &str) -> Option<Self> {
        Some(Self { bar: host.boss_bar(id)? })
    }
    /// Creates a uniquely named custom bar and tracks it until the entity leaves its level.
    /// `entity_id` and `dimension` must identify the entity owning this bar.
    pub fn for_entity(host: &mut dyn ServerHost, mod_id: &str, uuid: u128, dimension: &str, entity_id: u32, name: Text, color: BossBarColor, overlay: BossBarOverlay) -> Result<Option<Self>, TextFormError> {
        if mod_id.is_empty() || !mod_id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-' | b'.')) {
            return Ok(None);
        }
        let id = format!("{mod_id}:boss/{uuid:032x}");
        let Some(bar) = Self::new(host, &id, name, color, overlay)? else { return Ok(None) };
        ENTITY_BARS.lock().unwrap_or_else(|e| e.into_inner()).push((dimension.to_owned(), entity_id, bar));
        Ok(Some(bar))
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

pub(crate) fn entity_left(host: &mut dyn ServerHost, dimension: &str, entity_id: u32) {
    let bars = {
        let mut tracked = ENTITY_BARS.lock().unwrap_or_else(|e| e.into_inner());
        let mut removed = Vec::new();
        tracked.retain(|(dim, id, bar)| {
            if dim == dimension && *id == entity_id { removed.push(*bar); false } else { true }
        });
        removed
    };
    for bar in bars { bar.remove(host); }
}

pub(crate) fn remove_entity_bars(host: &mut dyn ServerHost) {
    let bars = std::mem::take(&mut *ENTITY_BARS.lock().unwrap_or_else(|e| e.into_inner()));
    for (_, _, bar) in bars { bar.remove(host); }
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
    pub fn add_objective(host: &mut dyn ServerHost, name: &str, criteria: &str, display_name: &str) -> bool {
        crate::pure::server_commands::objective_add(name, criteria, display_name)
            .is_some_and(|line| host.commands().run_command(&line))
    }
    pub fn remove_objective(host: &mut dyn ServerHost, name: &str) -> bool {
        crate::pure::server_commands::objective_remove(name)
            .is_some_and(|line| host.commands().run_command(&line))
    }
    pub fn set_display_objective(host: &mut dyn ServerHost, slot: &str, objective: Option<&str>) -> bool {
        crate::pure::server_commands::display_objective(slot, objective)
            .is_some_and(|line| host.commands().run_command(&line))
    }
    pub fn get_or_create_player_score(holder: &str, objective: &str) -> Option<PlayerScore> {
        crate::pure::server_commands::score_get(holder, objective)?;
        Some(PlayerScore { holder: holder.to_owned(), objective: objective.to_owned() })
    }
    pub fn add_player_team(host: &mut dyn ServerHost, name: &str) -> Result<PlayerTeam, TeamError> {
        host.add_team(name).map(|team| PlayerTeam { team, name: name.to_owned() })
    }
    pub fn add_player_to_team(host: &mut dyn ServerHost, holder: ScoreHolder, team: &PlayerTeam) -> Result<bool, TeamError> {
        host.team_join(team.team.clone(), holder)
    }
}
pub struct PlayerScore { holder: String, objective: String }
impl PlayerScore {
    pub fn set(&self, host: &mut dyn ServerHost, value: i32) -> bool {
        crate::pure::server_commands::score_set(&self.holder, &self.objective, value)
            .is_some_and(|line| host.commands().run_command(&line))
    }
    pub fn add(&self, host: &mut dyn ServerHost, value: u32) -> bool {
        crate::pure::server_commands::score_add(&self.holder, &self.objective, value)
            .is_some_and(|line| host.commands().run_command(&line))
    }
    /// Returns None when the command fails or feedback is not the expected English form.
    pub fn get(&self, host: &mut dyn ServerHost) -> Option<i32> {
        let line = crate::pure::server_commands::score_get(&self.holder, &self.objective)?;
        let result = host.commands().run_command_with_output(&line);
        if !result.success { return None; }
        let prefix = format!("{} has ", self.holder);
        result.feedback.iter().find_map(|line| line.strip_prefix(&prefix)?.split_whitespace().next()?.parse().ok())
    }
}
pub struct PlayerTeam { team: mod_api::TeamRef, name: String }
impl PlayerTeam {
    pub fn set_color(&self, host: &mut dyn ServerHost, color: Option<TeamColor>) -> bool {
        host.team_set_color(self.team.clone(), color)
    }
    fn option(&self, host: &mut dyn ServerHost, option: &str, value: &str) -> bool {
        if host.team(&self.name).as_ref() != Some(&self.team) { return false; }
        crate::pure::server_commands::team_option(&self.name, option, value)
            .is_some_and(|line| host.commands().run_command(&line))
    }
    pub fn set_allow_friendly_fire(&self, host: &mut dyn ServerHost, value: bool) -> bool {
        self.option(host, "friendlyFire", if value { "true" } else { "false" })
    }
    pub fn set_nametag_visibility(&self, host: &mut dyn ServerHost, value: &str) -> bool {
        self.option(host, "nametagVisibility", value)
    }
    pub fn set_collision_rule(&self, host: &mut dyn ServerHost, value: &str) -> bool {
        self.option(host, "collisionRule", value)
    }
    pub fn set_prefix(&self, host: &mut dyn ServerHost, value: &str) -> bool {
        if host.team(&self.name).as_ref() != Some(&self.team) { return false; }
        crate::pure::server_commands::team_text(&self.name, "prefix", value)
            .is_some_and(|line| host.commands().run_command(&line))
    }
    pub fn set_suffix(&self, host: &mut dyn ServerHost, value: &str) -> bool {
        if host.team(&self.name).as_ref() != Some(&self.team) { return false; }
        crate::pure::server_commands::team_text(&self.name, "suffix", value)
            .is_some_and(|line| host.commands().run_command(&line))
    }
}

/// The SDK exposes an action bar, but not title/subtitle or their timing packets.
pub fn send_action_bar(host: &mut dyn ServerHost, player: PlayerRef, message: Text) -> Result<bool, TextFormError> {
    player.action_bar(host, message)
}

#[derive(Debug)]
pub enum TitleError { UnsupportedText, PlayerUnavailable, InvalidArgument, CommandFailed }

/// Dispatch a literal title and subtitle; complex styled/translated trees are refused.
pub fn send_title(host: &mut dyn ServerHost, player: PlayerRef, title: &Text, subtitle: &Text, fade_in: u32, stay: u32, fade_out: u32) -> Result<(), TitleError> {
    fn literal(text: &Text) -> Option<&str> {
        if text.style != Default::default() || !text.children.is_empty()
            || !matches!(&text.metadata, mod_api::Tag::Compound(m) if m.is_empty()) { return None; }
        match &text.content { mod_api::text::TextContent::Literal(s) => Some(s), _ => None }
    }
    let title = literal(title).ok_or(TitleError::UnsupportedText)?;
    let subtitle = literal(subtitle).ok_or(TitleError::UnsupportedText)?;
    let player = player.name(host).ok_or(TitleError::PlayerUnavailable)?;
    let commands = crate::pure::server_commands::title_commands(&player, title, subtitle, fade_in, stay, fade_out)
        .ok_or(TitleError::InvalidArgument)?;
    for line in commands {
        if !host.commands().run_command(&line) { return Err(TitleError::CommandFailed); }
    }
    Ok(())
}
