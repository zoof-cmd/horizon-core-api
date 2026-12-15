//! Isolated interaction fixture at the coordinates used by interact-test.sh.
use horizon_core_api::{fabric::PlayerBlockBreakEvents, interaction};
use mod_api::{Flow, HostSide, InteractionResult, Text};

pub fn register() {
    interaction::USE_ENTITY.register_with_player(|host, player, event| {
        if event.kind == "minecraft:sheep" {
            if let HostSide::Server(host) = host {
                let status = if player.is_none() { "unknown" } else { "known" };
                let _ = host.messages().broadcast(Text::literal(format!("hca_entity_click: sheep player={status}")));
            }
        }
        None
    });
    PlayerBlockBreakEvents::BEFORE.register(|_, event| event.pos != [169, 150, 165]);
    interaction::RIGHT_CLICK_BLOCK.register(|_, event| {
        if event.click.pos == [169, 150, 167] {
            *event.cancellation_result = InteractionResult::Success;
            Flow::Cancel
        } else {
            Flow::Continue
        }
    });
}
