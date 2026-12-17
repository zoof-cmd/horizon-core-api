//! Effective registry food and the engine's FoodData control.
use horizon_core_api::items::ItemStackExt;
use mod_api::{Flow, Identifier, ItemStack, ServerHost, Tag, Text};

fn number(tag: &Tag) -> Option<f64> {
    Some(match tag {
        Tag::Byte(n) => f64::from(*n),
        Tag::Short(n) => f64::from(*n),
        Tag::Int(n) => f64::from(*n),
        Tag::Long(n) => *n as f64,
        Tag::Float(n) => f64::from(f32::from_bits(*n)),
        Tag::Double(n) => f64::from_bits(*n),
        _ => return None,
    })
}

pub fn run(host: &mut dyn ServerHost, event: &mod_api::RunModCommandEvent<'_>) -> Flow {
    if event.command.literals.first().map(String::as_str) != Some("hca_food") {
        return Flow::Continue;
    }
    for name in ["minecraft:bread", "minecraft:stone"] {
        let Some(id) = Identifier::parse_namespaced(name) else { continue };
        let Some(key) = host.item_key(&id) else { continue };
        let Some(stack) = ItemStack::new(key, 3) else { continue };
        let Some(food) = stack.food_properties(host) else {
            let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: food item={name} none")));
            continue;
        };
        let Some(modifier) = food.saturation_modifier() else { continue };
        let _ = host.messages().broadcast(Text::literal(format!(
            "hca_consumer: food item={name} nutrition={} saturation={:.3} can_always_eat={} modifier={modifier:.3} portions={} nutrition_total={}",
            food.nutrition(), food.saturation(), food.can_always_eat(), food.portions(3), food.nutrition_for(3)
        )));
        if let Some(raw) = host.item_default_component(key, "minecraft:food") {
            if let (Some(nutrition), Some(saturation)) = (
                raw.get("nutrition").and_then(number), raw.get("saturation").and_then(number),
            ) {
                let always = raw.get("can_always_eat").and_then(number).unwrap_or(0.0) != 0.0;
                let _ = host.messages().broadcast(Text::literal(format!(
                    "hca_consumer: food_raw item={name} nutrition={nutrition:.0} saturation={saturation:.3} can_always_eat={always}"
                )));
            }
        }
        if name == "minecraft:bread" {
            if let mod_api::CommandSource::Player { player, .. } = event.source {
                let set_level = host.player_set_food_level(player, 10);
                let set_sat = host.player_set_saturation(player, 0.0);
                let fed = host.player_feed(player, food.nutrition(), modifier);
                if let Some(state) = host.player_food(player) {
                    let _ = host.messages().broadcast(Text::literal(format!(
                        "hca_consumer: food_feed set_level={set_level} set_sat={set_sat} fed={fed} level={} saturation={:.3}",
                        state.level, state.saturation
                    )));
                }
            }
        }
    }
    Flow::Cancel
}
