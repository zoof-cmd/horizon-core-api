use horizon_core_api::{fluids::FlowingFluid, items::{self, Item}};
use mod_api::{InventoryTickEvent, Registrar, ServerHost, Text};
use std::sync::atomic::{AtomicBool, Ordering};

struct Probe;
static REPORTED: AtomicBool = AtomicBool::new(false);
impl Item for Probe {
    fn inventory_tick(&self, host: &mut dyn ServerHost, _: &mut InventoryTickEvent<'_>) {
        if !REPORTED.swap(true, Ordering::AcqRel) {
            let _ = host.messages().broadcast(Text::literal("hca_consumer: world-items probe inventory_tick"));
        }
    }
}
pub fn register(registrar: &mut dyn Registrar) {
    items::register(registrar, "hca_consumer:probe", Probe);
    FlowingFluid::new("hca_consumer", "test_fluid").register(registrar).expect("valid test fluid");
}
pub fn register_content() {
    horizon_core_api::fabric::FuelRegistry::add("hca_consumer:probe", 200);
    horizon_core_api::fabric::CompostingChanceRegistry::add("hca_consumer:probe", 1.0)
        .expect("valid compost chance");
}
