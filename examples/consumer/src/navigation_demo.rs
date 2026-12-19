//! Two coordinate-based navigation probes on a test-prepared flat platform.
use horizon_core_api::mob_ai::{MoveStatus, MoveTask, Navigation};
use horizon_core_api::world::{Level, Vec3};
use mod_api::{EntityRef, ServerHost, SpawnReason, Text};
use std::sync::Mutex;

struct Probe {
    entity: EntityRef,
    target: [f64; 3],
    name: &'static str,
    task: Option<MoveTask>,
    last: Option<MoveStatus>,
    ticks: u32,
}
static PROBES: Mutex<Vec<Probe>> = Mutex::new(Vec::new());

pub fn run(host: &mut dyn ServerHost, event: &mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
    if event.command.literals.first().map(String::as_str) != Some("hca_navigation") {
        return mod_api::Flow::Continue;
    }
    let mut probes = PROBES.lock().unwrap_or_else(|e| e.into_inner());
    probes.clear();
    if let Some(level) = host.level("minecraft:overworld") {
        for (name, z) in [("open", 160.5), ("blocked", 164.5)] {
            if let Some(entity) = Level::server(host, level).spawn_mob(
                "minecraft:pig", Vec3::new(160.5, 150.0, z), SpawnReason::Command,
            ) {
                probes.push(Probe { entity, target: [165.5, 150.0, z], name, task: None, last: None, ticks: 0 });
            }
        }
    }
    mod_api::Flow::Cancel
}

pub fn tick(host: &mut dyn ServerHost) {
    let mut probes = PROBES.lock().unwrap_or_else(|e| e.into_inner());
    for probe in probes.iter_mut() {
        if probe.ticks >= 200 { continue; }
        let Some(mob) = host.mob(probe.entity) else { continue };
        // The fork's nav.rs:533-541 requests reach=1; path.rs:1778 accepts
        // a node within that block reach. Allow another half block for the
        // mob's actual position around the endpoint, not for the blocked probe.
        let tolerance = if probe.name == "open" { 1.5 } else { 0.4 };
        let task = probe.task.get_or_insert_with(|| MoveTask::new(mob, probe.target, 1.0, tolerance));
        let status = task.update(host);
        probe.ticks += 1;
        if task.last_request().is_some() || (status == MoveStatus::Failed && probe.last != Some(status)) {
            let [x, y, z] = probe.target;
            let nav = Navigation(mob);
            let line = format!(
                "hca_nav_diag: {} attempt={} request={:?} status={:?} pos={:?} target={:?} distance={:?} done={:?}",
                probe.name, task.attempts(), task.last_request(), status,
                nav.position(host), probe.target, nav.distance_to(host, x, y, z), nav.is_done(host)
            );
            let _ = host.messages().broadcast(Text::literal(line));
        }
        if probe.last != Some(status) || probe.ticks == 200 {
            let [x, y, z] = probe.target;
            if let Some(distance) = Navigation(mob).distance_to(host, x, y, z) {
                let _ = host.messages().broadcast(Text::literal(format!(
                    "hca_consumer: navigation {} status={:?} distance={:.3} attempts={}",
                    probe.name, status, distance, task.attempts()
                )));
            }
        }
        probe.last = Some(status);
    }
}
