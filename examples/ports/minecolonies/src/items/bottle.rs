//! Empty large-bottle interactions.
use mod_api::{HostSide, HostTransaction, InteractionResult, ItemPart, ItemStack, Registrar};

struct EmptyBottle;

fn milkable(kind: &str, baby: bool) -> bool {
    !baby && matches!(kind, "minecraft:cow" | "minecraft:goat")
}

fn fill(
    host: &mut dyn mod_api::ServerHost,
    player: mod_api::PlayerRef,
    hand: mod_api::Hand,
    empty: &ItemStack,
    filled: &str,
    cooldown: i32,
) -> bool {
    let Some(key) = mod_api::Identifier::parse(filled).ok().and_then(|id| host.item_key(&id)) else { return false };
    let Some(output) = ItemStack::new(key, 1) else { return false };
    let Some(inventory) = player.entity().capability(host, &mod_api::ENTITY_ITEMS, ()) else { return false };
    let Some(living) = host.living(player.entity()) else { return false };
    let mut remainder = empty.clone();
    let remaining = if empty.count() <= 1 {
        None
    } else if remainder.set_count(empty.count() - 1).is_ok() {
        Some(remainder)
    } else { return false };
    let resource = mod_api::ItemResource::of(&output);
    host.transaction(|host, tx| -> Result<(), ()> {
        if inventory.insert_any(host, tx, &resource, 1) == 0 {
            if !matches!(player.drop_stack(host, output.clone(), false), Ok(None)) { return Err(()); }
        }
        if !matches!(living.set_hand_item(host, hand, remaining.clone()), Ok(true)) { return Err(()); }
        if !player.set_item_cooldown(host, "minecolonies:large_empty_bottle", cooldown) { return Err(()); }
        Ok(())
    }).is_ok()
}

#[mod_api::horizon_part]
impl ItemPart for EmptyBottle {
    fn item_interact_mob(&self, host: HostSide<'_>, event: &mut mod_api::ItemInteractMobEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return None };
        let player = host.players().acting_player()?;
        if player.has_item_cooldown(host, "minecolonies:large_empty_bottle") != Some(false) { return None; }
        let mob = host.entity(u32::try_from(event.entity).ok()?)?;
        let baby = host.living(mob)?.baby(host)?;
        if !milkable(event.kind, baby) { return None; }
        if !fill(host, player, event.hand, event.stack, "minecolonies:large_milk_bottle", 200) { return None; }
        // TODO(Library) horizon-mod-vocab/src/host/mobs.rs: expose the goat's
        // screaming flag for its alternate milk sound.
        let sound = if event.kind == "minecraft:goat" { "minecraft:entity.goat.milk" } else { "minecraft:entity.cow.milk" };
        player.entity().play_sound(host, sound, 1.0, 1.0);
        Some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide<'_>, event: &mut mod_api::UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return None };
        let player = host.player(event.player)?;
        if player.has_item_cooldown(host, "minecolonies:large_empty_bottle") != Some(false) { return None; }
        let level = player.entity().level(host)?;
        let fluid = level.fluid_state(host, event.pos)?;
        if !fluid.is_source() || host.fluid_in_tag(&fluid.fluid.id(host), "minecraft:water") != Some(true) { return None; }
        // TODO(Library) horizon-mod-vocab/src/host/levels.rs: expose
        // Level.mayInteract(player, pos), including spawn protection.
        // TODO(Library) horizon-mod-vocab/src/host/levels.rs::level_clip:
        // fluid-source raycasts are unavailable; use_on only sees clicked blocks.
        if !fill(host, player, event.hand, event.stack, "minecolonies:large_water_bottle", 20) { return None; }
        if let Some(pos) = player.entity().position(host) {
            level.play_sound(host, "minecraft:item.bottle.fill", pos, mod_api::SoundSource::Neutral, 1.0, 1.0);
        }
        Some(InteractionResult::Success)
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    let key = registrar.item_key("minecolonies:large_empty_bottle");
    registrar.item_part(key, EmptyBottle);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_adult_cows_and_goats_can_be_milked() {
        assert!(milkable("minecraft:cow", false));
        assert!(milkable("minecraft:goat", false));
        assert!(!milkable("minecraft:cow", true));
        assert!(!milkable("minecraft:sheep", false));
    }
}
