//! Registry-backed `Block.asItem` lookup for resource calculations.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolved_air_means_no_item_without_guessing_from_block_name() {
        assert_eq!(non_air_item("minecraft:air"), None);
        assert_eq!(
            non_air_item("example:different_item"),
            Some(structurize_placement::ItemStack::of("example:different_item"))
        );
    }
}
