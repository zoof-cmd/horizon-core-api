//! `/hca_max_air` probes the mob override and the fixed player maximum.
use horizon_core_api::world::{Level, LivingEntity, Vec3};
use mod_api::{EntityRef, ServerHost, SpawnReason, Text};
use std::sync::Mutex;

static PENDING: Mutex<Option<EntityRef>> = Mutex::new(None);

pub fn run(host: &mut dyn ServerHost, event: &mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
    if event.command.literals.first().map(String::as_str) != Some("hca_max_air") {
        return mod_api::Flow::Continue;
    }
    if let mod_api::CommandSource::Player { player, .. } = event.source {
        if let Some(living) = host.living(player.entity()) {
            let ok = LivingEntity::new(host, living).set_max_air_supply(600);
            let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: max_air player max=600 ok={ok}")));
        }
    }
    if let Some(level) = host.level("minecraft:overworld") {
        let entity = Level::server(host, level).spawn_mob(
            "minecraft:pig", Vec3::new(170.5, 150.0, 160.5), SpawnReason::Command,
        );
        *PENDING.lock().unwrap() = entity;
    }
    mod_api::Flow::Cancel
}

pub fn tick(host: &mut dyn ServerHost) {
    let Some(entity) = *PENDING.lock().unwrap() else { return };
    let Some(living) = host.living(entity) else { return };
    *PENDING.lock().unwrap() = None;
    let ok = LivingEntity::new(host, living).set_max_air_supply(600);
    let air_ok = entity.set_air_supply(host, 600);
    let _ = host.messages().broadcast(Text::literal(format!(
        "hca_consumer: max_air entity={} max=600 ok={ok} air_ok={air_ok}", entity.id()
    )));
}
