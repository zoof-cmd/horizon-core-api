mod teleport_helper;
mod teleport_data_manager;
mod neo_teleport_commands;

use mod_api::*;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use teleport_data_manager::TeleportDataManager;
use teleport_helper::TeleportHelper;
use neo_teleport_commands::{location, tell, load};

#[derive(Default)]
struct NeoTeleport {
    data: Mutex<Option<TeleportDataManager>>,
    helper: Mutex<TeleportHelper>,
}

#[mod_api::horizon_mod]
impl Hooks for NeoTeleport {
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for &(usage, level) in neo_teleport_commands::USAGES {
            event.commands.push(Command::op(usage, level));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        neo_teleport_commands::run(self, host, event)
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        *self.helper.lock().unwrap() = TeleportHelper::default();
        *self.data.lock().unwrap() = load(host).ok();
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        let data = self.data.lock().unwrap();
        let Some(data) = data.as_ref() else { return };
        let expired = self.helper.lock().unwrap().expire(Instant::now(), Duration::from_secs(data.timeout));
        for r in expired {
            let cmd = if r.here { "tpahere" } else { "tpa" };
            if let (Some(sender), Some(target)) = (host.player(r.sender), host.player(r.target)) {
                let a = sender.name(host).unwrap_or_default();
                let b = target.name(host).unwrap_or_default();
                tell(host, sender, data.text(&format!("{cmd}.timeout"), &b));
                tell(host, target, data.text(&format!("{cmd}.timeout_target"), &a));
            }
        }
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        self.helper.lock().unwrap().disconnect(event.player);
    }

    fn living_death_post(&self, host: &mut dyn ServerHost, event: &mut LivingDeathPostEvent<'_>) {
        let Some(id) = host.entity(event.entity).and_then(|entity| entity.known_uuid(host)) else { return };
        if let Some(loc) = host.player(id).and_then(|p| location(host, p)) {
            self.helper.lock().unwrap().last.insert(id, loc);
        }
    }
}
