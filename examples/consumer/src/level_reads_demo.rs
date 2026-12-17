use horizon_core_api::world::{BlockPos, Level, WaterTicket};
use mod_api::{ServerHost, Text};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

static TICKS: AtomicU64 = AtomicU64::new(0);
// A second, longer-lived ticket lets the game test compare real farmland hydration.
static FARMLAND_TICKET: Mutex<Option<WaterTicket>> = Mutex::new(None);

/// Probe a fixed, test-controlled location periodically, so commands can change the environment.
pub fn tick(host: &mut dyn ServerHost) {
    if TICKS.fetch_add(1, Ordering::Relaxed) % 40 != 0 { return; }
    let Some(handle) = host.level("minecraft:overworld") else { return };
    let pos = BlockPos::new(160, 150, 160);
    let mut level = Level::server(host, handle);
    let mut farmland_ticket = FARMLAND_TICKET.lock().unwrap();
    if let Some(old) = farmland_ticket.take() { level.remove_water_ticket(old); }
    *farmland_ticket = level.add_water_ticket(BlockPos::new(170, 150, 160), BlockPos::new(171, 151, 161));
    let (Some(biome), Some(rain), Some(sky)) =
        (level.biome_at(pos), level.is_raining(), level.can_see_sky(pos)) else { return };
    let before = level.has_water_ticket(pos);
    let Some(ticket) = level.add_water_ticket(pos, BlockPos::new(161, 151, 161)) else { return };
    let covered = level.has_water_ticket(pos);
    let removed = level.remove_water_ticket(ticket);
    let after = level.has_water_ticket(pos);
    let line = format!("hca_consumer: level_reads biome={biome} rain={rain} sky={sky} before={before} ticket={covered} removed={removed} after={after}");
    let _ = host.messages().broadcast(Text::literal(line));
}
