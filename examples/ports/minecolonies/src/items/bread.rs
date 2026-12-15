//! Server-side effects of the golden and sugary breads.
use mod_api::{HostSide, Identifier, LivingEntityUseItemFinishEvent};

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

pub(crate) fn finish(host: HostSide<'_>, event: &mut LivingEntityUseItemFinishEvent<'_>) {
    let HostSide::Server(host) = host else { return };
    let item_key = |id: &str| Identifier::parse(id).ok().and_then(|id| host.item_key(&id));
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
}
