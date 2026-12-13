//! The block registry of Domum Ornamentum (`ModBlocks`): every block in registration order, its
//! material components (`IMateriallyTexturedBlock.getComponents`) and its cutter group variants.

use std::sync::OnceLock;

use crate::{MOD_ID, rl};

/// `SimpleRetexturableComponent`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    /// Texture key in `textureData`, e.g. `minecraft:block/oak_planks`.
    pub id: String,
    /// Block tag of allowed materials, e.g. `domum_ornamentum:timber_frames_frame`.
    pub valid_skins: String,
    /// `getDefault`: the material used for the cutter's item group entries.
    pub default: String,
    pub optional: bool,
}

fn comp(id: &str, tag: &str, default: &str) -> Component {
    Component {
        id: rl(id),
        valid_skins: format!("{MOD_ID}:{tag}"),
        default: rl(default),
        optional: false,
    }
}

/// What kind of block it is (the Java class).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    ArchitectsCutter,
    TimberFrame(TimberFrameType),
    /// `DynamicTimberFrameBlock` (`dynamic_timberframe`, since 1.0.2xx).
    DynamicTimberFrame,
    Shingle,
    ShingleSlab,
    PaperWall,
    Pillar,
    Extra(ExtraBlockType),
    FramedLight(FramedLightType),
    FloatingCarpet(DyeColor),
    Brick(BrickType),
    Barrel,
    Fence,
    FenceGate,
    Slab,
    Wall,
    Stair,
    Trapdoor,
    Door,
    Panel,
    AllBrick,
    AllBrickStair,
    Post,
    FancyDoor,
    FancyTrapdoor,
}

/// One registered block (and its block item of the same name).
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// Registry name, e.g. `domum_ornamentum:panel`.
    pub id: String,
    pub kind: Kind,
    /// Empty for blocks that aren't materially textured.
    pub components: Vec<Component>,
}

impl Block {
    pub fn is_textured(&self) -> bool {
        !self.components.is_empty()
    }

    /// `getMainComponent`: the material that decides hardness, tool, sound and explosion
    /// resistance. The centre for (dynamic) timber frames, else the first component.
    pub fn main_component(&self) -> Option<&Component> {
        match self.kind {
            Kind::TimberFrame(_) | Kind::DynamicTimberFrame => self.components.get(1),
            _ => self.components.first(),
        }
    }

    /// `IDoItem.getGroup`: the cutter tab this block's item is listed under.
    pub fn group(&self) -> Option<String> {
        let g = match self.kind {
            Kind::Fence | Kind::FenceGate | Kind::Slab | Kind::Wall | Kind::Stair => "avanilla",
            Kind::TimberFrame(_) | Kind::DynamicTimberFrame => "btimberframe",
            Kind::Shingle | Kind::ShingleSlab => "cshingle",
            Kind::Door | Kind::FancyDoor => "ddoor",
            Kind::Trapdoor | Kind::FancyTrapdoor => "etrapdoor",
            Kind::Panel => "fpanel",
            Kind::Pillar => "gpillar",
            Kind::PaperWall => "hpaperwall",
            Kind::FramedLight(_) => "ilight",
            Kind::AllBrick | Kind::AllBrickStair => "jbrick",
            Kind::Post => "kpost",
            _ => return None,
        };
        Some(format!("{MOD_ID}:{g}"))
    }

    /// `fillItemCategory`: the `type` tag values of the variants listed in the cutter (`None`
    /// for blocks listed once without a type).
    pub fn variant_types(&self) -> Vec<Option<&'static str>> {
        let names: &[&'static str] = match self.kind {
            Kind::Trapdoor | Kind::Panel => TRAPDOOR_TYPES,
            Kind::Door => DOOR_TYPES,
            Kind::FancyDoor | Kind::FancyTrapdoor => FANCY_TYPES,
            Kind::Post => POST_TYPES,
            _ => return vec![None],
        };
        names.iter().map(|n| Some(*n)).collect()
    }
}

/// `TrapdoorType.values()` upper-cased, also used by panels.
pub const TRAPDOOR_TYPES: &[&str] = &[
    "BOSS",
    "COFFER",
    "FULL",
    "HORIZONTAL_BARS",
    "HORIZONTALLY_SQUIGGLY_STRIPED",
    "HORIZONTALLY_STRIPED",
    "MOULDING",
    "PORT_MANTEAU",
    "PORTHOLE",
    "ROUNDEL",
    "SLOT",
    "VERTICAL_BARS",
    "VERTICALLY_SQUIGGLY_STRIPED",
    "VERTICALLY_STRIPED",
    "WAFFLE",
];
/// `DoorType.values()`.
pub const DOOR_TYPES: &[&str] = &["FULL", "PORT_MANTEAU", "VERTICALLY_STRIPED", "WAFFLE"];
/// `FancyDoorType` and `FancyTrapdoorType`.
pub const FANCY_TYPES: &[&str] = &["FULL", "CREEPER"];
/// `PostType.values()`.
pub const POST_TYPES: &[&str] = &["PLAIN", "HEAVY", "TURNED", "PINCHED", "DOUBLE", "QUAD"];

macro_rules! named_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident = $s:literal),* $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name { $($v),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),*];
            pub fn name(self) -> &'static str {
                match self { $($name::$v => $s),* }
            }
        }
    };
}

named_enum!(
    /// `TimberFrameType`: the registry name is the type's name.
    TimberFrameType {
        Plain = "plain",
        DoubleCrossed = "double_crossed",
        Framed = "framed",
        SideFramed = "side_framed",
        UpGated = "up_gated",
        DownGated = "down_gated",
        OneCrossedLr = "one_crossed_lr",
        OneCrossedRl = "one_crossed_rl",
        HorizontalPlain = "horizontal_plain",
        SideFramedHorizontal = "side_framed_horizontal",
    }
);

impl TimberFrameType {
    /// `isRotatable`.
    pub fn rotatable(self) -> bool {
        matches!(
            self,
            Self::SideFramed | Self::UpGated | Self::DownGated | Self::SideFramedHorizontal
        )
    }

    /// `getPrevious`: wraps around to the last type.
    pub fn previous(self) -> Self {
        let i = Self::ALL.iter().position(|t| *t == self).unwrap_or(0);
        Self::ALL[(i + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

named_enum!(
    /// `FramedLightType`.
    FramedLightType {
        Vertical = "vertical_light",
        Crossed = "crossed_light",
        Framed = "framed_light",
        Horizontal = "horizontal_light",
        Lantern = "fancy_light",
        Four = "four_light",
        Center = "center_light",
    }
);

named_enum!(
    /// `DyeColor`, in Minecraft's order.
    DyeColor {
        White = "white",
        Orange = "orange",
        Magenta = "magenta",
        LightBlue = "light_blue",
        Yellow = "yellow",
        Lime = "lime",
        Pink = "pink",
        Gray = "gray",
        LightGray = "light_gray",
        Cyan = "cyan",
        Purple = "purple",
        Blue = "blue",
        Brown = "brown",
        Green = "green",
        Red = "red",
        Black = "black",
    }
);

named_enum!(
    /// `BrickType`; the registry name adds `_bricks`.
    BrickType {
        Brown = "brown",
        Beige = "beige",
        Cream = "cream",
        Roan = "roan",
        Sand = "sand",
        BrownStone = "brown_stone",
        BeigeStone = "beige_stone",
        CreamStone = "cream_stone",
        SandStone = "sand_stone",
        RoanStone = "roan_stone",
    }
);

/// `ExtraBlockCategory`: decides the mining tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtraBlockCategory {
    Brick,
    Slate,
    Thatched,
    Paper,
    Cactus,
}

impl ExtraBlockCategory {
    /// `getMineableTag`.
    pub fn mineable_tag(self) -> &'static str {
        match self {
            Self::Brick | Self::Slate => "minecraft:mineable/pickaxe",
            Self::Thatched => "minecraft:mineable/hoe",
            Self::Paper | Self::Cactus => "minecraft:mineable/axe",
        }
    }
}

/// `ExtraBlockType`: colour, material item and category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExtraBlockType {
    pub color: Option<DyeColor>,
    /// Path of the material item (`minecraft:<path>`).
    pub material: &'static str,
    pub category: ExtraBlockCategory,
    pub translucent: bool,
}

impl ExtraBlockType {
    /// `getSerializedName`: `[color_]<material path>_extra`.
    pub fn name(&self) -> String {
        match self.color {
            Some(c) => format!("{}_{}_extra", c.name(), self.material),
            None => format!("{}_extra", self.material),
        }
    }

    pub fn all() -> Vec<ExtraBlockType> {
        use DyeColor as D;
        use ExtraBlockCategory as C;
        let t = |color, material, category| ExtraBlockType {
            color,
            material,
            category,
            translucent: false,
        };
        let mut v = vec![
            t(Some(D::Black), "brick", C::Brick),
            t(Some(D::Blue), "brick", C::Brick),
            t(Some(D::Blue), "cobblestone", C::Slate),
            t(Some(D::Brown), "brick", C::Brick),
            t(None, "brick", C::Brick),
            t(Some(D::Cyan), "brick", C::Brick),
            t(Some(D::Gray), "brick", C::Brick),
            t(Some(D::Green), "brick", C::Brick),
            t(Some(D::Green), "cobblestone", C::Slate),
            t(Some(D::LightBlue), "brick", C::Brick),
            t(Some(D::LightGray), "brick", C::Brick),
            t(Some(D::Lime), "brick", C::Brick),
            t(Some(D::Magenta), "brick", C::Brick),
            t(None, "mossy_cobblestone", C::Slate),
            t(Some(D::Orange), "brick", C::Brick),
            t(Some(D::Pink), "brick", C::Brick),
            t(Some(D::Purple), "brick", C::Brick),
            t(Some(D::Purple), "cobblestone", C::Slate),
            t(Some(D::Red), "brick", C::Brick),
            t(None, "cobblestone", C::Slate),
            t(None, "wheat", C::Thatched),
            t(Some(D::White), "brick", C::Brick),
            t(Some(D::Yellow), "brick", C::Brick),
            t(None, "paper", C::Paper),
            t(None, "cactus", C::Cactus),
            t(Some(D::Green), "cactus", C::Cactus),
        ];
        v.push(ExtraBlockType {
            translucent: true,
            ..t(Some(D::White), "paper", C::Paper)
        });
        v
    }
}

/// `ModBlocks`' static initialiser: all blocks in registration order (which is also the item
/// registry order the cutter groups are filled in).
pub fn all_blocks() -> &'static [Block] {
    static BLOCKS: OnceLock<Vec<Block>> = OnceLock::new();
    BLOCKS.get_or_init(build)
}

/// Looks a block up by registry name.
pub fn block(id: &str) -> Option<&'static Block> {
    all_blocks().iter().find(|b| b.id == id)
}

/// `MateriallyTexturedBlockManager.getMaxTexturableComponentCount`: the cutter's input slots.
pub fn max_component_count() -> usize {
    all_blocks()
        .iter()
        .map(|b| b.components.len())
        .max()
        .unwrap_or(0)
}

fn build() -> Vec<Block> {
    let mut v = Vec::new();
    let mut add = |name: &str, kind: Kind, components: Vec<Component>| {
        v.push(Block {
            id: format!("{MOD_ID}:{}", name.to_lowercase()),
            kind,
            components,
        })
    };
    // Texture keys stay those of the old models; only the defaults changed over versions.
    let oak = |tag: &str, default: &str| vec![comp("minecraft:block/oak_planks", tag, default)];
    let timber = || {
        vec![
            comp("block/oak_planks", "timber_frames_frame", "oak_planks"),
            comp(
                "block/dark_oak_planks",
                "timber_frames_center",
                "white_terracotta",
            ),
        ]
    };
    // `ExtraBlockType.BASE_BRICK`.
    let base_brick = format!("{MOD_ID}:brick_extra");

    add("architectscutter", Kind::ArchitectsCutter, vec![]);
    for t in TimberFrameType::ALL {
        add(t.name(), Kind::TimberFrame(*t), timber());
    }
    add("dynamic_timberframe", Kind::DynamicTimberFrame, timber());
    let shingle = || {
        vec![
            comp("block/clay", "shingles_roof", &base_brick),
            comp("block/oak_planks", "shingles_support", "oak_planks"),
        ]
    };
    for n in [
        "shingle",
        "shingle_flat",
        "shingle_flat_lower",
        "shingle_steep",
        "shingle_steep_lower",
    ] {
        add(n, Kind::Shingle, shingle());
    }
    add(
        "shingle_slab",
        Kind::ShingleSlab,
        vec![
            comp("block/oak_planks", "shingles_roof", &base_brick),
            comp("block/dark_oak_planks", "shingles_support", "oak_planks"),
        ],
    );
    for n in ["blockpaperwall", "blocktiledpaperwall"] {
        add(
            n,
            Kind::PaperWall,
            vec![
                comp(
                    "block/oak_planks",
                    "paper_wall_frame",
                    "stripped_spruce_wood",
                ),
                comp("block/dark_oak_planks", "paper_wall_center", "glass"),
            ],
        );
    }
    for p in ["blockpillar", "blockypillar", "squarepillar"] {
        add(p, Kind::Pillar, oak("pillar_materials", "stone_bricks"));
    }
    for t in ExtraBlockType::all() {
        add(&t.name(), Kind::Extra(t), vec![]);
    }
    for t in FramedLightType::ALL {
        add(
            t.name(),
            Kind::FramedLight(*t),
            vec![
                comp(
                    "block/oak_planks",
                    "timber_frames_frame",
                    &format!("{MOD_ID}:cream_stone_bricks"),
                ),
                comp("block/glowstone", "framed_light_center", "glowstone"),
            ],
        );
    }
    for c in DyeColor::ALL {
        add(
            &format!("{}_floating_carpet", c.name()),
            Kind::FloatingCarpet(*c),
            vec![],
        );
    }
    for b in BrickType::ALL {
        add(&format!("{}_bricks", b.name()), Kind::Brick(*b), vec![]);
    }
    add("blockbarreldeco_standing", Kind::Barrel, vec![]);
    add("blockbarreldeco_onside", Kind::Barrel, vec![]);
    let stripped_oak = "stripped_oak_wood";
    add(
        "vanilla_fence_compat",
        Kind::Fence,
        oak("fence_materials", stripped_oak),
    );
    add(
        "vanilla_fence_gate_compat",
        Kind::FenceGate,
        oak("fence_gate_materials", stripped_oak),
    );
    add(
        "vanilla_slab_compat",
        Kind::Slab,
        oak("slab_materials", stripped_oak),
    );
    add(
        "vanilla_wall_compat",
        Kind::Wall,
        oak("wall_materials", stripped_oak),
    );
    add(
        "vanilla_stairs_compat",
        Kind::Stair,
        oak("stairs_materials", stripped_oak),
    );
    add(
        "vanilla_trapdoors_compat",
        Kind::Trapdoor,
        oak("trapdoors_materials", "stripped_jungle_wood"),
    );
    add(
        "vanilla_doors_compat",
        Kind::Door,
        oak("doors_materials", stripped_oak),
    );
    add(
        "panel",
        Kind::Panel,
        oak("trapdoors_materials", stripped_oak),
    );
    for n in ["light_brick", "dark_brick"] {
        add(
            n,
            Kind::AllBrick,
            oak("all_brick_materials", "polished_andesite"),
        );
    }
    for n in ["light_brick_stair", "dark_brick_stair"] {
        add(
            n,
            Kind::AllBrickStair,
            oak("all_brick_materials", "polished_andesite"),
        );
    }
    add("post", Kind::Post, oak("post_materials", "oak_planks"));
    let acacia = |tag: &str, default: &str, optional| Component {
        optional,
        ..comp("minecraft:block/acacia_planks", tag, default)
    };
    add(
        "fancy_door",
        Kind::FancyDoor,
        vec![
            comp(
                "minecraft:block/oak_planks",
                "fancy_doors_materials",
                "spruce_planks",
            ),
            acacia("fancy_doors_materials", "copper_block", true),
        ],
    );
    add(
        "fancy_trapdoors",
        Kind::FancyTrapdoor,
        vec![
            comp(
                "minecraft:block/oak_planks",
                "fancy_trapdoors_materials",
                stripped_oak,
            ),
            acacia("fancy_trapdoors_materials", "quartz_block", false),
        ],
    );
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry() {
        let all = all_blocks();
        assert_eq!(all.len(), 100);
        assert_eq!(all[0].id, "domum_ornamentum:architectscutter");
        assert_eq!(max_component_count(), 2);
        let tf = block("domum_ornamentum:side_framed").unwrap();
        assert_eq!(
            tf.main_component().unwrap().id,
            "minecraft:block/dark_oak_planks"
        );
        assert_eq!(tf.group().as_deref(), Some("domum_ornamentum:btimberframe"));
        assert!(block("domum_ornamentum:brick_extra").is_some());
        assert!(block("domum_ornamentum:white_paper_extra").is_some());
        assert!(block("domum_ornamentum:roan_stone_bricks").is_some());
        assert_eq!(
            block("domum_ornamentum:panel")
                .unwrap()
                .variant_types()
                .len(),
            15
        );
        let fd = block("domum_ornamentum:fancy_door").unwrap();
        assert!(fd.components[1].optional);
        assert_eq!(fd.components[1].default, "minecraft:copper_block");
        let dyn_tf = block("domum_ornamentum:dynamic_timberframe").unwrap();
        assert_eq!(all[11].id, dyn_tf.id);
        assert_eq!(
            dyn_tf.main_component().unwrap().default,
            "minecraft:white_terracotta"
        );
        assert_eq!(
            block("domum_ornamentum:shingle_steep_lower")
                .unwrap()
                .components[0]
                .default,
            "domum_ornamentum:brick_extra"
        );
        assert_eq!(
            all[19].id, "domum_ornamentum:blocktiledpaperwall",
            "registered right after the plain paper wall"
        );
        assert_eq!(
            TimberFrameType::Plain.previous(),
            TimberFrameType::SideFramedHorizontal
        );
        let mut ids: Vec<_> = all.iter().map(|b| &b.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 100);
    }
}
