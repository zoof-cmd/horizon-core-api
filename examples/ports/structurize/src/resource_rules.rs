//! Registry-backed block items for the build-window resource scan.
use std::cell::RefCell;
use std::collections::HashMap;
use structurize_blueprint::{BlockState, Compound};
use structurize_placement::{BlockRules, HeuristicRules, ItemStack};

pub(crate) struct ResourceRules {
    items: HashMap<String, Option<ItemStack>>,
    blacklisted: HashMap<String, bool>,
    dirt: HashMap<String, bool>,
    deco: HashMap<String, bool>,
    fluids: HashMap<String, (bool, bool)>,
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
        let mut deco = HashMap::new();
        let mut fluids = HashMap::new();
        for state in states {
            let state_key = state.to_string();
            if !fluids.contains_key(&state_key) {
                let state_id = host.block_state_id(&state_key)
                    .ok_or_else(|| format!("unknown block state {state_key}"))?;
                let fluid = host.state_fluid_state(state_id)
                    .ok_or_else(|| format!("fluid state unavailable for {state_key}"))?;
                fluids.insert(state_key, (!fluid.is_empty(), fluid.is_source()));
            }
            if items.contains_key(&state.name) {
                continue;
            }
            let name = state.name.as_str();
            let block = host.block_key(name).ok_or_else(|| format!("unknown block {name}"))?;
            let denied = host.block_in_tag(block, "structurize:blueprint_blacklist")
                .ok_or_else(|| format!("blueprint blacklist unavailable for {name}"))?;
            let is_dirt = host.block_in_tag(block, "minecraft:dirt")
                .ok_or_else(|| format!("dirt tag unavailable for {name}"))?;
            let is_deco = host.block_in_tag(block, "minecolonies:decoblocks")
                .ok_or_else(|| format!("decoration tag unavailable for {name}"))?;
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
            deco.insert(state.name.clone(), is_deco);
            items.insert(state.name, item);
        }
        Ok(Self { items, blacklisted, dirt, deco, fluids, missing: RefCell::new(None) })
    }

    pub(crate) fn error(&self) -> Option<String> {
        self.missing.borrow().clone()
    }

    fn fluid(&self, state: &BlockState) -> (bool, bool) {
        match self.fluids.get(&state.to_string()) {
            Some(&value) => value,
            None => {
                *self.missing.borrow_mut() = Some(format!("fluid state not resolved for {state}"));
                (false, false)
            }
        }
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
    // TODO(Library) resource_rules.rs::ResourceRules::is_liquid_only: the
    // SDK exposes a state's fluid but not BlockState.liquid() or whether the
    // block is a LiquidBlock/BubbleColumnBlock; waterlogging alone is insufficient.
    fn is_liquid_only(&self, s: &BlockState) -> bool { HeuristicRules.is_liquid_only(s) }
    fn has_fluid(&self, s: &BlockState) -> bool { self.fluid(s).0 }
    fn is_fluid_source(&self, s: &BlockState) -> bool { self.fluid(s).1 }
    fn is_blueprint_blacklisted(&self, s: &BlockState) -> bool {
        match self.blacklisted.get(&s.name) {
            Some(&value) => value,
            None => {
                *self.missing.borrow_mut() = Some(format!("blacklist not resolved for {}", s.name));
                false
            }
        }
    }
    fn is_deco(&self, s: &BlockState) -> bool {
        if s.name == structurize_placement::rules::FLUID_SUBSTITUTION { return true; }
        match self.deco.get(&s.name) {
            Some(&value) => value,
            None => {
                *self.missing.borrow_mut() = Some(format!("decoration tag not resolved for {}", s.name));
                false
            }
        }
    }
    // TODO(Library) resource_rules.rs::ResourceRules::{is_falling,is_container,
    // is_materially_textured}: host metadata cannot distinguish Java FallingBlock/
    // Fallable, BaseEntityBlock, or IMateriallyTexturedBlock from unrelated blocks.
    fn is_falling(&self, s: &BlockState) -> bool { HeuristicRules.is_falling(s) }
    fn is_container(&self, s: &BlockState) -> bool { HeuristicRules.is_container(s) }
    fn is_materially_textured(&self, s: &BlockState) -> bool { HeuristicRules.is_materially_textured(s) }
    // TODO(Library) resource_rules.rs::ResourceRules::is_builder_undestroyable:
    // registry metadata does not expose the IBuilderUndestroyable interface.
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
            deco: HashMap::new(),
            fluids: HashMap::new(),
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
            deco: HashMap::new(),
            fluids: HashMap::new(),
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
            deco: HashMap::new(),
            fluids: HashMap::new(),
            missing: RefCell::new(None),
        };
        assert!(rules.is_dirt(&BlockState::new("test:soil")));
        assert!(!rules.is_dirt(&BlockState::new("minecraft:stone")));
        assert!(!rules.is_dirt(&BlockState::new("test:missing")));
        assert!(rules.error().unwrap().contains("test:missing"));
    }

    #[test]
    fn fluid_checks_use_the_state_not_the_block_name() {
        let rules = ResourceRules {
            items: HashMap::new(),
            blacklisted: HashMap::new(),
            dirt: HashMap::new(),
            deco: HashMap::new(),
            fluids: HashMap::from([
                ("test:block[waterlogged=true]".into(), (true, true)),
                ("test:block[waterlogged=false]".into(), (false, false)),
            ]),
            missing: RefCell::new(None),
        };
        let waterlogged = BlockState::new("test:block").with("waterlogged", "true");
        assert!(rules.has_fluid(&waterlogged));
        assert!(rules.is_fluid_source(&waterlogged));
        assert!(!rules.has_fluid(&waterlogged.with("waterlogged", "false")));
        assert!(!rules.is_fluid_source(&BlockState::new("test:unknown")));
        assert!(rules.error().is_some());
    }

    #[test]
    fn decoration_uses_registered_tag_and_fluid_placeholder() {
        let rules = ResourceRules {
            items: HashMap::new(),
            blacklisted: HashMap::new(),
            dirt: HashMap::new(),
            deco: HashMap::from([("test:decoration".into(), true), ("test:plain".into(), false)]),
            fluids: HashMap::new(),
            missing: RefCell::new(None),
        };
        assert!(rules.is_deco(&BlockState::new("test:decoration")));
        assert!(!rules.is_deco(&BlockState::new("test:plain")));
        assert!(rules.is_deco(&BlockState::new(structurize_placement::rules::FLUID_SUBSTITUTION)));
        assert!(!rules.is_deco(&BlockState::new("test:unknown")));
        assert!(rules.error().is_some());
    }
}
