//! Registry-backed block items for the build-window resource scan.
use std::cell::RefCell;
use std::collections::HashMap;
use structurize_blueprint::{BlockState, Compound};
use structurize_placement::{BlockRules, HeuristicRules, ItemStack};

pub(crate) struct ResourceRules {
    items: HashMap<String, Option<ItemStack>>,
    blacklisted: HashMap<String, bool>,
    dirt: HashMap<String, bool>,
    missing: RefCell<Option<String>>,
}

impl ResourceRules {
    pub(crate) fn load(
        host: &dyn mod_api::ServerHost,
        states: impl IntoIterator<Item = BlockState>,
    ) -> Result<Self, String> {
        let mut items = HashMap::new();
        let mut blacklisted = HashMap::new();
        let mut dirt = HashMap::new();
        for state in states {
            if items.contains_key(&state.name) {
                continue;
            }
            let name = state.name.as_str();
            let block = host.block_key(name).ok_or_else(|| format!("unknown block {name}"))?;
            let denied = host.block_in_tag(block, "structurize:blueprint_blacklist")
                .ok_or_else(|| format!("blueprint blacklist unavailable for {name}"))?;
            let is_dirt = host.block_in_tag(block, "minecraft:dirt")
                .ok_or_else(|| format!("dirt tag unavailable for {name}"))?;
            let special = match name {
                "minecraft:water" => Some("minecraft:water_bucket"),
                "minecraft:lava" => Some("minecraft:lava_bucket"),
                "minecraft:farmland" | "minecraft:dirt_path" => Some("minecraft:dirt"),
                "minecraft:fire" => Some("minecraft:flint_and_steel"),
                "minecraft:bamboo_sapling" => Some("minecraft:bamboo"),
                "minecraft:flower_pot" => Some("minecraft:flower_pot"),
                name if name.starts_with("minecraft:potted_") => Some("minecraft:flower_pot"),
                _ => None,
            };
            let item = if let Some(item) = special {
                Some(ItemStack::of(item))
            } else if matches!(name,
                "minecraft:wheat" | "minecraft:carrots" | "minecraft:potatoes" |
                "minecraft:beetroots" | "minecraft:torchflower_crop" | "minecraft:pitcher_crop")
            {
                crate::block_item_registry::crop_item(host, &state)?
            } else {
                crate::block_item_registry::block_item(host, &state)?
            };
            blacklisted.insert(state.name.clone(), denied);
            dirt.insert(state.name.clone(), is_dirt);
            items.insert(state.name, item);
        }
        Ok(Self { items, blacklisted, dirt, missing: RefCell::new(None) })
    }

    pub(crate) fn error(&self) -> Option<String> {
        self.missing.borrow().clone()
    }
}

impl BlockRules for ResourceRules {
    // TODO(Library) resource_rules.rs::ResourceRules::{can_float_in_air,is_weak_solid,
    // is_good_floor}: Java checks survival with a null world, collision, random
    // ticking and Shapes.block() identity. The SDK does not expose equivalent
    // null-world survival or Java shape identity; its empty-getter outline differs.
    fn can_float_in_air(&self, s: &BlockState) -> bool { HeuristicRules.can_float_in_air(s) }
    fn is_weak_solid(&self, s: &BlockState) -> bool { HeuristicRules.is_weak_solid(s) }
    fn is_good_floor(&self, s: &BlockState) -> bool { HeuristicRules.is_good_floor(s) }
    fn is_liquid_only(&self, s: &BlockState) -> bool { HeuristicRules.is_liquid_only(s) }
    fn has_fluid(&self, s: &BlockState) -> bool { HeuristicRules.has_fluid(s) }
    fn is_fluid_source(&self, s: &BlockState) -> bool { HeuristicRules.is_fluid_source(s) }
    fn is_blueprint_blacklisted(&self, s: &BlockState) -> bool {
        match self.blacklisted.get(&s.name) {
            Some(&value) => value,
            None => {
                *self.missing.borrow_mut() = Some(format!("blacklist not resolved for {}", s.name));
                false
            }
        }
    }
    fn is_deco(&self, s: &BlockState) -> bool { HeuristicRules.is_deco(s) }
    // TODO(Library) resource_rules.rs::ResourceRules::{is_falling,is_container,
    // is_materially_textured}: host metadata cannot distinguish Java FallingBlock/
    // Fallable, BaseEntityBlock, or IMateriallyTexturedBlock from unrelated blocks.
    fn is_falling(&self, s: &BlockState) -> bool { HeuristicRules.is_falling(s) }
    fn is_container(&self, s: &BlockState) -> bool { HeuristicRules.is_container(s) }
    fn is_materially_textured(&self, s: &BlockState) -> bool { HeuristicRules.is_materially_textured(s) }
    fn is_builder_undestroyable(&self, s: &BlockState) -> bool { HeuristicRules.is_builder_undestroyable(s) }
    fn is_dirt(&self, s: &BlockState) -> bool {
        match self.dirt.get(&s.name) {
            Some(&value) => value,
            None => {
                *self.missing.borrow_mut() = Some(format!("dirt tag not resolved for {}", s.name));
                false
            }
        }
    }
    fn item_for(&self, s: &BlockState) -> Option<ItemStack> {
        match self.items.get(&s.name) {
            Some(item) => item.clone(),
            None => {
                *self.missing.borrow_mut() = Some(format!("block item not resolved for {}", s.name));
                None
            }
        }
    }
    fn entity_items(&self, e: &Compound) -> Option<Vec<ItemStack>> { HeuristicRules.entity_items(e) }
    fn is_mob(&self, e: &Compound) -> bool { HeuristicRules.is_mob(e) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_result_is_used_without_guessing_from_block_name() {
        let rules = ResourceRules {
            items: HashMap::from([
                ("test:block".into(), Some(ItemStack::of("test:different_item"))),
                ("test:no_item".into(), None),
            ]),
            blacklisted: HashMap::from([("test:block".into(), true)]),
            dirt: HashMap::new(),
            missing: RefCell::new(None),
        };
        assert_eq!(rules.item_for(&BlockState::new("test:block")), Some(ItemStack::of("test:different_item")));
        assert_eq!(rules.item_for(&BlockState::new("test:no_item")), None);
        assert!(rules.error().is_none());
        assert_eq!(rules.item_for(&BlockState::new("test:missing")), None);
        assert!(rules.error().unwrap().contains("test:missing"));
    }

    #[test]
    fn blacklist_uses_resolved_tag_instead_of_assuming_empty() {
        let rules = ResourceRules {
            items: HashMap::new(),
            blacklisted: HashMap::from([("test:forbidden".into(), true), ("test:allowed".into(), false)]),
            dirt: HashMap::new(),
            missing: RefCell::new(None),
        };
        assert!(rules.is_blueprint_blacklisted(&BlockState::new("test:forbidden")));
        assert!(!rules.is_blueprint_blacklisted(&BlockState::new("test:allowed")));
        assert!(!rules.is_blueprint_blacklisted(&BlockState::new("test:unknown")));
        assert!(rules.error().unwrap().contains("test:unknown"));
    }

    #[test]
    fn dirt_comparison_uses_the_actual_tag() {
        let rules = ResourceRules {
            items: HashMap::new(),
            blacklisted: HashMap::new(),
            dirt: HashMap::from([("test:soil".into(), true), ("minecraft:stone".into(), false)]),
            missing: RefCell::new(None),
        };
        assert!(rules.is_dirt(&BlockState::new("test:soil")));
        assert!(!rules.is_dirt(&BlockState::new("minecraft:stone")));
        assert!(!rules.is_dirt(&BlockState::new("test:missing")));
        assert!(rules.error().unwrap().contains("test:missing"));
    }
}
