//! Controlled spawn probe; commands are inert until explicitly invoked.
use horizon_core_api::world::{Level, Vec3};
use mod_api::{FinalizeSpawnEvent, Flow, RunModCommandEvent, ServerHost, SpawnReason, Text};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

static FINALIZED: AtomicU64 = AtomicU64::new(0);

pub fn finalize_spawn(event: &FinalizeSpawnEvent<'_>) -> Flow {
    let [x, y, z] = event.pos;
    if event.dimension == "minecraft:overworld" && event.kind == "minecraft:pig"
        && (159.0..170.0).contains(&x) && (149.0..153.0).contains(&y)
        && (159.0..162.0).contains(&z) {
        FINALIZED.fetch_add(1, Relaxed);
    }
    Flow::Continue
}

pub fn run(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> Flow {
    let command = event.command.literals.first().map(String::as_str);
    if command == Some("hca_spawn_count") {
        let _ = host.messages().broadcast(Text::literal(format!(
            "hca_consumer: spawn_count finalized={}", FINALIZED.load(Relaxed)
        )));
        return Flow::Cancel;
    }
    let (raw, x) = match command {
        Some("hca_spawn_raw") => (true, 164.5),
        Some("hca_spawn_normal") => (false, 168.5),
        _ => return Flow::Continue,
    };
    let Some(handle) = host.level("minecraft:overworld") else { return Flow::Cancel };
    let before = FINALIZED.load(Relaxed);
    let mut level = Level::server(host, handle);
    let pos = Vec3::new(x, 150.0, 160.5);
    let entity = if raw {
        level.spawn_mob_unfinalized("minecraft:pig", pos)
    } else {
        level.spawn_mob("minecraft:pig", pos, SpawnReason::Command)
    };
    let delta = FINALIZED.load(Relaxed).saturating_sub(before);
    let entity = entity.map(|entity| entity.id().to_string()).unwrap_or_else(|| "none".into());
    let label = if raw { "spawn_unfinalized" } else { "spawn_normal" };
    let _ = host.messages().broadcast(Text::literal(format!(
        "hca_consumer: {label} kind=minecraft:pig finalized={delta} entity={entity}"
    )));
    Flow::Cancel
}
