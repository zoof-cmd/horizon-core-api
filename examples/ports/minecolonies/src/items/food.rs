//! `ItemFood` tier metadata and tooltip.
const CHEDDAR_TIER: u8 = 1;

pub(crate) fn tier(item: &str) -> Option<u8> {
    (item == "minecolonies:cheddar_cheese").then_some(CHEDDAR_TIER)
}

struct Cheddar;

#[mod_api::horizon_part]
impl mod_api::ItemPart for Cheddar {
    fn tooltip(&self, _: &dyn mod_api::ClientHost, event: &mut mod_api::TooltipEvent<'_>) {
        // TODO(Port): suppress the tier while WindowCitizenInventory is open.
        event.lines.push((
            mod_api::Text::translate(format!("com.minecolonies.core.item.food.tooltip.tier.{CHEDDAR_TIER}"), vec![]),
            u32::MAX,
        ));
        // TODO(Port): RestaurantMenuModuleWindow supplies the ingredient image.
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    let item = registrar.item_key("minecolonies:cheddar_cheese");
    registrar.item_part(item, Cheddar);
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::ItemPart;

    #[test]
    fn cheddar_has_java_tier_and_tooltip_hook() {
        assert_eq!(CHEDDAR_TIER, 1);
        assert_eq!(tier("minecolonies:cheddar_cheese"), Some(1));
        assert_eq!(tier("minecraft:bread"), None);
        assert!(Cheddar.item_subscribed().iter().any(|hook| matches!(hook, Some(mod_api::HookId::Tooltip))));
    }
}
