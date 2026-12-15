//! Placement handlers: how each kind of block is placed, what it costs, and when the world
//! already matches the blueprint. Port of Structurize's `PlacementHandlers` and `IPlacementHandler`.

use fastnbt::Value;
use structurize_blueprint::{BlockState, Compound, Pos};

use crate::placer::{Builder, Structure};
use crate::rules::{
    BlockRules, FLUID_SUBSTITUTION, ItemStack, SOLID_SUBSTITUTION, SUBSTITUTION, TAG_SUBSTITUTION,
};
use crate::world::World;

/// `IPlacementHandler.ActionProcessingResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Pass,
    Deny,
    Success,
}

/// The handlers in Structurize's lookup order; the first one that can handle a block wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Handler {
    Air,
    SolidSubstitution,
    Substitution,
    TagSubstitution,
    BlackListed,
    FluidSubstitution,
    Fire,
    GrassPath,
    Grass,
    Door,
    Bed,
    DoublePlant,
    Special,
    FlowerPot,
    Hopper,
    DripStone,
    Falling,
    Banner,
    DoBlock,
    /// Never chosen: `DoBlock` and `Door` come first, as in Structurize.
    DoDoor,
    Container,
    General,
}

fn prop<'a>(s: &'a BlockState, k: &str) -> Option<&'a str> {
    s.properties.get(k).map(String::as_str)
}

#[cfg(test)]
mod required_item_tests {
    use super::*;
    use crate::{MemoryWorld, WorkerBuilder};
    use structurize_blueprint::Blueprint;

    /// Explicit answers stand in for the runtime registry; no block-name
    /// classification or item-name guesses are used by these fixtures.
    struct RegistryRules;
    impl BlockRules for RegistryRules {
        fn can_float_in_air(&self, _: &BlockState) -> bool {
            true
        }
        fn is_weak_solid(&self, _: &BlockState) -> bool {
            false
        }
        fn is_good_floor(&self, _: &BlockState) -> bool {
            true
        }
        fn is_liquid_only(&self, _: &BlockState) -> bool {
            false
        }
        fn has_fluid(&self, _: &BlockState) -> bool {
            false
        }
        fn is_fluid_source(&self, _: &BlockState) -> bool {
            false
        }
        fn is_deco(&self, _: &BlockState) -> bool {
            false
        }
        fn is_falling(&self, _: &BlockState) -> bool {
            false
        }
        fn is_container(&self, _: &BlockState) -> bool {
            false
        }
        fn is_materially_textured(&self, _: &BlockState) -> bool {
            false
        }
        fn is_builder_undestroyable(&self, _: &BlockState) -> bool {
            false
        }
        fn is_dirt(&self, _: &BlockState) -> bool {
            false
        }
        fn item_for(&self, s: &BlockState) -> Option<ItemStack> {
            match s.name.as_str() {
                "test:door" => Some(ItemStack::of("test:door_item")),
                "test:bed" => Some(ItemStack::of("test:bed_item")),
                "test:slab" => Some(ItemStack::of("test:slab_item")),
                "test:container" => Some(ItemStack::of("test:container_item")),
                _ => None,
            }
        }
        fn entity_items(&self, _: &Compound) -> Option<Vec<ItemStack>> {
            None
        }
        fn is_mob(&self, _: &Compound) -> bool {
            false
        }
    }

    #[test]
    fn door_bed_and_double_slab_requirements_follow_java_handlers() {
        let blueprint = Blueprint::new(1, 1, 1);
        let rules = RegistryRules;
        let structure = Structure::new(&blueprint, Pos::new(0, 0, 0), &rules);
        let world = MemoryWorld::default();
        let builder = WorkerBuilder::default();
        let pos = Pos::new(0, 0, 0);
        let door = BlockState::new("test:door").with("half", "lower");
        assert_eq!(
            Handler::Door.required_items(&world, &structure, &builder, pos, &door, None),
            vec![ItemStack::of("test:door_item")]
        );
        let upper = door.clone().with("half", "upper");
        assert!(
            Handler::Door
                .required_items(&world, &structure, &builder, pos, &upper, None)
                .is_empty()
        );
        let bed = BlockState::new("test:bed").with("part", "foot");
        assert_eq!(
            Handler::Bed.required_items(&world, &structure, &builder, pos, &bed, None),
            vec![ItemStack::of("test:bed_item")]
        );
        let head = bed.clone().with("part", "head");
        assert!(
            Handler::Bed
                .required_items(&world, &structure, &builder, pos, &head, None)
                .is_empty()
        );
        // Building a double slab consumes two slabs.
        let slab = BlockState::new("test:slab").with("type", "double");
        assert_eq!(
            Handler::General.required_items(&world, &structure, &builder, pos, &slab, None),
            vec![ItemStack::new("test:slab_item", 2)]
        );
        let single = slab.with("type", "bottom");
        assert_eq!(
            Handler::General.required_items(&world, &structure, &builder, pos, &single, None),
            vec![ItemStack::of("test:slab_item")]
        );
        let chest = BlockState::new("test:container").with("type", "double");
        assert_eq!(
            Handler::General.required_items(&world, &structure, &builder, pos, &chest, None),
            vec![ItemStack::of("test:container_item")]
        );
    }

    #[test]
    fn container_requirements_include_item_and_contents_with_nbt() {
        let blueprint = Blueprint::new(1, 1, 1);
        let rules = RegistryRules;
        let structure = Structure::new(&blueprint, Pos::new(0, 0, 0), &rules);
        let world = MemoryWorld::default();
        let builder = WorkerBuilder::default();
        let state = BlockState::new("test:container");
        let te: Compound = [(
            "Items".into(),
            Value::List(vec![Value::Compound(
                [
                    ("id".into(), Value::String("test:gem".into())),
                    ("Count".into(), Value::Byte(3)),
                    (
                        "tag".into(),
                        Value::Compound([("mark".into(), Value::Int(7))].into()),
                    ),
                ]
                .into(),
            )]),
        )]
        .into();
        let items = Handler::Container.required_items(
            &world,
            &structure,
            &builder,
            Pos::new(0, 0, 0),
            &state,
            Some(&te),
        );
        assert_eq!(items[0], ItemStack::of("test:container_item"));
        assert_eq!(items[1].count, 3);
        assert_eq!(
            items[1].nbt.as_ref().unwrap().get("mark"),
            Some(&Value::Int(7))
        );
    }

    #[test]
    fn java_required_items_cover_all_handler_variants() {
        use crate::{CreativeBuilder, HeuristicRules, World};
        let blueprint = Blueprint::new(1, 1, 1);
        let rules = HeuristicRules;
        let structure = Structure::new(&blueprint, Pos::new(0, 0, 0), &rules);
        let mut world = MemoryWorld::default();
        let pos = Pos::new(0, 0, 0);
        world.set_block(Pos::new(0, -1, 0), BlockState::new("minecraft:stone"));
        let builder = WorkerBuilder::default();
        let scanning = CreativeBuilder::default();
        let cases = [
            (Handler::Air, BlockState::air(), None),
            (
                Handler::SolidSubstitution,
                BlockState::new(SOLID_SUBSTITUTION),
                Some("minecraft:dirt"),
            ),
            (Handler::Substitution, BlockState::new(SUBSTITUTION), None),
            (
                Handler::TagSubstitution,
                BlockState::new(TAG_SUBSTITUTION),
                None,
            ),
            (
                Handler::BlackListed,
                BlockState::new("test:blacklisted"),
                None,
            ),
            (
                Handler::FluidSubstitution,
                BlockState::new(FLUID_SUBSTITUTION),
                None,
            ),
            (
                Handler::Fire,
                BlockState::new("minecraft:fire"),
                Some("minecraft:flint_and_steel"),
            ),
            (
                Handler::GrassPath,
                BlockState::new("minecraft:dirt_path"),
                Some("minecraft:dirt"),
            ),
            (
                Handler::Grass,
                BlockState::new("minecraft:grass_block"),
                Some("minecraft:dirt"),
            ),
            (
                Handler::Door,
                BlockState::new("minecraft:oak_door").with("half", "lower"),
                Some("minecraft:oak_door"),
            ),
            (
                Handler::Bed,
                BlockState::new("minecraft:red_bed").with("part", "foot"),
                Some("minecraft:red_bed"),
            ),
            (
                Handler::DoublePlant,
                BlockState::new("minecraft:sunflower").with("half", "upper"),
                Some("minecraft:sunflower"),
            ),
            (Handler::Special, BlockState::new("minecraft:spawner"), None),
            (
                Handler::Hopper,
                BlockState::new("minecraft:hopper"),
                Some("minecraft:hopper"),
            ),
            (
                Handler::DripStone,
                BlockState::new("minecraft:pointed_dripstone"),
                Some("minecraft:pointed_dripstone"),
            ),
            (
                Handler::Falling,
                BlockState::new("minecraft:sand"),
                Some("minecraft:sand"),
            ),
            (
                Handler::Banner,
                BlockState::new("minecraft:red_banner"),
                None,
            ),
            (
                Handler::DoBlock,
                BlockState::new("domum_ornamentum:block"),
                None,
            ),
            (
                Handler::DoDoor,
                BlockState::new("domum_ornamentum:door").with("half", "upper"),
                None,
            ),
            (
                Handler::Container,
                BlockState::new("minecraft:chest"),
                Some("minecraft:chest"),
            ),
            (
                Handler::General,
                BlockState::new("minecraft:stone"),
                Some("minecraft:stone"),
            ),
        ];
        for (handler, state, expected) in cases {
            let actual = handler.required_items(&world, &structure, &builder, pos, &state, None);
            assert_eq!(
                actual,
                expected.map(ItemStack::of).into_iter().collect::<Vec<_>>(),
                "{handler:?}"
            );
        }
        let pot = BlockState::new("minecraft:potted_fern");
        assert_eq!(
            Handler::FlowerPot.required_items(&world, &structure, &builder, pos, &pot, None),
            vec![
                ItemStack::of("minecraft:flower_pot"),
                ItemStack::of("minecraft:fern")
            ]
        );
        assert_eq!(
            Handler::Substitution.required_items(
                &world,
                &structure,
                &scanning,
                pos,
                &BlockState::new(SUBSTITUTION),
                None
            ),
            vec![ItemStack::of(SUBSTITUTION)]
        );
    }
}

fn is_door(s: &BlockState) -> bool {
    s.properties.contains_key("hinge") && s.properties.contains_key("half")
}

impl Handler {
    /// `PlacementHandlers.getHandler`.
    pub fn for_state(structure: &Structure, s: &BlockState) -> Self {
        // TODO(Library) handlers.rs::Handler::for_state: state properties and
        // vanilla names cannot faithfully identify all modded Java block classes
        // (DoorBlock, BedBlock, DoublePlantBlock, FlowerPotBlock and BannerBlock).
        let r = structure.rules;
        let n = s.name.as_str();
        if n == "minecraft:air" {
            Self::Air
        } else if n == SOLID_SUBSTITUTION {
            Self::SolidSubstitution
        } else if n == SUBSTITUTION {
            Self::Substitution
        } else if n == TAG_SUBSTITUTION {
            Self::TagSubstitution
        } else if r.is_blueprint_blacklisted(s) {
            Self::BlackListed
        } else if n == FLUID_SUBSTITUTION {
            Self::FluidSubstitution
        } else if n == "minecraft:fire" {
            Self::Fire
        } else if n == "minecraft:dirt_path" {
            Self::GrassPath
        } else if n == "minecraft:grass_block" || n == "minecraft:dirt" {
            Self::Grass
        } else if is_door(s) {
            Self::Door
        } else if s.properties.contains_key("part") && s.properties.contains_key("occupied") {
            Self::Bed
        } else if crate::rules::is_double_plant(n) {
            Self::DoublePlant
        } else if matches!(
            n,
            "minecraft:end_portal" | "minecraft:spawner" | "minecraft:dragon_egg"
        ) {
            Self::Special
        } else if n == "minecraft:flower_pot" || n.starts_with("minecraft:potted_") {
            Self::FlowerPot
        } else if n == "minecraft:hopper" {
            Self::Hopper
        } else if n == "minecraft:pointed_dripstone" {
            Self::DripStone
        } else if r.is_falling(s) {
            Self::Falling
        } else if s.namespace() == "minecraft" && n.ends_with("_banner") && !n.contains("_wall_") {
            Self::Banner
        } else if r.is_materially_textured(s) {
            Self::DoBlock
        } else if r.is_container(s) {
            Self::Container
        } else {
            Self::General
        }
    }

    /// `IPlacementHandler.handle`.
    pub fn handle(
        self,
        world: &mut dyn World,
        st: &Structure,
        b: &mut dyn Builder,
        pos: Pos,
        state: &BlockState,
        te: Option<&Compound>,
    ) -> Action {
        let rules = st.rules;
        match self {
            Self::FluidSubstitution => {
                if !b.fancy() {
                    world.set_block(pos, state.clone());
                    return Action::Pass;
                }
                let current = world.block(pos);
                if current.properties.contains_key("waterlogged") {
                    world.set_block(pos, current.with("waterlogged", "true"));
                } else {
                    world.set_block(pos, world.dimension_fluid());
                }
                Action::Pass
            }
            Self::Fire => simple_placement(world, rules, pos, state, None),
            Self::Falling => {
                if world.block(pos) == *state {
                    return Action::Pass;
                }
                if !rules.is_any_solid(&world.block(below(pos))) {
                    let support = b.solid_block_for(pos);
                    world.set_block(below(pos), support);
                }
                if place_block(world, rules, pos, state, te) {
                    Action::Success
                } else {
                    Action::Deny
                }
            }
            Self::Grass => simple_placement(world, rules, pos, state, None),
            Self::GrassPath => simple_placement(world, rules, pos, state, te),
            Self::Door => {
                if prop(state, "half") == Some("lower") {
                    simple_placement(world, rules, pos, state, te)
                } else {
                    Action::Pass
                }
            }
            Self::Bed => {
                if prop(state, "part") == Some("foot") {
                    simple_placement(world, rules, pos, state, te)
                } else {
                    Action::Pass
                }
            }
            Self::DoublePlant => {
                if prop(state, "half") == Some("lower") {
                    simple_placement(world, rules, pos, state, te)
                } else {
                    Action::Pass
                }
            }
            Self::Special | Self::BlackListed => Action::Pass,
            Self::FlowerPot => {
                if world.block(pos).name == "minecraft:flower_pot" {
                    world.remove_block(pos);
                }
                simple_placement(world, rules, pos, state, te)
            }
            Self::Air => {
                if !world.block(pos).is_air() {
                    world.remove_non_living_entities_in(pos);
                    world.remove_block(pos);
                }
                Action::Pass
            }
            Self::General => {
                if world.block(pos) == *state {
                    world.remove_block(pos);
                    place_block(world, rules, pos, state, te);
                    return Action::Pass;
                }
                if place_block(world, rules, pos, state, te) {
                    Action::Success
                } else {
                    Action::Deny
                }
            }
            Self::Container => {
                if place_block(world, rules, pos, state, te) {
                    Action::Success
                } else {
                    Action::Deny
                }
            }
            Self::Hopper => {
                let enabled = !world.has_neighbor_signal(pos);
                let state = state.clone().with("enabled", enabled.to_string());
                Self::Container.handle(world, st, b, pos, &state, te)
            }
            Self::Banner => {
                if world.block(pos) == *state {
                    place_block_entity(world, pos, te);
                    return Action::Pass;
                }
                if place_block(world, rules, pos, state, te) {
                    Action::Success
                } else {
                    Action::Deny
                }
            }
            Self::DripStone => handle_dripstone(world, st, pos, state),
            Self::SolidSubstitution => {
                let to_place = if b.fancy() {
                    b.solid_block_for(pos)
                } else {
                    state.clone()
                };
                if world.set_block(pos, to_place) {
                    Action::Success
                } else {
                    Action::Pass
                }
            }
            Self::Substitution => {
                if !b.fancy() {
                    world.set_block(pos, state.clone());
                }
                Action::Pass
            }
            Self::TagSubstitution => {
                if b.fancy() {
                    return match replacement(te) {
                        Some((r_state, r_te)) => {
                            let h = Self::for_state(st, &r_state);
                            if h == Self::TagSubstitution {
                                Action::Pass // recursive data
                            } else {
                                h.handle(world, st, b, pos, &r_state, Some(&r_te))
                            }
                        }
                        None => Action::Pass, // faulty block without data
                    };
                }
                if world.block(pos) == *state {
                    world.remove_block(pos);
                    world.set_block(pos, state.clone());
                    place_block_entity(world, pos, te);
                    return Action::Pass;
                }
                if !world.set_block(pos, state.clone()) {
                    return Action::Deny;
                }
                place_block_entity(world, pos, te);
                Action::Success
            }
            Self::DoBlock => {
                if world.block(pos) == *state {
                    world.remove_block(pos);
                }
                if !world.set_block(pos, state.clone()) {
                    return Action::Pass;
                }
                place_block_entity(world, pos, te);
                Action::Success
            }
            Self::DoDoor => {
                if prop(state, "half") == Some("lower") {
                    if world.block(pos) == *state {
                        world.remove_block(pos);
                        world.remove_block(above(pos));
                    }
                    world.set_block(pos, state.clone().with("half", "lower"));
                    world.set_block(above(pos), state.clone().with("half", "upper"));
                    place_block_entity(world, pos, te);
                    place_block_entity(world, above(pos), te);
                }
                Action::Success
            }
        }
    }

    /// `IPlacementHandler.getRequiredItems`.
    pub fn required_items(
        self,
        world: &dyn World,
        st: &Structure,
        b: &dyn Builder,
        pos: Pos,
        state: &BlockState,
        te: Option<&Compound>,
    ) -> Vec<ItemStack> {
        let rules = st.rules;
        let item = |s: &BlockState| {
            rules
                .item_for(s)
                .map(|mut stack| {
                    // TODO(Library) handlers.rs::Handler::required_items: identify
                    // modded SlabBlock instances without inferring from their names.
                    if (s.name.ends_with("_slab") || s.name.ends_with(":slab"))
                        && prop(s, "type") == Some("double")
                    {
                        stack.count = stack.count.saturating_mul(2);
                    }
                    stack
                })
                .into_iter()
                .collect::<Vec<_>>()
        };
        let te_items = |s: &BlockState| {
            te.map(|t| rules.items_in_block_entity(t, s))
                .unwrap_or_default()
        };
        let mut items = match self {
            Self::FluidSubstitution => {
                if !b.fancy() {
                    vec![ItemStack::of(state.name.clone())]
                } else if world.dimension_fluid().name == "minecraft:lava" {
                    vec![ItemStack::of("minecraft:lava_bucket")]
                } else {
                    Vec::new() // water is free
                }
            }
            Self::Fire => vec![ItemStack::of("minecraft:flint_and_steel")],
            Self::Falling => {
                let mut v = te_items(state);
                v.extend(item(state));
                if !rules.is_any_solid(&world.block(below(pos))) {
                    let support = b.solid_block_for(pos);
                    let h = Self::for_state(st, &support);
                    if h != Self::Falling {
                        v.extend(h.required_items(world, st, b, pos, &support, te));
                    }
                }
                v
            }
            Self::Grass => {
                if b.fancy() {
                    vec![ItemStack::of("minecraft:dirt")]
                } else {
                    vec![ItemStack::of(state.name.clone())]
                }
            }
            Self::GrassPath => {
                if !b.fancy() {
                    vec![ItemStack::of(state.name.clone())]
                } else if world.block(pos).name == "minecraft:dirt" {
                    Vec::new()
                } else {
                    vec![ItemStack::of("minecraft:dirt")]
                }
            }
            Self::Door => {
                if prop(state, "half") == Some("lower") {
                    item(state)
                } else {
                    Vec::new()
                }
            }
            Self::Bed => {
                if prop(state, "part") == Some("foot") {
                    item(state)
                } else {
                    Vec::new()
                }
            }
            Self::DoublePlant => item(state),
            Self::Special | Self::BlackListed | Self::Air => Vec::new(),
            Self::FlowerPot => {
                let mut v = Vec::new();
                if world.block(pos).name != "minecraft:flower_pot" {
                    v.extend(item(state));
                }
                v.extend(rules.flower_pot_content(state).map(ItemStack::of));
                v
            }
            Self::General | Self::DripStone => {
                let mut v = te_items(state);
                v.extend(item(state));
                v
            }
            Self::Container | Self::Hopper => {
                let mut v = item(state);
                v.extend(te_items(state));
                v
            }
            Self::Banner => {
                let mut v = te_items(state);
                // Structurize adds the banner itself only when it is already placed
                if world.block(pos) == *state {
                    v.extend(item(state));
                }
                v
            }
            Self::SolidSubstitution => {
                if b.fancy() {
                    item(&b.solid_block_for(pos))
                } else {
                    vec![ItemStack::of(SOLID_SUBSTITUTION)]
                }
            }
            Self::Substitution => {
                if b.fancy() {
                    Vec::new()
                } else {
                    vec![ItemStack::of(SUBSTITUTION)]
                }
            }
            Self::TagSubstitution => {
                if b.fancy() {
                    match replacement(te) {
                        Some((r_state, r_te)) => {
                            let h = Self::for_state(st, &r_state);
                            if h == Self::TagSubstitution {
                                Vec::new()
                            } else {
                                h.required_items(world, st, b, pos, &r_state, Some(&r_te))
                            }
                        }
                        None => Vec::new(),
                    }
                } else {
                    let mut v = te_items(state);
                    v.extend(item(state));
                    v
                }
            }
            Self::DoBlock => te
                .and_then(|t| rules.materialized_item(state, t))
                .into_iter()
                .collect(),
            Self::DoDoor => {
                if prop(state, "half") == Some("lower") {
                    te.and_then(|t| rules.materialized_item(state, t))
                        .into_iter()
                        .collect()
                } else {
                    Vec::new()
                }
            }
        };
        items.retain(|i| !i.is_empty());
        items
    }

    /// `IPlacementHandler.doesWorldStateMatchBlueprintState` (handler part).
    /// `be` is `(world block entity, blueprint block entity data)` when the blueprint has data.
    pub fn matches(
        self,
        st: &Structure,
        b: &dyn Builder,
        world_state: &BlockState,
        bp_state: &BlockState,
        be: Option<(Option<&Compound>, &Compound)>,
    ) -> bool {
        let rules = st.rules;
        match self {
            Self::FluidSubstitution => {
                rules.is_fluid_source(world_state)
                    || world_state.properties.contains_key("waterlogged")
                    || rules.is_any_solid(world_state)
            }
            Self::Grass => {
                if b.fancy() {
                    rules.is_dirt(world_state)
                } else {
                    world_state == bp_state
                }
            }
            Self::Door => {
                if world_state.name != bp_state.name {
                    return false;
                }
                if b.fancy() {
                    door_props_match(world_state, bp_state)
                } else {
                    world_state == bp_state
                }
            }
            Self::Special | Self::BlackListed => true,
            Self::FlowerPot => world_state == bp_state,
            Self::Air => world_state.name == "minecraft:air",
            Self::Banner => false,
            Self::DripStone => world_state.name == bp_state.name,
            Self::SolidSubstitution => {
                world_state == bp_state || b.fancy() && rules.is_good_floor(world_state)
            }
            Self::Substitution => b.fancy() || world_state == bp_state,
            Self::TagSubstitution => {
                if !b.fancy() {
                    return false; // always paste over to repair data
                }
                let Some((world_be, data)) = be else {
                    return true;
                };
                match replacement(Some(data)) {
                    Some((r_state, r_te)) => {
                        let h = Self::for_state(st, &r_state);
                        if h == Self::TagSubstitution {
                            return true;
                        }
                        let inner = (!r_te.is_empty()).then_some((world_be, &r_te));
                        h.matches(st, b, world_state, &r_state, inner)
                    }
                    None => true,
                }
            }
            Self::DoBlock => {
                let fence_like = ["_wall", "_fence", "_fence_gate", "paperwall", "_pane"]
                    .iter()
                    .any(|w| bp_state.name.contains(w));
                if bp_state.name == world_state.name && fence_like && compare_be_data(be) {
                    return true;
                }
                world_state == bp_state && compare_be_data(be)
            }
            Self::DoDoor => {
                if world_state.name == bp_state.name {
                    if b.fancy() {
                        if !door_props_match(world_state, bp_state) {
                            return false;
                        }
                    } else if world_state != bp_state {
                        return false;
                    }
                }
                compare_be_data(be)
            }
            Self::Fire
            | Self::Falling
            | Self::GrassPath
            | Self::Bed
            | Self::DoublePlant
            | Self::General
            | Self::Container
            | Self::Hopper => world_state == bp_state,
        }
    }

    /// `IPlacementHandler.handleRemoval`.
    pub fn handle_removal(
        self,
        world: &mut dyn World,
        st: &Structure,
        b: &mut dyn Builder,
        pos: Pos,
    ) {
        if self == Self::FluidSubstitution {
            let state = world.block(pos);
            let keep = prop(&state, "waterlogged") == Some("false")
                && world.dimension_fluid().name == "minecraft:water";
            if keep {
                return;
            }
        }
        if !b.creative() {
            let drops = st.rules.drops(&world.block(pos));
            b.receive(drops);
        }
        world.remove_block(pos);
    }
}

/// `IPlacementHandler.doesWorldStateMatchBlueprintState` (static part).
pub fn world_matches_blueprint(
    world: &dyn World,
    st: &Structure,
    b: &dyn Builder,
    world_pos: Pos,
    bp_state: &BlockState,
    bp_te: Option<&Compound>,
) -> bool {
    let handler = Handler::for_state(st, bp_state);
    let world_te;
    let be = match bp_te {
        Some(data) => {
            world_te = world.block_entity(world_pos);
            if world_te.is_none() && bp_state.name != TAG_SUBSTITUTION {
                return false;
            }
            Some((world_te.as_ref(), data))
        }
        None => None,
    };
    handler.matches(st, b, &world.block(world_pos), bp_state, be)
}

fn door_props_match(world: &BlockState, bp: &BlockState) -> bool {
    world
        .properties
        .iter()
        .all(|(k, v)| match bp.properties.get(k) {
            None => false,
            Some(bv) => bv == v || k == "open" || k == "powered",
        })
}

/// `DoBlockPlacementHandler.compareBEData`: the world block entity carries the same textures.
fn compare_be_data(be: Option<(Option<&Compound>, &Compound)>) -> bool {
    let Some((Some(world_te), data)) = be else {
        return false;
    };
    if !matches!(world_te.get("id"), Some(Value::String(id)) if id == "domum_ornamentum:materially_retexturable")
    {
        return false;
    }
    let source = data
        .get("textureData")
        .or_else(|| data.get("originalTextureData"));
    match source {
        Some(expected) => world_te.get("textureData") == Some(expected),
        None => false,
    }
}

/// `BlockEntityTagSubstitution.ReplacementBlock` data: `(state, block entity)`.
fn replacement(te: Option<&Compound>) -> Option<(BlockState, Compound)> {
    let Some(Value::Compound(r)) = te?.get("replacement") else {
        return None;
    };
    let Some(Value::Compound(b)) = r.get("b") else {
        return None;
    };
    let Some(Value::String(name)) = b.get("Name") else {
        return None;
    };
    let mut state = BlockState::new(name.clone());
    if let Some(Value::Compound(props)) = b.get("Properties") {
        for (k, v) in props {
            if let Value::String(v) = v {
                state.properties.insert(k.clone(), v.clone());
            }
        }
    }
    let e = match r.get("e") {
        Some(Value::Compound(e)) => e.clone(),
        _ => Compound::new(),
    };
    Some((state, e))
}

fn below(p: Pos) -> Pos {
    Pos::new(p.x, p.y - 1, p.z)
}

fn above(p: Pos) -> Pos {
    Pos::new(p.x, p.y + 1, p.z)
}

/// `PlacementHandlers.handleTileEntityPlacement`.
pub fn place_block_entity(world: &mut dyn World, pos: Pos, te: Option<&Compound>) {
    if let Some(te) = te {
        world.set_block_entity(pos, te.clone());
    }
}

/// `PlacementHandlers.handleBlockPlacement`: sets the block, its block entity, then lets the
/// block react (`Block.setPlacedBy`, e.g. doors adding their upper half).
pub fn place_block(
    world: &mut dyn World,
    rules: &dyn BlockRules,
    pos: Pos,
    state: &BlockState,
    te: Option<&Compound>,
) -> bool {
    let ok = world.set_block(pos, state.clone());
    if ok {
        place_block_entity(world, pos, te);
        rules.placed_by(world, pos, state);
    }
    ok
}

/// `PlacementHandlers.simplePlacement`.
fn simple_placement(
    world: &mut dyn World,
    rules: &dyn BlockRules,
    pos: Pos,
    state: &BlockState,
    te: Option<&Compound>,
) -> Action {
    if world.block(pos).name == state.name {
        place_block_entity(world, pos, te);
        return Action::Pass;
    }
    if place_block(world, rules, pos, state, te) {
        Action::Success
    } else {
        Action::Deny
    }
}

/// `DripStoneBlockPlacementHandler.handle`: tips place the whole dripstone column.
fn handle_dripstone(world: &mut dyn World, st: &Structure, pos: Pos, state: &BlockState) -> Action {
    let rules = st.rules;
    if world.block(pos) == *state {
        return Action::Pass;
    }
    let thickness = prop(state, "thickness").unwrap_or("");
    if thickness != "tip" && thickness != "tip_merge" {
        return Action::Pass;
    }
    let up = prop(state, "vertical_direction") == Some("up");
    // direction opposite to the tip
    let dir: i32 = if up { -1 } else { 1 };
    let local = st.local_from_world(pos);
    let mut place_column = |d: i32| {
        let first = Pos::new(local.x, local.y + d, local.z);
        let second = Pos::new(local.x, local.y + 2 * d, local.z);
        if let Some(fs) = st
            .state_at(first)
            .filter(|s| s.name == "minecraft:pointed_dripstone")
            .cloned()
        {
            if let Some(ss) = st
                .state_at(second)
                .filter(|s| s.name == "minecraft:pointed_dripstone")
                .cloned()
            {
                place_block(
                    world,
                    rules,
                    Pos::new(pos.x, pos.y + 2 * d, pos.z),
                    &ss,
                    None,
                );
            }
            place_block(world, rules, Pos::new(pos.x, pos.y + d, pos.z), &fs, None);
        }
    };
    if thickness == "tip_merge" {
        place_column(-dir);
    }
    place_column(dir);
    place_block(world, rules, pos, state, None);
    Action::Success
}
