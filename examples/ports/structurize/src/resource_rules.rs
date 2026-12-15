//! Registry-backed block items for the build-window resource scan.
use std::cell::RefCell;
use std::collections::HashMap;
use structurize_blueprint::{BlockState, Compound};
use structurize_placement::{BlockRules, HeuristicRules, ItemStack};

pub(crate) struct ResourceRules {
    items: HashMap<String, Option<ItemStack>>,
    missing: RefCell<Option<String>>,
}

impl ResourceRules {
    pub(crate) fn load(
        host: &dyn mod_api::ServerHost,
        states: impl IntoIterator<Item = BlockState>,
    ) -> Result<Self, String> {
        let mut items = HashMap::new();
        for state in states {
            if items.contains_key(&state.name) {
                continue;
            }
            let name = state.name.as_str();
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
            items.insert(state.name, item);
        }
        Ok(Self { items, missing: RefCell::new(None) })
    }

    pub(crate) fn error(&self) -> Option<String> {
        self.missing.borrow().clone()
    }
}

impl BlockRules for ResourceRules {
    fn can_float_in_air(&self, s: &BlockState) -> bool { HeuristicRules.can_float_in_air(s) }
    fn is_weak_solid(&self, s: &BlockState) -> bool { HeuristicRules.is_weak_solid(s) }
    fn is_good_floor(&self, s: &BlockState) -> bool { HeuristicRules.is_good_floor(s) }
    fn is_liquid_only(&self, s: &BlockState) -> bool { HeuristicRules.is_liquid_only(s) }
    fn has_fluid(&self, s: &BlockState) -> bool { HeuristicRules.has_fluid(s) }
    fn is_fluid_source(&self, s: &BlockState) -> bool { HeuristicRules.is_fluid_source(s) }
    fn is_blueprint_blacklisted(&self, s: &BlockState) -> bool { HeuristicRules.is_blueprint_blacklisted(s) }
    fn is_deco(&self, s: &BlockState) -> bool { HeuristicRules.is_deco(s) }
    fn is_falling(&self, s: &BlockState) -> bool { HeuristicRules.is_falling(s) }
    fn is_container(&self, s: &BlockState) -> bool { HeuristicRules.is_container(s) }
    fn is_materially_textured(&self, s: &BlockState) -> bool { HeuristicRules.is_materially_textured(s) }
    fn is_builder_undestroyable(&self, s: &BlockState) -> bool { HeuristicRules.is_builder_undestroyable(s) }
    fn is_dirt(&self, s: &BlockState) -> bool { HeuristicRules.is_dirt(s) }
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
            missing: RefCell::new(None),
        };
        assert_eq!(rules.item_for(&BlockState::new("test:block")), Some(ItemStack::of("test:different_item")));
        assert_eq!(rules.item_for(&BlockState::new("test:no_item")), None);
        assert!(rules.error().is_none());
        assert_eq!(rules.item_for(&BlockState::new("test:missing")), None);
        assert!(rules.error().unwrap().contains("test:missing"));
    }
}
