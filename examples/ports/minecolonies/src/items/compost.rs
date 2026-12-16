//! Compost applied to MineColonies crops.
use mod_api::{HostBlockStates, HostSide, HostTransaction, InteractionResult, ItemPart, LightLayer, RandomSource, Registrar};

struct Compost;

fn growth_age(age: u8, loaded: bool, light: i32) -> Option<u8> {
    (age < 6 && loaded && light >= 9).then_some(age.saturating_add(1))
}

#[mod_api::horizon_part]
impl ItemPart for Compost {
    fn use_on(&self, host: HostSide<'_>, event: &mut mod_api::UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return None };
        let player = host.player(event.player)?;
        let level = player.entity().level(host)?;
        let state = level.block_state(host, event.pos)?;
        let name = host.block_state_string(state)?;
        if !super::crop::is_colony_crop(name.split('[').next()?) {
            // TODO(Library) horizon-mod-vocab/src/host/levels.rs::level_bone_meal:
            // dispenser semantics differ from BoneMealItem.applyBonemeal(player).
            if matches!(name.split('[').next(), Some("minecraft:water" | "minecraft:flowing_water")) { return None; }
            let mut rest = event.stack.clone();
            let rest = if rest.count() <= 1 { None }
                else if rest.set_count(rest.count() - 1).is_ok() { Some(rest) }
                else { return None };
            let living = host.living(player.entity())?;
            host.transaction(|host, _| -> Result<(), ()> {
                if !matches!(living.set_hand_item(host, event.hand, rest.clone()), Ok(true)) { return Err(()); }
                if !level.bone_meal(host, event.pos) { return Err(()); }
                Ok(())
            }).ok()?;
            return Some(InteractionResult::SuccessServer);
        }
        let states = host.block_states();
        let age = state.property(&states, "age").ok().flatten()?.parse::<u8>().ok()?;
        drop(states);
        if age >= 6 { return None; }
        let loaded = [-1, 1].into_iter().all(|x| [-1, 1].into_iter().all(|z|
            event.pos[0].checked_add(x).zip(event.pos[2].checked_add(z))
                .is_some_and(|(x, z)| level.is_loaded(host, [x, event.pos[1], z]))));
        let light = level.brightness(host, LightLayer::Block, event.pos)?
            .max(level.brightness(host, LightLayer::Sky, event.pos)?);
        let next = growth_age(age, loaded, light);
        if next.is_some() {
            // Java draws a direction before the optional research-based spreading.
            level.with_random(host, |random| random.next_int_bound(4).ok()).flatten()?;
        }
        let grown = if let Some(next) = next {
            let states = host.block_states();
            let grown = state.with(&states, "age", &next.to_string()).ok()?;
            drop(states);
            Some(grown)
        } else { None };
        // TODO(Port) группа 6: GREEN_REVOLUTION can spread into an adjacent crop.
        let mut remaining = event.stack.clone();
        let remaining = if remaining.count() <= 1 { None }
            else if remaining.set_count(remaining.count() - 1).is_ok() { Some(remaining) }
            else { return None };
        let living = host.living(player.entity())?;
        host.transaction(|host, _| -> Result<(), ()> {
            if let Some(grown) = grown {
                if !matches!(level.set_block(host, event.pos, grown, mod_api::BlockUpdateFlags::CLIENTS), Ok(true)) { return Err(()); }
            }
            if !matches!(living.set_hand_item(host, event.hand, remaining.clone()), Ok(true)) { return Err(()); }
            Ok(())
        }).ok()?;
        level.level_event(host, 1505, event.pos, 0);
        Some(InteractionResult::SuccessServer)
    }
}

pub(super) fn register(registrar: &mut dyn Registrar) {
    let key = registrar.item_key("minecolonies:compost");
    registrar.item_part(key, Compost);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crop_growth_requires_loaded_light_and_non_max_age() {
        assert_eq!(growth_age(3, true, 9), Some(4));
        assert_eq!(growth_age(3, false, 15), None);
        assert_eq!(growth_age(3, true, 8), None);
        assert_eq!(growth_age(6, true, 15), None);
    }
}
