use horizon_core_api::forge::{event::entity::player::AttackEntityEvent, EventPriority, NeoForge};

pub fn register() {
    // The interaction listener has already cancelled this attack. A NeoForge listener
    // can opt in to cancelled events and permit only tagged armor stands.
    NeoForge::EVENT_BUS.add_listener_receiving_cancelled::<AttackEntityEvent>(EventPriority::Normal, |event| {
        if event.kind != "minecraft:armor_stand" || !event.cancelled { return; }
        let Some(entity) = u32::try_from(event.entity).ok().and_then(|id| event.host.entity(id)) else { return; };
        if entity.tags(&*event.host).is_some_and(|tags| tags.iter().any(|tag| tag == "hca_allow")) {
            event.cancelled = false;
        }
    });
}
