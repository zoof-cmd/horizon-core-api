//! The two custom groups live in data/kapibaramod/horizon/creative_tab.
use crate::{mod_blocks::*, mod_items::ORANGE_FRUIT};
use horizon_core_api::fabric::ItemGroupEvents;
use mod_api::{ItemStack, Registrar};

pub fn register_item_groups(r: &mut dyn Registrar) {
    for (tab, names) in [
        ("minecraft:food_and_drinks", &[ORANGE_FRUIT][..]),
        ("minecraft:building_blocks", &[ORANGEWOOD_WOOD, ORANGEWOOD_PLANKS, ORANGEWOOD_LOG,
            STRIPPED_ORANGEWOOD_LOG, STRIPPED_ORANGEWOOD_WOOD][..]),
        ("minecraft:natural_blocks", &[ORANGEWOOD_LEAVES][..]),
    ] {
        let keys: Vec<_> = names.iter().map(|name| r.item_key(name)).collect();
        ItemGroupEvents::modify_entries_event(tab).register(move |_host, event| {
            event.items.extend(keys.iter().filter_map(|&key| ItemStack::new(key, 1)));
        });
    }
}
