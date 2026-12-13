use horizon_core_api::forge::{event::entity::living::LivingDamageEvent, NeoForge};

pub fn register() {
    NeoForge::EVENT_BUS.add_listener::<LivingDamageEvent::Post>(|event| {
        if event.kind == "minecraft:pig" {
            println!("hca_damage: pig post health_damage={}", event.container.health_damage());
        }
    });
}
