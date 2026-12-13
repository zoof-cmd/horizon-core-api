//! Each SDK collection runs under the owning mod. Attach factories before either phase.
use horizon_core_api::forge::MOD_BUS;
use horizon_core_api::registry::{self, DeferredRegister, Registries};
use std::sync::Once;

const OWNER: &str = "hca_consumer";
static ATTACH: Once = Once::new();

fn attach() {
    ATTACH.call_once(|| {
        let mut blocks = DeferredRegister::create(Registries::BLOCK, OWNER);
        let tile = blocks.register_block("slate_tile", "minecraft:stone").expect("tile id");
        let tile_item = blocks.register_block_item(&tile).expect("generated block item");
        let mut items = DeferredRegister::create(Registries::ITEM, OWNER);
        let shard = items.register_simple_item("slate_shard", "minecraft:flint").expect("shard id");
        let sound = Registries::SOUND_EVENT.reference("hca_consumer:slate_chime").expect("sound id");
        let tab = Registries::CREATIVE_MODE_TAB.reference("hca_consumer:slate").expect("tab id");
        println!("{}: {}, {}; sound {}", tab.id(), tile_item.id(), shard.id(), sound.id());
        blocks.register_on(&MOD_BUS);
        items.register_on(&MOD_BUS);
    });
}

pub fn blocks(event: &mut mod_api::BlocksEvent<'_>) {
    attach();
    registry::blocks(&MOD_BUS, OWNER, event).expect("block declarations");
}
pub fn items(event: &mut mod_api::ItemsEvent<'_>) {
    attach();
    registry::items(&MOD_BUS, OWNER, event).expect("item declarations");
}
