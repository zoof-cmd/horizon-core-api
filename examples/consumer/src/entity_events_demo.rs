use horizon_core_api::forge::{event::entity::living::{LivingDeathEvent, LivingDropsEvent, LivingEvent, LivingFallEvent}, NeoForge};
use horizon_core_api::entity_events;
use mod_api::{ServerHost, Text};
use std::sync::atomic::{AtomicBool, Ordering};

static JUMP: AtomicBool = AtomicBool::new(false);
static FALL: AtomicBool = AtomicBool::new(false);

fn report(host: &mut dyn ServerHost, text: &str) {
    let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: entity {text}")));
}

pub fn register() {
    entity_events::ENTITY_LOAD.register(|host, _, _, kind| {
        if kind == "minecraft:cow" { report(host, "cow join"); }
    });
    NeoForge::EVENT_BUS.add_listener::<LivingDeathEvent>(|event| {
        if event.kind == "minecraft:cow" { report(event.host, "cow death"); }
    });
    NeoForge::EVENT_BUS.add_listener::<LivingDropsEvent>(|event| {
        if event.kind == "minecraft:cow" { report(event.host, "cow drops"); }
    });
    NeoForge::EVENT_BUS.add_listener::<LivingEvent::LivingJumpEvent>(|event| {
        if event.kind == "minecraft:player" { JUMP.store(true, Ordering::Release); }
    });
    NeoForge::EVENT_BUS.add_listener::<LivingFallEvent>(|event| {
        if event.kind == "minecraft:player" { FALL.store(true, Ordering::Release); }
    });
    use horizon_core_api::forge::event::entity::player::PlayerEvent;
    NeoForge::EVENT_BUS.add_listener::<PlayerEvent::Clone>(|event| {
        if event.was_death { report(event.host, "player clone death"); }
    });
    NeoForge::EVENT_BUS.add_listener::<PlayerEvent::PlayerRespawnEvent>(|event| {
        report(event.host, "player respawn");
    });
}

pub fn tick(host: &mut dyn ServerHost) {
    if JUMP.swap(false, Ordering::AcqRel) { report(host, "player jump"); }
    if FALL.swap(false, Ordering::AcqRel) { report(host, "player fall"); }
}
