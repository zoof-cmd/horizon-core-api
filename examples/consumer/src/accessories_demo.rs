use horizon_core_api::{accessories::Inventory, commands::{self, Value, argument, literal, word},
    curios::CuriosApi, fabric::CommandRegistrationCallback};
use mod_api::{Hand, Identifier};

pub fn register() {
    CommandRegistrationCallback::EVENT.register(|dispatcher, _, _| {
        dispatcher.register(literal("hca_curios")
            .then(literal("equip").then(argument("slot", word()).executes(|_| 1)
                .then(argument("item", word()).executes(|_| 1))))
            .then(literal("unequip").then(argument("slot", word()).executes(|_| 1)))
            .then(literal("list").then(argument("slot", word()).executes(|_| 1))))
            .expect("accessory commands");
    });
    commands::server_executor("hca_curios", |host, literals, args| {
        let Some(player) = host.players().acting_player() else { return "Player required".into() };
        let Some(living) = host.living(player.entity()) else { return "Missing player".into() };
        let Ok(inv) = Inventory::of(host, living) else { return "Missing inventory".into() };
        let value = |key: &str| args.iter().find_map(|(name, v)| match v {
            Value::Word(s) if *name == key => Some(s.as_str()), _ => None,
        });
        let Some(slot) = value("slot") else { return "Missing slot".into() };
        match literals.get(1).copied() {
            Some("equip") => {
                let expected = match value("item") {
                    None => None,
                    Some(id) => match Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) {
                        Some(k) => Some(k), None => return "Unknown item".into(),
                    },
                };
                match inv.equip_hand(host, Hand::Main, Some(slot), expected) {
                    Ok(ctx) => format!("Equipped {}[{}]", ctx.slot, ctx.index),
                    Err(e) => format!("Cannot equip: {e:?}"),
                }
            }
            Some("unequip") => match inv.unequip(host, player, slot) {
                Ok(()) => format!("Unequipped {slot}"), Err(e) => format!("Cannot unequip: {e:?}"),
            },
            _ => {
                let Ok(handler) = CuriosApi::get_curios_inventory(host, living)
                    .and_then(|inv| inv.get_stacks_handler(host, slot)) else { return "Unknown slot".into() };
                let mut items = Vec::new();
                for i in 0..handler.slot.count.min(1024) as usize {
                    if let Ok(Some(stack)) = handler.get_stack_in_slot(host, i) {
                        items.push(format!("{i}: {}", stack.item().id(host)));
                    }
                }
                format!("{slot} ({}/{}): {}", items.len(), handler.slot.count, items.join(", "))
            }
        }
    });
}
