//! Isolated interaction fixture at the coordinates used by interact-test.sh.
use horizon_core_api::{fabric::PlayerBlockBreakEvents, interaction};
use mod_api::{Flow, HostSide, InteractionResult, Text};

pub fn register() {
    interaction::USE_ENTITY.register_with_player(|host, player, event| {
        if event.kind == "minecraft:sheep" {
            match host {
                HostSide::Server(host) => {
                    let name = player.and_then(|p| host.player_name(p)).unwrap_or_else(|| "unknown".into());
                    let uuid = player.map(|p| p.uuid().to_string()).unwrap_or_else(|| "unknown".into());
                    let _ = host.messages().broadcast(Text::literal(format!("hca_entity_click: sheep player={name} uuid={uuid}")));
                }
                HostSide::Client(host) => {
                    let uuid = player.map(|p| p.uuid().to_string()).unwrap_or_else(|| "unknown".into());
                    let _ = host.chat_line(Text::literal(format!("hca_entity_click_client: sheep uuid={uuid}")));
                }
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
