mod mod_blocks;
mod mod_food_components;
mod mod_item_groups;
mod mod_items;

use mod_api::{BlocksEvent, Hooks, ItemsEvent, Registrar, RegistrationContext};

#[derive(Default)]
struct KapibaraMod;

#[mod_api::horizon_mod]
impl Hooks for KapibaraMod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        mod_item_groups::register_item_groups(r);
        horizon_core_api::fabric::LootTableEvents::MODIFY.register(|event| {
            if event.id == "kapibaramod:blocks/orangewood_wood" {
                println!("kapibaramod: loot_table_load {} {}", event.id, event.table);
            }
        });
    }
    fn blocks(&self, _cx: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        mod_blocks::register_mod_blocks(event);
    }
    fn items(&self, _cx: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        mod_items::register_mod_items(event);
    }
}
