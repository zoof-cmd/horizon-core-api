//! `ItemFood` tier metadata and tooltip.
const FOODS: &[(&str, u8)] = &[
    ("minecolonies:cheddar_cheese", 1),
    ("minecolonies:feta_cheese", 1),
    ("minecolonies:tofu", 1),
    ("minecolonies:flatbread", 1),
    ("minecolonies:cheese_ravioli", 1),
    ("minecolonies:chicken_broth", 1),
    ("minecolonies:meat_ravioli", 1),
    ("minecolonies:mint_jelly", 1),
    ("minecolonies:mint_tea", 1),
    ("minecolonies:polenta", 1),
    ("minecolonies:potato_soup", 1),
    ("minecolonies:veggie_ravioli", 1),
    ("minecolonies:yogurt", 1),
    ("minecolonies:manchet_bread", 1),
    ("minecolonies:squash_soup", 1),
    ("minecolonies:tortillas", 1),
    ("minecolonies:lembas_scone", 2),
    ("minecolonies:muffin", 2),
    ("minecolonies:apple_pie", 2),
    ("minecolonies:plain_cheesecake", 2),
    ("minecolonies:baked_salmon", 2),
    ("minecolonies:eggdrop_soup", 2),
    ("minecolonies:fish_n_chips", 2),
    ("minecolonies:pierogi", 2),
    ("minecolonies:hand_pie", 3),
    ("minecolonies:mintchoco_cheesecake", 3),
    ("minecolonies:schnitzel", 3),
    ("minecolonies:steak_dinner", 3),
    ("minecolonies:fish_dinner", 3),
    ("minecolonies:eggplant_dolma", 3),
    ("minecolonies:stuffed_pita", 3),
    ("minecolonies:mushroom_pizza", 3),
    ("minecolonies:pita_hummus", 3),
    ("minecolonies:spicy_eggplant", 3),
    ("minecolonies:veggie_soup", 2),
    ("minecolonies:borscht", 2),
    ("minecolonies:veggie_quiche", 2),
    ("minecolonies:rice_ball", 2),
    ("minecolonies:mutton_dinner", 2),
    ("minecolonies:sushi_roll", 3),
    ("minecolonies:ramen", 3),
    ("minecolonies:fried_rice", 3),
    ("minecolonies:cheese_pizza", 2),
    ("minecolonies:pepper_hummus", 2),
    ("minecolonies:kebab", 2),
    ("minecolonies:kimchi", 2),
    ("minecolonies:pea_soup", 1),
    ("minecolonies:corn_chowder", 1),
    ("minecolonies:spicy_grilled_chicken", 1),
    ("minecolonies:stew_trencher", 3),
    ("minecolonies:stuffed_pepper", 3),
    ("minecolonies:tacos", 3),
    ("minecolonies:cooked_rice", 1),
    ("minecolonies:pottage", 2),
    ("minecolonies:pasta_plain", 2),
    ("minecolonies:yogurt_with_berries", 2),
    ("minecolonies:cabochis", 2),
    ("minecolonies:lamb_stew", 3),
    ("minecolonies:pasta_tomato", 2),
    ("minecolonies:congee", 2),
];

pub(crate) fn tier(item: &str) -> Option<u8> {
    FOODS.iter().find_map(|(id, tier)| (*id == item).then_some(*tier))
        .or_else(|| matches!(item, "minecolonies:golden_bread" | "minecolonies:sugary_bread" | "minecolonies:milky_bread").then_some(1))
}

struct Food(u8);

#[mod_api::horizon_part]
impl mod_api::ItemPart for Food {
    fn tooltip(&self, _: &dyn mod_api::ClientHost, event: &mut mod_api::TooltipEvent<'_>) {
        // TODO(Port): suppress the tier while WindowCitizenInventory is open.
        event.lines.push((
            mod_api::Text::translate(format!("com.minecolonies.core.item.food.tooltip.tier.{}", self.0), vec![]),
            u32::MAX,
        ));
        // TODO(Port): RestaurantMenuModuleWindow supplies the ingredient image.
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    for &(name, tier) in FOODS {
        let item = registrar.item_key(name);
        registrar.item_part(item, Food(tier));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::ItemPart;

    #[test]
    fn cheeses_have_java_tier_and_tooltip_hook() {
        assert_eq!(tier("minecolonies:cheddar_cheese"), Some(1));
        assert_eq!(tier("minecolonies:feta_cheese"), Some(1));
        assert_eq!(tier("minecolonies:tofu"), Some(1));
        assert_eq!(tier("minecolonies:flatbread"), Some(1));
        assert_eq!(tier("minecolonies:cheese_ravioli"), Some(1));
        assert_eq!(tier("minecolonies:chicken_broth"), Some(1));
        assert_eq!(tier("minecolonies:meat_ravioli"), Some(1));
        assert_eq!(tier("minecolonies:mint_jelly"), Some(1));
        assert_eq!(tier("minecolonies:mint_tea"), Some(1));
        assert_eq!(tier("minecolonies:polenta"), Some(1));
        assert_eq!(tier("minecolonies:potato_soup"), Some(1));
        assert_eq!(tier("minecolonies:veggie_ravioli"), Some(1));
        assert_eq!(tier("minecolonies:yogurt"), Some(1));
        assert_eq!(tier("minecolonies:manchet_bread"), Some(1));
        assert_eq!(tier("minecolonies:squash_soup"), Some(1));
        assert_eq!(tier("minecolonies:tortillas"), Some(1));
        for item in ["lembas_scone", "muffin", "apple_pie", "plain_cheesecake", "baked_salmon", "eggdrop_soup", "fish_n_chips", "pierogi"] {
            assert_eq!(tier(&format!("minecolonies:{item}")), Some(2));
        }
        for item in ["hand_pie", "mintchoco_cheesecake", "schnitzel", "steak_dinner", "fish_dinner", "eggplant_dolma", "stuffed_pita", "mushroom_pizza", "pita_hummus", "spicy_eggplant"] {
            assert_eq!(tier(&format!("minecolonies:{item}")), Some(3));
        }
        for item in ["veggie_soup", "borscht", "veggie_quiche", "rice_ball", "mutton_dinner", "cheese_pizza", "pepper_hummus", "kebab", "kimchi"] {
            assert_eq!(tier(&format!("minecolonies:{item}")), Some(2));
        }
        for item in ["sushi_roll", "ramen", "fried_rice"] {
            assert_eq!(tier(&format!("minecolonies:{item}")), Some(3));
        }
        for (item, expected) in [
            ("pea_soup", 1), ("corn_chowder", 1), ("spicy_grilled_chicken", 1),
            ("stew_trencher", 3), ("stuffed_pepper", 3), ("tacos", 3),
            ("cooked_rice", 1), ("pottage", 2), ("pasta_plain", 2),
            ("yogurt_with_berries", 2), ("cabochis", 2), ("lamb_stew", 3),
            ("pasta_tomato", 2), ("congee", 2),
        ] {
            assert_eq!(tier(&format!("minecolonies:{item}")), Some(expected));
        }
        assert_eq!(tier("minecolonies:golden_bread"), Some(1));
        assert_eq!(tier("minecolonies:sugary_bread"), Some(1));
        assert_eq!(tier("minecolonies:milky_bread"), Some(1));
        assert_eq!(tier("minecraft:bread"), None);
        assert!(Food(1).item_subscribed().iter().any(|hook| matches!(hook, Some(mod_api::HookId::Tooltip))));
    }
}
