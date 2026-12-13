use mod_api::{Block, BlocksEvent};

pub const ORANGEWOOD_WOOD: &str = "kapibaramod:orangewood_wood";
pub const ORANGEWOOD_LOG: &str = "kapibaramod:orangewood_log";
pub const STRIPPED_ORANGEWOOD_WOOD: &str = "kapibaramod:stripped_orangewood_wood";
pub const STRIPPED_ORANGEWOOD_LOG: &str = "kapibaramod:stripped_orangewood_log";
pub const ORANGEWOOD_PLANKS: &str = "kapibaramod:orangewood_planks";
pub const ORANGEWOOD_LEAVES: &str = "kapibaramod:orangewood_leaves";

pub fn register_mod_blocks(event: &mut BlocksEvent<'_>) {
    for (name, template) in [
        (ORANGEWOOD_WOOD, "minecraft:oak_wood"),
        (ORANGEWOOD_LOG, "minecraft:oak_log"),
        (STRIPPED_ORANGEWOOD_WOOD, "minecraft:stripped_oak_wood"),
        (STRIPPED_ORANGEWOOD_LOG, "minecraft:stripped_oak_log"),
        (ORANGEWOOD_PLANKS, "minecraft:oak_planks"),
        (ORANGEWOOD_LEAVES, "minecraft:oak_leaves"),
    ] {
        event.blocks.push(Block::new(name, template).with_item(true));
    }
}
