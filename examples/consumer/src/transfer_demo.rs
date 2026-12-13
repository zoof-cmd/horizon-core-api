//! A test fixture: transfer from the chest at [170,150,164] to [172,150,164].
use horizon_core_api::transfer;
use mod_api::{ServerHost, ITEMS};
use std::sync::atomic::{AtomicBool, Ordering};

static DONE: AtomicBool = AtomicBool::new(false);

pub fn tick(host: &mut dyn ServerHost) {
    if DONE.load(Ordering::Acquire) { return; }
    let enabled = host.players().server_players().into_iter().any(|player| {
        player.entity().tags(host).is_some_and(|tags| tags.iter().any(|tag| tag == "hca_transfer_test"))
    });
    if !enabled { return; }
    let Some(level) = host.level("minecraft:overworld") else { return; };
    let Some(from) = level.capability(host, &ITEMS, [170, 150, 164], None) else { return; };
    let Some(to) = level.capability(host, &ITEMS, [172, 150, 164], None) else { return; };
    let Some(resource) = from.resource(host, 0) else { return; };
    let accepted = transfer::simulate_insert(host, &*to, 0, &resource, 3);
    let rejected = !transfer::move_exact(host, (&*from, 0), (&*to, 0), &resource, 6);
    let moved = transfer::move_exact(host, (&*from, 0), (&*to, 0), &resource, 3);
    println!("hca_transfer: simulated={accepted} rejected={rejected} moved={moved}");
    DONE.store(true, Ordering::Release);
}
