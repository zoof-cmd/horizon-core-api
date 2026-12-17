//! Demonstrates the container-style item spill through `/hca_drop_stack`.
use horizon_core_api::world::{Level, Vec3};
use mod_api::{Flow, Identifier, ItemStack, ServerHost, Text};

/// Where the stack is dropped; the game test reads the entities around it.
const DROP_AT: [f64; 3] = [170.0, 150.0, 160.0];

pub fn run(host: &mut dyn ServerHost, event: &mod_api::RunModCommandEvent<'_>) -> Flow {
    if event.command.literals.first().map(String::as_str) != Some("hca_drop_stack") {
        return Flow::Continue;
    }
    let Some(id) = Identifier::parse_namespaced("minecraft:cobblestone") else { return Flow::Cancel };
    let Some(key) = host.item_key(&id) else {
        let _ = host.messages().broadcast(Text::literal("hca_consumer: drop_stack item unavailable"));
        return Flow::Cancel;
    };
    let Some(stack) = ItemStack::new(key, 64) else { return Flow::Cancel };
    let Some(level) = host.level("minecraft:overworld") else { return Flow::Cancel };
    let pos = Vec3::new(DROP_AT[0], DROP_AT[1], DROP_AT[2]);
    let result = Level::server(host, level).drop_item_stack(pos, &stack, 10);
    if let Some(result) = result {
        let counts: Vec<String> = result.spawned.iter().map(|(_, count)| count.to_string()).collect();
        let total: u32 = result.spawned.iter().map(|(_, count)| count).sum();
        // Every piece shares one spot: the draw happens once, before the split.
        let piece = result.pieces.first();
        let spot = piece.map(|piece| format!(
            "{:.3},{:.3},{:.3}", piece.pos.x, piece.pos.y, piece.pos.z
        )).unwrap_or_default();
        let motion = piece.map(|piece| format!(
            "{:.4},{:.4},{:.4}", piece.motion[0], piece.motion[1], piece.motion[2]
        )).unwrap_or_default();
        let _ = host.messages().broadcast(Text::literal(format!(
            "hca_consumer: drop_stack pieces={} counts={} total={} entities={} failed={} pos={} motion={}",
            counts.len(), counts.join(","), total, result.spawned.len(), result.failure.is_some(), spot, motion
        )));
    }
    Flow::Cancel
}
