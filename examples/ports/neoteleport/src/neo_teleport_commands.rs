use crate::{NeoTeleport, teleport_data_manager::TeleportDataManager, teleport_helper::TeleportLocation};
use horizon_core_api::{fabric::FabricLoader, world::ServerPlayer};
use mod_api::*;
use std::time::Instant;

pub const USAGES: &[(&str, u8)] = &[
    ("tpa <player:player>", 0), ("tpahere <player:player>", 0), ("tpaccept", 0), ("tpdeny", 0),
    ("warp <name:text>", 0), ("setwarp <name:text>", 2), ("delwarp <name:text>", 2),
    ("home <name:text>", 0), ("sethome <name:text>", 0), ("delhome <name:text>", 0),
    ("listhome", 0), ("back", 0), ("suicide", 0), ("neoteleport reload", 2),
];

pub fn load(host: &dyn ServerHost) -> Result<TeleportDataManager, String> {
    let dir = FabricLoader::get_instance().get_config_dir(host).join("neoteleport");
    TeleportDataManager::load(dir)
}
pub fn location(host: &dyn ServerHost, p: PlayerRef) -> Option<TeleportLocation> {
    Some(TeleportLocation {
        dimension: p.dimension(host)?.to_string(),
        pos: p.entity().position(host)?,
        rotation: p.entity().rotation(host)?,
    })
}
pub fn tell(host: &mut dyn ServerHost, p: PlayerRef, msg: String) {
    let _ = ServerPlayer::new(host, p).send_system_message(Text::literal(msg));
}

fn travel(state: &NeoTeleport, host: &mut dyn ServerHost, p: PlayerRef, dest: TeleportLocation) -> bool {
    let Some(id) = p.entity().known_uuid(host) else { return false };
    let Some(previous) = location(host, p) else { return false };
    if !p.entity().teleport_to_level(host, &dest.dimension, dest.pos, Some(dest.rotation)) { return false; }
    state.helper.lock().unwrap().last.insert(id, previous);
    true
}

pub fn run(state: &NeoTeleport, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let Some(root) = event.command.literals.first().map(String::as_str) else { return Flow::Continue };
    let Some((_, level)) = USAGES.iter().find(|(s, _)| s.split_whitespace().next() == Some(root))
        else { return Flow::Continue };
    if event.source.permission().level() < *level { return Flow::Cancel; }
    let message = if root == "neoteleport" {
        if event.command.literals.get(1).map(String::as_str) != Some("reload") { return Flow::Continue; }
        match load(host) {
            Ok(data) => {
                let line = data.text("config.reloaded", "");
                *state.data.lock().unwrap() = Some(data);
                line
            }
            Err(e) => format!("NeoTeleport: {e}"),
        }
    } else if let CommandSource::Player { player, .. } = event.source {
        let name = event.command.arguments.iter().find_map(|a| match &a.value {
            CommandArgumentValue::String(s) => Some(s.as_str()), _ => None,
        }).unwrap_or("");
        let target = event.command.arguments.iter().find_map(|a| match &a.value {
            CommandArgumentValue::Player(p) => Some(*p), _ => None,
        });
        let result = execute(state, host, *player, root, name, target);
        result.unwrap_or_else(|| "NeoTeleport: command failed".to_owned())
    } else { "Player required".to_owned() };
    if !message.is_empty() { let _ = host.commands().feedback(Text::literal(message)); }
    Flow::Cancel
}

fn execute(state: &NeoTeleport, host: &mut dyn ServerHost, player: PlayerRef, cmd: &str,
    name: &str, target: Option<PlayerRef>) -> Option<String> {
    let id = player.entity().known_uuid(host)?;
    if cmd == "suicide" {
        let _ = player.entity().hurt(host, "minecraft:generic_kill", f32::MAX, None, None);
        return Some(String::new());
    }
    let mut guard = state.data.lock().unwrap();
    let data = guard.as_mut()?;
    let kind = if cmd.ends_with("warp") { "warp" } else { "home" };
    let owner = (kind == "home").then_some(id);
    Some(match cmd {
        "sethome" | "delhome" | "setwarp" | "delwarp" => {
            let (dest, action) = if cmd.starts_with("set") { (Some(location(host, player)?), "set") }
                else { (None, "deleted") };
            match data.edit(owner, name, dest) {
                Ok(()) => data.text(&format!("{kind}.{action}"), name),
                Err(msg) => msg,
            }
        }
        "listhome" => {
            let names: Vec<_> = data.places.keys().filter(|(who, _)| *who == Some(id))
                .map(|(_, n)| n.as_str()).collect();
            if names.is_empty() { data.text("homes.empty", "") } else { data.text("homes.list", &names.join(", ")) }
        }
        "home" | "warp" | "back" => {
            let kind = if cmd == "back" { "back" } else { kind };
            let dest = if cmd == "back" { state.helper.lock().unwrap().last.get(&id).cloned() }
                else { data.places.get(&(owner, name.into())).cloned() };
            let key = match dest {
                None if cmd == "back" => "no_location",
                None => "not_found",
                Some(loc) => if travel(state, host, player, loc) { "success" } else { "dimension_not_found" },
            };
            data.text(&format!("{kind}.{key}"), name)
        }
        "tpa" | "tpahere" => {
            let target = target?;
            let other = target.entity().known_uuid(host)?;
            if id == other { return Some(data.text("tpa.self", "")); }
            let result = state.helper.lock().unwrap().request(id, other, cmd == "tpahere", Instant::now());
            if let Err(wait) = result { return Some(data.text("tpa.cooldown", &wait.to_string())); }
            let request = data.text(&format!("{cmd}.request"), &player.name(host)?);
            tell(host, target, format!("{request} /tpaccept | /tpdeny"));
            data.text(&format!("{cmd}.sent"), &target.name(host)?)
        }
        "tpaccept" | "tpdeny" => {
            let request = state.helper.lock().unwrap().take(id);
            let Some(request) = request else { return Some(data.text(&format!("{cmd}.no_request"), "")) };
            let sender = host.player(request.sender)?;
            let (from, to) = if request.here { (player, sender) } else { (sender, player) };
            if cmd == "tpdeny" {
                let msg = data.text("tpdeny.success_target", &player.name(host)?);
                tell(host, sender, msg);
                data.text("tpdeny.success", &sender.name(host)?)
            } else {
                let dest = location(host, to)?;
                if !travel(state, host, from, dest) { return Some(data.text("error", "")); }
                let from_msg = data.text("tpaccept.success", &to.name(host)?);
                let to_msg = data.text("tpaccept.success_target", &from.name(host)?);
                tell(host, from, from_msg);
                tell(host, to, to_msg);
                String::new()
            }
        }
        _ => return None,
    })
}
