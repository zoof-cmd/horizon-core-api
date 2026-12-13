use horizon_core_api::{fluids::FlowingFluid, items::{self, Item}};
use mod_api::{DataMap, InventoryTickEvent, ItemKey, Registrar, ServerHost, Tag, Text};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::atomic::AtomicUsize;

struct Probe;
static REPORTED: AtomicBool = AtomicBool::new(false);
static LOOT_LOADS: AtomicUsize = AtomicUsize::new(0);
static LOOT_REPORT: AtomicBool = AtomicBool::new(false);
struct ProbeValue;
impl DataMap for ProbeValue {
    type Entry = ItemKey;
    type Value = i32;
    fn id(&self) -> &str { "hca_consumer:probe_value" }
    fn decode(&self, value: &Tag) -> Option<i32> {
        match value { Tag::Int(n) => Some(*n), _ => None }
    }
}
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
    horizon_core_api::strippable::add(registrar, "hca_consumer:test_log", "hca_consumer:test_stripped_log");
}
pub fn register_content() {
    horizon_core_api::fabric::FuelRegistry::add("hca_consumer:probe", 200);
    horizon_core_api::fabric::CompostingChanceRegistry::add("hca_consumer:probe", 1.0)
        .expect("valid compost chance");
    horizon_core_api::loot::MODIFY.register(|_| { LOOT_LOADS.fetch_add(1, Ordering::Relaxed); });
    horizon_core_api::forge::NeoForge::EVENT_BUS
        .add_listener::<horizon_core_api::forge::event::RegisterDataMapTypesEvent>(|event| {
            event.types.push(ProbeValue.ty());
        });
}
pub fn join() { LOOT_REPORT.store(true, Ordering::Release); }
pub fn tick(host: &mut dyn ServerHost) {
    if LOOT_REPORT.swap(false, Ordering::AcqRel) {
        let count = LOOT_LOADS.load(Ordering::Acquire);
        let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: content loot_loads={count}")));
        let value = mod_api::data_map_value(host, "minecraft:item", "hca_consumer:probe", "hca_consumer:probe_value");
        let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: content data_map={value:?}")));
    }
}
