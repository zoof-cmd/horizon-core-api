//! Server-side effects of the golden, sugary and chorus breads.
use mod_api::{HostBlockStates, HostSide, Identifier, LivingEntityUseItemFinishEvent};

#[derive(Debug, PartialEq, Eq)]
enum Effect {
    Heal,
    RemovePoison,
}

fn effect_for<T: PartialEq>(item: &T, golden: Option<T>, sugary: Option<T>) -> Option<Effect> {
    if golden.as_ref() == Some(item) {
        Some(Effect::Heal)
    } else if sugary.as_ref() == Some(item) {
        Some(Effect::RemovePoison)
    } else {
        None
    }
}

/// `BlockPosUtil.findLand` starts at 250 and returns a block position;
/// `TeleportHelper.surfaceTeleport` then adds two to its Y coordinate.
fn surface_y(mut sample: impl FnMut(i32) -> Option<(bool, bool, bool)>) -> Option<i32> {
    let (mut top, mut bottom, mut middle) = (250, 0, 250);
    let mut last = None;
    while top >= bottom {
        let (air, sky, solid) = sample(middle)?;
        last = Some((middle, solid));
        if air && sky { top = middle - 1; } else { bottom = middle + 1; }
        middle = (bottom + top) / 2;
    }
    let (y, solid) = last?;
    y.checked_add(if solid { 3 } else { 2 })
}

pub(crate) fn finish(host: HostSide<'_>, event: &mut LivingEntityUseItemFinishEvent<'_>) {
    let HostSide::Server(host) = host else { return };
    let item_key = |id: &str| Identifier::parse(id).ok().and_then(|id| host.item_key(&id));
    if item_key("minecolonies:chorus_bread") == Some(event.stack.item()) {
        if event.entity.is_some() { return; }
        let Some(player) = host.players().acting_player() else { return };
        let Some(level) = player.entity().level(host) else { return };
        if !level.dimension_type(host).is_some_and(|ty| ty.id == "minecraft:overworld") { return; }
        let Some([x, _, z]) = player.entity().position(host) else { return };
        let x = x.floor() as i32;
        let z = z.floor() as i32;
        let y = surface_y(|y| {
            let pos = [x, y, z];
            let state = level.block_state(host, pos)?;
            let id = host.block_state_string(state)?;
            let air = matches!(id.split('[').next(), Some("minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"));
            let sky = if air { level.can_see_sky_from_below_water(host, pos)? } else { false };
            // TODO(Library) structurize/src/resource_rules.rs::ResourceRules::is_weak_solid:
            // Java isAnySolid accepts some non-full support blocks.
            let solid = host.block_states().is_solid_render(state)?;
            Some((air, sky, solid))
        });
        if let Some(y) = y {
            player.entity().teleport_to(host, [f64::from(x), f64::from(y), f64::from(z)], None);
        }
        return;
    }
    let effect = effect_for(
        &event.stack.item(),
        item_key("minecolonies:golden_bread"),
        item_key("minecolonies:sugary_bread"),
    );
    let Some(effect) = effect else { return };
    let entity = match event.entity {
        Some(id) => u32::try_from(id).ok().and_then(|id| host.entity(id)),
        None => host.players().acting_player().map(|player| player.entity()),
    };
    let Some(living) = entity.and_then(|entity| host.living(entity)) else { return };
    match effect {
        Effect::Heal => { living.heal(host, 4.0); }
        Effect::RemovePoison => {
            if let Some(poison) = host.effect_key("minecraft:poison") {
                living.remove_effect(host, poison);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_matching_breads_have_effects() {
        assert_eq!(effect_for(&1, Some(1), Some(2)), Some(Effect::Heal));
        assert_eq!(effect_for(&2, Some(1), Some(2)), Some(Effect::RemovePoison));
        assert_eq!(effect_for(&3, Some(1), Some(2)), None);
        assert_eq!(effect_for(&1, None, Some(2)), None);
    }

    #[test]
    fn surface_search_uses_java_binary_search_and_offset() {
        assert_eq!(surface_y(|y| Some((y > 63, true, y <= 63))), Some(66));
        assert_eq!(surface_y(|_| Some((true, true, false))), Some(2));
        assert_eq!(surface_y(|_| None), None);
    }
}
