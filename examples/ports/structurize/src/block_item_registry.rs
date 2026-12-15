//! Registry-backed `Block.asItem` lookup for resource calculations.
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};
use structurize_blueprint::BlockState;

/// Resolve an actual block-item mapping. An air item means the block has no
/// item; missing registry data is an error, not an inferred item name.
pub fn block_item(
    host: &dyn mod_api::Host,
    state: &BlockState,
) -> Result<Option<structurize_placement::ItemStack>, String> {
    let block = host
        .block_key(&state.name)
        .ok_or_else(|| format!("unknown block {}", state.name))?;
    let item = host
        .block_item(block)
        .ok_or_else(|| format!("block item unavailable for {}", state.name))?;
    let id = item.id(host);
    if id.is_empty() {
        return Err(format!("item identity unavailable for {}", state.name));
    }
    Ok(non_air_item(&id))
}

fn non_air_item(id: &str) -> Option<structurize_placement::ItemStack> {
    (id != "minecraft:air").then(|| structurize_placement::ItemStack::of(id))
}

/// Resolve a block already identified as a crop. MineColonies' crop blocks
/// extend AbstractBlockMinecolonies rather than Java CropBlock: their ItemCrop
/// is the registered block item.
pub fn crop_item(
    host: &dyn mod_api::ServerHost,
    state: &BlockState,
) -> Result<Option<structurize_placement::ItemStack>, String> {
    if let Some(seed) = vanilla_crop_seed(&state.name) {
        return Ok(non_air_item(seed));
    }
    if !is_minecolonies_crop(&state.name) {
        // TODO(Library) block_item_registry.rs::crop_item: BlockUtils.getItem
        // invokes CropBlock.getCloneItemStack; the SDK exposes a clone-item
        // hook but no host operation to query that result for a block state.
        static WARNED: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
        let mut warned = WARNED
            .get_or_init(Default::default)
            .lock()
            .map_err(|_| "crop warning lock poisoned")?;
        if !warned.contains(&state.name) {
            host.messages()
                .console_log(
                    "structurize",
                    mod_api::ConsoleLevel::Warn,
                    &format!(
                        "Crop {}: using block item; clone item is unavailable",
                        state.name
                    ),
                )
                .map_err(|e| format!("crop warning failed: {e:?}"))?;
            warned.insert(state.name.clone());
        }
    }
    block_item(host, state)
}

fn vanilla_crop_seed(id: &str) -> Option<&'static str> {
    match id {
        "minecraft:wheat" => Some("minecraft:wheat_seeds"),
        "minecraft:carrots" => Some("minecraft:carrot"),
        "minecraft:potatoes" => Some("minecraft:potato"),
        "minecraft:beetroots" => Some("minecraft:beetroot_seeds"),
        "minecraft:torchflower_crop" => Some("minecraft:torchflower_seeds"),
        "minecraft:pitcher_crop" => Some("minecraft:pitcher_pod"),
        _ => None,
    }
}

fn is_minecolonies_crop(id: &str) -> bool {
    matches!(
        id,
        "minecolonies:bell_pepper"
            | "minecolonies:butternut_squash"
            | "minecolonies:cabbage"
            | "minecolonies:chickpea"
            | "minecolonies:corn"
            | "minecolonies:durum"
            | "minecolonies:eggplant"
            | "minecolonies:garlic"
            | "minecolonies:mint"
            | "minecolonies:nether_pepper"
            | "minecolonies:onion"
            | "minecolonies:peas"
            | "minecolonies:rice"
            | "minecolonies:soybean"
            | "minecolonies:tomato"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolved_air_means_no_item_without_guessing_from_block_name() {
        assert_eq!(non_air_item("minecraft:air"), None);
        assert_eq!(
            non_air_item("example:different_item"),
            Some(structurize_placement::ItemStack::of(
                "example:different_item"
            ))
        );
    }

    #[test]
    fn vanilla_crops_use_seed_items_and_custom_crops_are_not_guessed() {
        for (crop, seed) in [
            ("minecraft:wheat", "minecraft:wheat_seeds"),
            ("minecraft:carrots", "minecraft:carrot"),
            ("minecraft:potatoes", "minecraft:potato"),
            ("minecraft:beetroots", "minecraft:beetroot_seeds"),
            ("minecraft:torchflower_crop", "minecraft:torchflower_seeds"),
            ("minecraft:pitcher_crop", "minecraft:pitcher_pod"),
        ] {
            assert_eq!(vanilla_crop_seed(crop), Some(seed));
        }
        assert_eq!(vanilla_crop_seed("example:crop"), None);
        assert!(is_minecolonies_crop("minecolonies:corn"));
        assert!(!is_minecolonies_crop("example:corn"));
    }
}
