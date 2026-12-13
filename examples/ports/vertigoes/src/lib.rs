//! Incremental Horizon port of Vertigoes.
mod glass_heart;
mod config;
mod items;
mod myosotis;
mod events;
use horizon_core_api::forge::DeferredRegister;
use mod_api::{Block, BlocksEvent, Hooks, Item, ItemsEvent, Registrar, RegistrationContext};

#[derive(Default)]
struct Vertigoes;

#[mod_api::horizon_mod]
impl Hooks for Vertigoes {
    fn register_configs(&self, _: mod_api::HostSide<'_>, event: &mut mod_api::RegisterConfigsEvent<'_>) {
        config::get().config.register(event);
    }
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        glass_heart::register(registrar);
        items::register(registrar);
        myosotis::register(registrar);
        events::register(registrar);
    }
    fn block_drops(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::BlockDropsEvent<'_>) -> mod_api::Flow {
        myosotis::drops(level, event)
    }
    fn living_knockback(&self, _: &mut dyn mod_api::LevelRandomHost, event: &mut mod_api::LivingKnockbackEvent<'_>) -> mod_api::Flow {
        events::knockback(event)
    }
    fn baby_entity_spawn(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::BabyEntitySpawnEvent<'_>) -> mod_api::Flow {
        events::breeding(host, event)
    }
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
                if name == "plant_pearl" {
                    horizon_core_api::items::set_component(&mut item, "minecraft:tool",
                        mod_api::Tag::compound([
                            ("rules", mod_api::Tag::List(vec![mod_api::Tag::compound([
                                ("blocks", mod_api::Tag::String("vertigoes:plant_essence".into())),
                                ("speed", mod_api::Tag::Float(16.0_f32.to_bits())),
                            ])])),
                        ]));
                }
                item
            }).expect("unique item");
        }
        items.apply_items(event);
    }
}
