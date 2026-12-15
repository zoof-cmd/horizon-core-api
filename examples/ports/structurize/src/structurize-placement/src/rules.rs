//! What the placement code needs to know about blocks, items and entities.
//!
//! In Java these answers come from Minecraft itself (block classes, collision shapes, tags,
//! the block-to-item map, loot tables). Here they sit behind [`BlockRules`] so that the
//! platform (a Rust server with generated block data, or an own engine) can answer them.
//! [`HeuristicRules`] answers from block names and is good enough for tests and tools.

use fastnbt::Value;
use structurize_blueprint::{BlockState, Compound, Direction, Pos};

use crate::world::World;

pub const SUBSTITUTION: &str = "structurize:blocksubstitution";
pub const SOLID_SUBSTITUTION: &str = "structurize:blocksolidsubstitution";
pub const FLUID_SUBSTITUTION: &str = "structurize:blockfluidsubstitution";
pub const TAG_SUBSTITUTION: &str = "structurize:blocktagsubstitution";

#[derive(Debug, Clone, PartialEq)]
pub struct ItemStack {
    pub id: String,
    pub count: u32,
    /// Legacy Java item `tag` (pre data components).
    pub nbt: Option<Compound>,
    /// Datafixed item components, kept distinct from the legacy tag.
    pub components: Option<Compound>,
}

impl ItemStack {
    pub fn new(id: impl Into<String>, count: u32) -> Self {
        Self {
            id: id.into(),
            count,
            nbt: None,
            components: None,
        }
    }

    pub fn of(id: impl Into<String>) -> Self {
        Self::new(id, 1)
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0 || self.id == "minecraft:air"
    }
}

/// Block, item and entity knowledge used by placement handlers and build stages.
pub trait BlockRules {
    /// `BlockUtils.canBlockFloatInAir`: the block survives without support.
    fn can_float_in_air(&self, s: &BlockState) -> bool;
    /// `BlockUtils.isWeakSolidBlock`: may fall or decay, but can support other blocks.
    fn is_weak_solid(&self, s: &BlockState) -> bool;
    fn is_any_solid(&self, s: &BlockState) -> bool {
        self.can_float_in_air(s) || self.is_weak_solid(s)
    }
    /// `BlockUtils.isGoodFloorBlock`: full block usable as floor (and as solid placeholder).
    fn is_good_floor(&self, s: &BlockState) -> bool;
    /// Water, lava, bubble column (`BlockUtils.isLiquidOnlyBlock`).
    fn is_liquid_only(&self, s: &BlockState) -> bool;
    /// The block's fluid state is not empty (liquids, waterlogged blocks, kelp...).
    fn has_fluid(&self, s: &BlockState) -> bool;
    /// The block's fluid state is a source.
    fn is_fluid_source(&self, s: &BlockState) -> bool;
    /// Blocks in `structurize:blueprint_blacklist`.
    fn is_blueprint_blacklisted(&self, _s: &BlockState) -> bool {
        false
    }
    /// MineColonies `decoblocks` tag (plus the fluid placeholder): placed in the decoration stage.
    fn is_deco(&self, s: &BlockState) -> bool;
    /// `FallingBlock` / `Fallable`.
    fn is_falling(&self, s: &BlockState) -> bool;
    /// `BaseEntityBlock` (containers and other block-entity blocks without a special handler).
    fn is_container(&self, s: &BlockState) -> bool;
    /// Domum Ornamentum's `IMateriallyTexturedBlock`.
    fn is_materially_textured(&self, s: &BlockState) -> bool;
    /// `IBuilderUndestroyable` (colony huts, field and decoration controllers) and bedrock.
    fn is_builder_undestroyable(&self, s: &BlockState) -> bool;
    /// `BlockTags.DIRT`.
    fn is_dirt(&self, s: &BlockState) -> bool;
    /// `BlockUtils.getItemStackFromBlockState`.
    fn item_for(&self, s: &BlockState) -> Option<ItemStack>;
    /// `ItemStackUtils.getItemStacksOfTileEntity`: inventory and other item contents.
    fn items_in_block_entity(&self, te: &Compound, _s: &BlockState) -> Vec<ItemStack> {
        // TODO(Library) rules.rs::BlockRules::items_in_block_entity: Java can
        // load an out-of-world block entity and enumerate its item capabilities.
        // The SDK only exposes live block entities, so this reads the Items list.
        inventory_items(te)
    }
    /// The textured item a Domum Ornamentum block needs (`BlockUtils.getMaterializedItemStack`).
    fn materialized_item(&self, s: &BlockState, te: &Compound) -> Option<ItemStack> {
        // TODO(Port) rules.rs::BlockRules::materialized_item: Domum Ornamentum's
        // materialized-item factory is not connected; copying textureData alone
        // cannot reproduce arbitrary modded materialized stacks.
        let mut item = self.item_for(s)?;
        if let Some(t) = te.get("textureData") {
            let mut nbt = Compound::new();
            nbt.insert("textureData".into(), t.clone());
            item.nbt = Some(nbt);
        }
        Some(item)
    }
    /// The block a flower pot holds (`FlowerPotBlock.getContent`), e.g. `minecraft:potted_fern` → `minecraft:fern`.
    fn flower_pot_content(&self, s: &BlockState) -> Option<String> {
        // TODO(Library) rules.rs::BlockRules::flower_pot_content: the SDK has
        // no FlowerPotBlock.getContent metadata for arbitrary modded pots.
        s.name
            .strip_prefix("minecraft:potted_")
            .map(|c| format!("minecraft:{c}"))
    }
    /// Items an entity costs (`ItemStackUtils.getListOfStackForEntity`); `None` for unknown entities.
    fn entity_items(&self, e: &Compound) -> Option<Vec<ItemStack>>;
    /// The entity is a `Mob` (not placed by survival builders).
    fn is_mob(&self, e: &Compound) -> bool;
    /// What breaking the block yields (`BlockUtils.getBlockDrops`).
    fn drops(&self, s: &BlockState) -> Vec<ItemStack> {
        self.item_for(s).into_iter().collect()
    }
    /// `Block.setPlacedBy`: doors and double plants add their upper half, beds their head.
    fn placed_by(&self, world: &mut dyn World, pos: Pos, s: &BlockState) {
        let half = s.properties.get("half").map(String::as_str);
        // Doors place their upper half. MineColonies gates (`AbstractBlockGate`) extend doors, but
        // their `setPlacedBy` only fills the gate when the stack holds more than one item, and
        // placement passes a single item, so nothing extra is placed.
        let is_gate = s.name.starts_with("minecolonies:gate_");
        let is_double_block =
            !is_gate && s.properties.contains_key("hinge") || is_double_plant(&s.name);
        if is_double_block && half == Some("lower") {
            world.set_block(
                Pos::new(pos.x, pos.y + 1, pos.z),
                s.clone().with("half", "upper"),
            );
        }
        if s.properties.get("part").is_some_and(|p| p == "foot")
            && let Some(d) = s.properties.get("facing").and_then(|f| Direction::parse(f))
        {
            let (dx, dz) = match d {
                Direction::North => (0, -1),
                Direction::South => (0, 1),
                Direction::West => (-1, 0),
                Direction::East => (1, 0),
                _ => (0, 0),
            };
            world.set_block(
                Pos::new(pos.x + dx, pos.y, pos.z + dz),
                s.clone().with("part", "head"),
            );
        }
    }
}

/// `DoublePlantBlock` subclasses.
pub fn is_double_plant(name: &str) -> bool {
    matches!(
        name,
        "minecraft:tall_grass"
            | "minecraft:large_fern"
            | "minecraft:sunflower"
            | "minecraft:lilac"
            | "minecraft:rose_bush"
            | "minecraft:peony"
            | "minecraft:tall_seagrass"
            | "minecraft:pitcher_plant"
    )
}

/// Item stacks in an `Items` list (`{id, Count}` entries).
pub fn inventory_items(te: &Compound) -> Vec<ItemStack> {
    let Some(Value::List(items)) = te.get("Items") else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|v| {
            let Value::Compound(c) = v else { return None };
            let Value::String(id) = c.get("id")? else {
                return None;
            };
            let count = match c.get("count").or_else(|| c.get("Count")) {
                Some(Value::Byte(n)) => u32::try_from(*n).unwrap_or(0),
                Some(Value::Int(n)) => u32::try_from(*n).unwrap_or(0),
                _ => 1,
            };
            let nbt = match c.get("tag") {
                Some(Value::Compound(t)) => Some(t.clone()),
                _ => None,
            };
            let components = match c.get("components") {
                Some(Value::Compound(c)) => Some(c.clone()),
                _ => None,
            };
            Some(ItemStack {
                id: id.clone(),
                count,
                nbt,
                components,
            })
        })
        .filter(|s| !s.is_empty())
        .collect()
}

/// Name-based answers for vanilla 1.20.1, Structurize, MineColonies and Domum Ornamentum blocks.
///
/// Built from the tags shipped with Structurize (`weak_solid_blocks`, `unsuitable_solid_for_placeholder`,
/// `good_solid_for_placeholder`) and MineColonies (`decoblocks`), plus name patterns for vanilla
/// block classes. A platform with real block data should implement [`BlockRules`] itself.
#[derive(Debug, Default, Clone)]
pub struct HeuristicRules;

fn path(s: &BlockState) -> &str {
    s.name.split_once(':').map_or(s.name.as_str(), |(_, p)| p)
}

fn is_leaves(s: &BlockState) -> bool {
    s.name.ends_with("_leaves")
}

fn is_true(s: &BlockState, prop: &str) -> bool {
    s.properties.get(prop).is_some_and(|v| v == "true")
}

const FALLING: &[&str] = &[
    "minecraft:sand",
    "minecraft:red_sand",
    "minecraft:suspicious_sand",
    "minecraft:gravel",
    "minecraft:suspicious_gravel",
    "minecraft:dragon_egg",
    "minecraft:anvil",
    "minecraft:chipped_anvil",
    "minecraft:damaged_anvil",
    "minecraft:pointed_dripstone",
    "minecolonies:blockconstructiontape",
];

/// Vanilla blocks that need support (`canSurvive` is not always true) or are not solid at all.
const NEEDS_SUPPORT_PATTERNS: &[&str] = &[
    "torch",
    "sign",
    "banner",
    "button",
    "lever",
    "pressure_plate",
    "carpet",
    "rail",
    "door",
    "bed",
    "sapling",
    "flower",
    "tulip",
    "orchid",
    "allium",
    "bluet",
    "daisy",
    "dandelion",
    "poppy",
    "cornflower",
    "lily_of_the_valley",
    "wither_rose",
    "sunflower",
    "lilac",
    "rose_bush",
    "peony",
    "fern",
    "dead_bush",
    "vine",
    "ladder",
    "redstone_wire",
    "repeater",
    "comparator",
    "tripwire",
    "candle",
    "sea_pickle",
    "cactus",
    "sugar_cane",
    "bamboo",
    "kelp",
    "seagrass",
    "lily_pad",
    "cake",
    "coral",
    "lantern",
    "bell",
    "dripleaf",
    "wheat",
    "carrots",
    "potatoes",
    "beetroots",
    "nether_wart",
    "azalea",
    "cocoa",
    "lichen",
    "pink_petals",
    "hanging_roots",
    "spore_blossom",
    "torchflower",
    "pitcher",
    "frogspawn",
    "mushroom",
    "fungus",
    "roots",
    "sprouts",
    "stem",
    "berry_bush",
    "cave_vines",
    "big_dripleaf",
    "snow",
    "moss_carpet",
    "chorus_flower",
    "chorus_plant",
    "head",
    "skull",
    "propagule",
];

const NOT_SOLID: &[&str] = &[
    "minecraft:air",
    "minecraft:cave_air",
    "minecraft:void_air",
    "minecraft:water",
    "minecraft:lava",
    "minecraft:bubble_column",
    "minecraft:fire",
    "minecraft:soul_fire",
    "minecraft:grass",
    "minecraft:short_grass",
    "minecraft:tall_grass",
    "minecraft:light",
    "minecraft:structure_void",
    "minecraft:moving_piston",
    "minecraft:piston_head",
    "minecraft:end_portal",
    "minecraft:nether_portal",
    "minecraft:cobweb",
    "minecraft:powder_snow",
];

/// MineColonies `decoblocks` tag: explicit blocks plus `#minecraft:banners`, `#signs`, `#campfires`.
const DECO: &[&str] = &[
    "minecraft:dead_brain_coral_block",
    "minecraft:dead_bubble_coral_block",
    "minecraft:dead_fire_coral_block",
    "minecraft:dead_horn_coral_block",
    "minecraft:dead_tube_coral_block",
    "minecraft:brain_coral_block",
    "minecraft:bubble_coral_block",
    "minecraft:fire_coral_block",
    "minecraft:horn_coral_block",
    "minecraft:tube_coral_block",
    "minecraft:bell",
    "minecraft:lantern",
    "minecolonies:gate_wood",
    "minecolonies:gate_iron",
];

const CONTAINERS: &[&str] = &[
    "chest",
    "barrel",
    "furnace",
    "smoker",
    "hopper",
    "dropper",
    "dispenser",
    "brewing_stand",
    "shulker_box",
    "lectern",
    "chiseled_bookshelf",
    "beehive",
    "bee_nest",
    "jukebox",
    "campfire",
    "decorated_pot",
    "enchanting_table",
    "beacon",
    "conduit",
    "command_block",
    "structure_block",
    "jigsaw",
    "daylight_detector",
    "sculk_sensor",
    "sculk_catalyst",
    "sculk_shrieker",
    "ender_chest",
    "trapped_chest",
    "bell",
    "sign",
    "head",
    "skull",
    "suspicious_sand",
    "suspicious_gravel",
];

impl HeuristicRules {
    fn needs_support(&self, s: &BlockState) -> bool {
        let p = path(s);
        // full blocks that merely share a word with supported ones
        if matches!(
            p,
            "mushroom_stem"
                | "snow_block"
                | "bamboo_block"
                | "stripped_bamboo_block"
                | "bamboo_planks"
                | "bamboo_mosaic"
        ) || p.ends_with("coral_block")
            || p.ends_with("mushroom_block")
            || p.starts_with("bamboo_")
                && !p.ends_with("sapling")
                && !p.ends_with("door")
                && !p.ends_with("sign")
            || p.starts_with("flowering_azalea_leaves")
            || p.starts_with("azalea_leaves")
            || p == "redstone_lamp"
            || p.ends_with("_stairs")
            || p.ends_with("_slab")
            || p.ends_with("trapdoor")
        {
            return false;
        }
        NEEDS_SUPPORT_PATTERNS.iter().any(|w| p.contains(w))
    }
}

impl BlockRules for HeuristicRules {
    fn can_float_in_air(&self, s: &BlockState) -> bool {
        if is_leaves(s) {
            return is_true(s, "persistent");
        }
        if NOT_SOLID.contains(&s.name.as_str()) || self.is_falling(s) {
            return false;
        }
        match s.namespace() {
            "structurize" => s.name != FLUID_SUBSTITUTION,
            "minecraft" => !self.needs_support(s),
            "minecolonies" => {
                !matches!(
                    path(s),
                    "colony_banner"
                        | "colony_wall_banner"
                        | "blockconstructiontape"
                        | "gate_wood"
                        | "gate_iron"
                        | "durum"
                ) && !path(s).starts_with("blockminecolonies")
                    || path(s) == "blockminecoloniesrack"
            }
            "domum_ornamentum" => !path(s).ends_with("door"),
            _ => true,
        }
    }

    fn is_weak_solid(&self, s: &BlockState) -> bool {
        if is_leaves(s) {
            return !is_true(s, "persistent");
        }
        // structurize:weak_solid_blocks = leaves, sand, gravel, dragon egg, anvils, concrete powder
        FALLING[..9].contains(&s.name.as_str()) || s.name.ends_with("_concrete_powder")
    }

    fn is_good_floor(&self, s: &BlockState) -> bool {
        if s.name == "minecraft:farmland" {
            return true; // good_solid_for_placeholder
        }
        if is_leaves(s) {
            return false; // unsuitable_solid_for_placeholder
        }
        let p = path(s);
        s.namespace() == "minecraft"
            && self.can_float_in_air(s)
            && !self.is_container(s)
            && ![
                "_stairs",
                "_slab",
                "_fence",
                "_fence_gate",
                "_wall",
                "_pane",
                "trapdoor",
                "glass",
                "_bars",
                "chain",
                "lantern",
                "anvil",
            ]
            .iter()
            .any(|w| p.contains(w))
            && !is_true(s, "waterlogged")
    }

    fn is_liquid_only(&self, s: &BlockState) -> bool {
        matches!(
            s.name.as_str(),
            "minecraft:water" | "minecraft:lava" | "minecraft:bubble_column"
        )
    }

    fn has_fluid(&self, s: &BlockState) -> bool {
        self.is_liquid_only(s)
            || is_true(s, "waterlogged")
            || matches!(
                s.name.as_str(),
                "minecraft:kelp"
                    | "minecraft:kelp_plant"
                    | "minecraft:seagrass"
                    | "minecraft:tall_seagrass"
            )
    }

    fn is_fluid_source(&self, s: &BlockState) -> bool {
        match s.name.as_str() {
            "minecraft:water" | "minecraft:lava" => {
                s.properties.get("level").is_none_or(|l| l == "0")
            }
            _ => self.has_fluid(s) && s.name != "minecraft:bubble_column",
        }
    }

    fn is_blueprint_blacklisted(&self, _s: &BlockState) -> bool {
        false // the tag is empty in Structurize
    }

    fn is_deco(&self, s: &BlockState) -> bool {
        s.name == FLUID_SUBSTITUTION
            || DECO.contains(&s.name.as_str())
            || s.namespace() == "minecraft"
                && (s.name.ends_with("_banner")
                    || s.name.ends_with("_sign")
                    || s.name.ends_with("campfire"))
    }

    fn is_falling(&self, s: &BlockState) -> bool {
        FALLING.contains(&s.name.as_str()) || s.name.ends_with("_concrete_powder")
    }

    fn is_container(&self, s: &BlockState) -> bool {
        s.namespace() == "minecraft" && CONTAINERS.iter().any(|w| path(s).contains(w))
            || s.namespace() == "minecolonies"
                && matches!(
                    path(s),
                    "blockminecoloniesrack"
                        | "barrel_block"
                        | "blockminecoloniesgrave"
                        | "blockminecoloniesnamedgrave"
                )
    }

    fn is_materially_textured(&self, s: &BlockState) -> bool {
        let p = path(s);
        s.namespace() == "domum_ornamentum"
            && !(p.ends_with("_bricks")
                || p.ends_with("_extra")
                || p.ends_with("_floating_carpet")
                || p.starts_with("blockbarreldeco")
                || p == "architectscutter")
    }

    fn is_builder_undestroyable(&self, s: &BlockState) -> bool {
        s.name == "minecraft:bedrock"
            || s.namespace() == "minecolonies"
                && (path(s).starts_with("blockhut")
                    || matches!(
                        path(s),
                        "decorationcontroller"
                            | "blockpostbox"
                            | "blockstash"
                            | "simplequarry"
                            | "mediumquarry"
                    ))
    }

    fn is_dirt(&self, s: &BlockState) -> bool {
        matches!(
            s.name.as_str(),
            "minecraft:dirt"
                | "minecraft:grass_block"
                | "minecraft:podzol"
                | "minecraft:coarse_dirt"
                | "minecraft:mycelium"
                | "minecraft:rooted_dirt"
                | "minecraft:moss_block"
                | "minecraft:mud"
                | "minecraft:muddy_mangrove_roots"
        )
    }

    fn item_for(&self, s: &BlockState) -> Option<ItemStack> {
        let p = path(s);
        let ns = s.namespace();
        let id = match (ns, p) {
            (
                _,
                "air" | "cave_air" | "void_air" | "moving_piston" | "piston_head" | "end_portal"
                | "nether_portal" | "bubble_column",
            ) => {
                return None;
            }
            ("minecraft", "water") => "minecraft:water_bucket".into(),
            ("minecraft", "lava") => "minecraft:lava_bucket".into(),
            ("minecraft", "fire" | "soul_fire") => "minecraft:flint_and_steel".into(),
            ("minecraft", "farmland" | "dirt_path") => "minecraft:dirt".into(),
            ("minecraft", "bamboo_sapling") => "minecraft:bamboo".into(),
            ("minecraft", "wheat") => "minecraft:wheat_seeds".into(),
            ("minecraft", "carrots") => "minecraft:carrot".into(),
            ("minecraft", "potatoes") => "minecraft:potato".into(),
            ("minecraft", "beetroots") => "minecraft:beetroot_seeds".into(),
            ("minecraft", "torchflower_crop") => "minecraft:torchflower_seeds".into(),
            ("minecraft", "pitcher_crop") => "minecraft:pitcher_pod".into(),
            ("minecraft", "redstone_wire") => "minecraft:redstone".into(),
            ("minecraft", "tripwire") => "minecraft:string".into(),
            ("minecraft", "cocoa") => "minecraft:cocoa_beans".into(),
            ("minecraft", "sweet_berry_bush") => "minecraft:sweet_berries".into(),
            ("minecraft", "cave_vines" | "cave_vines_plant") => "minecraft:glow_berries".into(),
            ("minecraft", "kelp_plant") => "minecraft:kelp".into(),
            ("minecraft", "big_dripleaf_stem") => "minecraft:big_dripleaf".into(),
            ("minecraft", "twisting_vines_plant") => "minecraft:twisting_vines".into(),
            ("minecraft", "weeping_vines_plant") => "minecraft:weeping_vines".into(),
            ("minecraft", "melon_stem" | "attached_melon_stem") => "minecraft:melon_seeds".into(),
            ("minecraft", "pumpkin_stem" | "attached_pumpkin_stem") => {
                "minecraft:pumpkin_seeds".into()
            }
            ("minecraft", "tall_seagrass") => "minecraft:seagrass".into(),
            ("minecraft", "powder_snow") => "minecraft:powder_snow_bucket".into(),
            ("minecraft", p) if p.starts_with("potted_") => "minecraft:flower_pot".into(),
            ("minecraft", p) if p.contains("wall_") && !p.ends_with("_wall") => {
                format!("minecraft:{}", p.replacen("wall_", "", 1))
            }
            ("minecraft", p) if p.ends_with("_cauldron") => "minecraft:cauldron".into(),
            ("minecraft", p) if p.ends_with("_candle_cake") || p == "candle_cake" => {
                "minecraft:cake".into()
            }
            ("minecolonies", "colony_wall_banner") => "minecolonies:colony_banner".into(),
            _ => s.name.clone(),
        };
        Some(ItemStack::of(id))
    }

    fn entity_items(&self, e: &Compound) -> Option<Vec<ItemStack>> {
        crate::entity_requirements::entity_items(e)
    }

    fn is_mob(&self, e: &Compound) -> bool {
        // Mobs carry AI-related tags; armor stands and hanging entities do not.
        e.contains_key("PersistenceRequired") || e.contains_key("Brain") || e.contains_key("NoAI")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(n: &str) -> BlockState {
        BlockState::new(n)
    }

    #[test]
    fn solidity() {
        let r = HeuristicRules;
        assert!(r.can_float_in_air(&st("minecraft:stone")));
        assert!(r.can_float_in_air(&st("minecraft:oak_stairs")));
        assert!(!r.can_float_in_air(&st("minecraft:torch")));
        assert!(!r.can_float_in_air(&st("minecraft:sand")));
        assert!(r.is_weak_solid(&st("minecraft:sand")));
        assert!(r.can_float_in_air(&st("minecraft:oak_leaves").with("persistent", "true")));
        assert!(r.is_weak_solid(&st("minecraft:oak_leaves").with("persistent", "false")));
        assert!(r.can_float_in_air(&st(SOLID_SUBSTITUTION)));
        assert!(!r.can_float_in_air(&st(FLUID_SUBSTITUTION)));
        assert!(r.can_float_in_air(&st("minecolonies:blockhutbuilder")));
        assert!(r.can_float_in_air(&st("domum_ornamentum:shingle")));
        assert!(!r.can_float_in_air(&st("domum_ornamentum:fancy_door")));
        assert!(r.is_good_floor(&st("minecraft:dirt")));
        assert!(!r.is_good_floor(&st("minecraft:oak_slab")));
    }

    #[test]
    fn items() {
        let r = HeuristicRules;
        assert_eq!(
            r.item_for(&st("minecraft:wall_torch")).unwrap().id,
            "minecraft:torch"
        );
        assert_eq!(
            r.item_for(&st("minecraft:oak_wall_sign")).unwrap().id,
            "minecraft:oak_sign"
        );
        assert_eq!(
            r.item_for(&st("minecraft:cobblestone_wall")).unwrap().id,
            "minecraft:cobblestone_wall"
        );
        assert_eq!(
            r.item_for(&st("minecraft:potted_fern")).unwrap().id,
            "minecraft:flower_pot"
        );
        assert_eq!(
            r.flower_pot_content(&st("minecraft:potted_fern"))
                .as_deref(),
            Some("minecraft:fern")
        );
        assert_eq!(r.item_for(&st("minecraft:air")), None);
    }

    #[test]
    fn inventory_keeps_datafixed_component_stacks() {
        let te: Compound = [(
            "Items".into(),
            Value::List(vec![Value::Compound(
                [
                    ("id".into(), Value::String("minecraft:diamond".into())),
                    ("count".into(), Value::Int(9)),
                    (
                        "components".into(),
                        Value::Compound(
                            [(
                                "minecraft:custom_data".into(),
                                Value::Compound([("marker".into(), Value::Int(7))].into()),
                            )]
                            .into(),
                        ),
                    ),
                ]
                .into(),
            )]),
        )]
        .into();
        let items = inventory_items(&te);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].count, 9);
        assert!(
            items[0]
                .components
                .as_ref()
                .unwrap()
                .contains_key("minecraft:custom_data")
        );
    }

    #[test]
    fn textured_and_deco() {
        let r = HeuristicRules;
        assert!(r.is_materially_textured(&st("domum_ornamentum:shingle")));
        assert!(!r.is_materially_textured(&st("domum_ornamentum:beige_bricks")));
        assert!(r.is_deco(&st("minecraft:oak_sign")));
        assert!(r.is_deco(&st(FLUID_SUBSTITUTION)));
        assert!(!r.is_deco(&st("minecraft:stone")));
    }
}
