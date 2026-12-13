//! Registration-only first step of the Vertigoes port.
use horizon_core_api::forge::DeferredRegister;
use mod_api::{Block, BlocksEvent, Hooks, Item, ItemsEvent, RegistrationContext};

#[derive(Default)]
struct Vertigoes;

#[mod_api::horizon_mod]
impl Hooks for Vertigoes {
    fn blocks(&self, _: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        let mut blocks = DeferredRegister::<Block>::create("vertigoes");
        for (name, template, item) in [
            ("myosotis", "minecraft:dandelion", true),
            ("potted_myosotis", "minecraft:potted_dandelion", false),
            ("plant_essence", "minecraft:grass_block", true),
            ("glass_heart", "minecraft:glass", true),
        ] {
            blocks.register(name, move |id| Block::new(id, template).with_item(item)).expect("unique block");
        }
        blocks.apply_blocks(event);
        // TODO(step 2): register GlassHeartBlockEntity and its behavior.
    }

    fn items(&self, _: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        let mut items = DeferredRegister::<Item>::create("vertigoes");
        for (name, single) in [
            ("ender_myosotis", false),
            ("primal_pearl", true),
            ("plant_pearl", true),
            ("animal_pearl", true),
            ("aquatic_pearl", true),
            ("death_pearl", true),
            ("unstoppable_force", true),
            ("compromise_ring", true),
        ] {
            items.register(name, move |id| {
                let mut item = Item::new(id, "minecraft:stick");
                if single { item.max_stack_size = Some(1); }
                item
            }).expect("unique item");
        }
        items.apply_items(event);
    }
}
