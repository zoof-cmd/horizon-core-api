//! `BlockUtils.getItemStackFromBlockState` without registry-name guessing.
//!
//! The caller must obtain the block class, fluid bucket, clone result, and
//! block-item mapping from the platform. Unknown classes must not be coerced to
//! `Other`; that would silently turn missing metadata into a guessed result.

use crate::ItemStack;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockItemSource {
    Liquid { bucket: String },
    Crop { clone_item: Option<String> },
    FarmOrPath,
    Fire,
    FlowerPot,
    BambooSapling,
    Other,
}

pub fn item_for_state(source: &BlockItemSource, block_item: Option<&str>) -> Option<ItemStack> {
    let candidate = match source {
        BlockItemSource::Liquid { bucket } => {
            return (bucket != "minecraft:air").then(|| ItemStack::of(bucket));
        }
        BlockItemSource::Crop { clone_item } => clone_item.as_deref().or(Some("minecraft:wheat_seeds")),
        BlockItemSource::FarmOrPath => Some("minecraft:dirt"),
        BlockItemSource::Fire => Some("minecraft:flint_and_steel"),
        BlockItemSource::FlowerPot => Some("minecraft:flower_pot"),
        BlockItemSource::BambooSapling => Some("minecraft:bamboo"),
        BlockItemSource::Other => block_item,
    };
    candidate.filter(|id| *id != "minecraft:air")
        .or(block_item.filter(|id| *id != "minecraft:air"))
        .map(ItemStack::of)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_special_block_items_are_explicit() {
        assert_eq!(item_for_state(&BlockItemSource::Liquid { bucket: "example:fluid_bucket".into() }, None),
            Some(ItemStack::of("example:fluid_bucket")));
        assert_eq!(item_for_state(&BlockItemSource::Crop { clone_item: Some("example:seeds".into()) }, None),
            Some(ItemStack::of("example:seeds")));
        assert_eq!(item_for_state(&BlockItemSource::Crop { clone_item: None }, None),
            Some(ItemStack::of("minecraft:wheat_seeds")));
        assert_eq!(item_for_state(&BlockItemSource::FarmOrPath, None), Some(ItemStack::of("minecraft:dirt")));
        assert_eq!(item_for_state(&BlockItemSource::Fire, None), Some(ItemStack::of("minecraft:flint_and_steel")));
        assert_eq!(item_for_state(&BlockItemSource::FlowerPot, None), Some(ItemStack::of("minecraft:flower_pot")));
        assert_eq!(item_for_state(&BlockItemSource::BambooSapling, None), Some(ItemStack::of("minecraft:bamboo")));
    }

    #[test]
    fn air_clone_uses_real_block_mapping_but_air_liquid_does_not() {
        let crop = BlockItemSource::Crop { clone_item: Some("minecraft:air".into()) };
        assert_eq!(item_for_state(&crop, Some("example:block_item")), Some(ItemStack::of("example:block_item")));
        assert_eq!(item_for_state(&BlockItemSource::Other, None), None);
        assert_eq!(item_for_state(&BlockItemSource::Liquid { bucket: "minecraft:air".into() }, Some("example:block_item")), None);
    }
}
