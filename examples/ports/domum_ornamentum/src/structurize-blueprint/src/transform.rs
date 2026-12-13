//! Rotation and mirroring of blueprints.
//!
//! Ports `RotationMirror`, `Blueprint.setRotationMirrorRelative`, `FacingFixer` and the
//! `rotate`/`mirror` overrides of the block classes that appear in MineColonies blueprints.
//!
//! Minecraft resolves block rotation per block class. Without the class hierarchy we
//! classify by property names and values ([`BlockTransform`] can be replaced for other
//! block sets); blocks of Structurize, MineColonies and Domum Ornamentum whose classes deviate
//! from the vanilla behaviour are listed explicitly in [`DefaultBlockTransform`].

use std::collections::BTreeMap;

use fastnbt::Value;

use crate::{BlockState, Blueprint, Compound, Pos, TAG_BLUEPRINT_DATA, te_pos};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Direction {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "down" => Self::Down,
            "up" => Self::Up,
            "north" => Self::North,
            "south" => Self::South,
            "west" => Self::West,
            "east" => Self::East,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Down => "down",
            Self::Up => "up",
            Self::North => "north",
            Self::South => "south",
            Self::West => "west",
            Self::East => "east",
        }
    }

    pub fn is_horizontal(self) -> bool {
        !matches!(self, Self::Up | Self::Down)
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::Down => Self::Up,
            Self::Up => Self::Down,
            Self::North => Self::South,
            Self::South => Self::North,
            Self::West => Self::East,
            Self::East => Self::West,
        }
    }

    pub fn clockwise(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
            d => d,
        }
    }

    pub fn rotate(self, rotation: Rotation) -> Self {
        (0..rotation.quarter_turns()).fold(self, |d, _| d.clockwise())
    }

    pub fn mirror(self, mirror: Mirror) -> Self {
        match (mirror, self) {
            (Mirror::FrontBack, Self::East | Self::West)
            | (Mirror::LeftRight, Self::North | Self::South) => self.opposite(),
            _ => self,
        }
    }

    /// `Direction.get3DDataValue()`.
    pub fn data_3d(self) -> i8 {
        self as i8
    }

    pub fn from_data_3d(v: i8) -> Option<Self> {
        [
            Self::Down,
            Self::Up,
            Self::North,
            Self::South,
            Self::West,
            Self::East,
        ]
        .get(usize::try_from(v).ok()?)
        .copied()
    }

    /// `Direction.get2DDataValue()`: south 0, west 1, north 2, east 3.
    pub fn data_2d(self) -> Option<i8> {
        Some(match self {
            Self::South => 0,
            Self::West => 1,
            Self::North => 2,
            Self::East => 3,
            _ => return None,
        })
    }

    pub fn from_data_2d(v: i8) -> Self {
        [Self::South, Self::West, Self::North, Self::East][v.rem_euclid(4) as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Rotation {
    #[default]
    None,
    Clockwise90,
    Clockwise180,
    CounterClockwise90,
}

impl Rotation {
    pub fn quarter_turns(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Clockwise90 => 1,
            Self::Clockwise180 => 2,
            Self::CounterClockwise90 => 3,
        }
    }

    pub fn from_quarter_turns(n: i32) -> Self {
        match n.rem_euclid(4) {
            0 => Self::None,
            1 => Self::Clockwise90,
            2 => Self::Clockwise180,
            _ => Self::CounterClockwise90,
        }
    }

    /// `Rotation.rotate(int, int)` for 16-step rotations (signs, banners, skulls).
    pub fn rotate_16(self, value: i32) -> i32 {
        (value + 4 * i32::from(self.quarter_turns())).rem_euclid(16)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Mirror {
    #[default]
    None,
    /// Swaps east and west (inverts X).
    FrontBack,
    /// Swaps north and south (inverts Z).
    LeftRight,
}

impl Mirror {
    /// `Mirror.mirror(int, int)` for 16-step rotations.
    pub fn mirror_16(self, value: i32) -> i32 {
        let j = if value > 8 { value - 16 } else { value };
        match self {
            Self::FrontBack => (16 - j).rem_euclid(16),
            Self::LeftRight => (8 - j + 16).rem_euclid(16),
            Self::None => value,
        }
    }

    /// `Mirror.getRotation(Direction)`: 180° when the direction lies on the mirrored axis.
    pub fn rotation_for(self, dir: Direction) -> Rotation {
        if dir.mirror(self) == dir {
            Rotation::None
        } else {
            Rotation::Clockwise180
        }
    }
}

/// The eight orientations a blueprint can have (`RotationMirror`): optional front-back mirror,
/// then a rotation. Structurize only ever mirrors front-back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct RotationMirror {
    pub rotation: Rotation,
    pub mirrored: bool,
}

impl RotationMirror {
    pub const NONE: Self = Self {
        rotation: Rotation::None,
        mirrored: false,
    };

    pub const ALL: [Self; 8] = {
        let r = [
            Rotation::None,
            Rotation::Clockwise90,
            Rotation::Clockwise180,
            Rotation::CounterClockwise90,
        ];
        [
            Self {
                rotation: r[0],
                mirrored: false,
            },
            Self {
                rotation: r[1],
                mirrored: false,
            },
            Self {
                rotation: r[2],
                mirrored: false,
            },
            Self {
                rotation: r[3],
                mirrored: false,
            },
            Self {
                rotation: r[0],
                mirrored: true,
            },
            Self {
                rotation: r[1],
                mirrored: true,
            },
            Self {
                rotation: r[2],
                mirrored: true,
            },
            Self {
                rotation: r[3],
                mirrored: true,
            },
        ]
    };

    pub fn new(rotation: Rotation, mirrored: bool) -> Self {
        Self { rotation, mirrored }
    }

    pub fn mirror(self) -> Mirror {
        if self.mirrored {
            Mirror::FrontBack
        } else {
            Mirror::None
        }
    }

    pub fn rotate(self, by: Rotation) -> Self {
        let q = i32::from(self.rotation.quarter_turns()) + i32::from(by.quarter_turns());
        Self {
            rotation: Rotation::from_quarter_turns(q),
            ..self
        }
    }

    /// `RotationMirror.mirrorate(Mirror)`.
    pub fn mirrorate(self, mirror: Mirror) -> Self {
        let q = i32::from(self.rotation.quarter_turns());
        match mirror {
            Mirror::None => self,
            Mirror::FrontBack => Self {
                rotation: Rotation::from_quarter_turns(-q),
                mirrored: !self.mirrored,
            },
            Mirror::LeftRight => Self {
                rotation: Rotation::from_quarter_turns(2 - q),
                mirrored: !self.mirrored,
            },
        }
    }

    /// `self` followed by `other` (`RotationMirror.add`).
    pub fn then(self, other: Self) -> Self {
        self.mirrorate(other.mirror()).rotate(other.rotation)
    }

    /// The transform that takes `self` to `end`: `self.then(self.difference_towards(end)) == end`.
    pub fn difference_towards(self, end: Self) -> Self {
        *Self::ALL
            .iter()
            .find(|d| self.then(**d) == end)
            .expect("the group is closed")
    }

    /// `StructureTemplate.transform(BlockPos, ...)` with a zero pivot.
    pub fn apply_to_pos(self, p: Pos) -> Pos {
        let (x, z) = if self.mirrored {
            (-p.x, p.z)
        } else {
            (p.x, p.z)
        };
        let (x, z) = match self.rotation {
            Rotation::None => (x, z),
            Rotation::Clockwise90 => (-z, x),
            Rotation::Clockwise180 => (-x, -z),
            Rotation::CounterClockwise90 => (z, -x),
        };
        Pos::new(x, p.y, z)
    }

    /// `StructureTemplate.transform(Vec3, ...)` with a zero pivot.
    pub fn apply_to_vec(self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let x = if self.mirrored { 1.0 - x } else { x };
        match self.rotation {
            Rotation::None => [x, y, z],
            Rotation::Clockwise90 => [1.0 - z, y, x],
            Rotation::Clockwise180 => [1.0 - x, y, 1.0 - z],
            Rotation::CounterClockwise90 => [z, y, 1.0 - x],
        }
    }
}

/// Rotates and mirrors single block states.
pub trait BlockTransform {
    fn rotate(&self, state: &BlockState, rotation: Rotation) -> BlockState;
    fn mirror(&self, state: &BlockState, mirror: Mirror) -> BlockState;

    /// What Structurize does to each palette entry: mirror (plus the `FacingFixer`), then rotate.
    fn transform(&self, state: &BlockState, rm: RotationMirror) -> BlockState {
        let mut s = state.clone();
        if rm.mirrored {
            s = self.mirror(&s, rm.mirror());
        }
        self.rotate(&s, rm.rotation)
    }
}

/// How a block class implements `rotate`/`mirror`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformKind {
    /// Behaviour derived from the block's properties, as vanilla classes do.
    Vanilla,
    /// Rotates `facing`, never mirrors (`Block.mirror` not overridden).
    RotateOnly,
    /// Rotates `facing`; mirroring sets the `mirror` property to `true`.
    MirrorFlag,
    /// Neither rotates nor mirrors.
    Fixed,
}

/// Default rules covering vanilla blocks and the Structurize, MineColonies and Domum Ornamentum
/// blocks found in MineColonies blueprints.
#[derive(Debug, Default, Clone)]
pub struct DefaultBlockTransform {
    /// Extra per-block overrides, checked before the built-in table.
    pub overrides: BTreeMap<String, TransformKind>,
}

impl DefaultBlockTransform {
    pub fn kind(&self, name: &str) -> TransformKind {
        if let Some(k) = self.overrides.get(name) {
            return *k;
        }
        match name {
            // BlockConstructionTape: FallingBlock without rotate/mirror overrides.
            "minecolonies:blockconstructiontape" => TransformKind::Fixed,
            "minecolonies:blockhutplantationfield" | "minecolonies:decorationcontroller" => {
                TransformKind::MirrorFlag
            }
            // BlockScarecrow overrides both.
            "minecolonies:blockhutfield" => TransformKind::Vanilla,
            // AbstractColonyBlock (huts, post box, stash, quarries) only overrides rotate.
            "minecolonies:blockpostbox"
            | "minecolonies:blockstash"
            | "minecolonies:simplequarry"
            | "minecolonies:mediumquarry" => TransformKind::RotateOnly,
            n if n.starts_with("minecolonies:blockhut") => TransformKind::RotateOnly,
            // AbstractPostBlock extends DirectionalBlock and only overrides rotate.
            "domum_ornamentum:post" => TransformKind::RotateOnly,
            _ => TransformKind::Vanilla,
        }
    }
}

const SIDES: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];
const STAIR_SHAPES: [&str; 5] = [
    "straight",
    "inner_left",
    "inner_right",
    "outer_left",
    "outer_right",
];

fn rotate_facing(s: &mut BlockState, rotation: Rotation) {
    if let Some(d) = s.properties.get("facing").and_then(|v| Direction::parse(v)) {
        s.properties
            .insert("facing".into(), d.rotate(rotation).name().into());
    }
}

fn mirror_facing(s: &mut BlockState, mirror: Mirror) {
    if let Some(d) = s.properties.get("facing").and_then(|v| Direction::parse(v)) {
        s.properties
            .insert("facing".into(), d.mirror(mirror).name().into());
    }
}

/// Maps the direction words of a compound value (`north_east`, `ascending_west`, `north_up`).
/// Two-word rail shapes are put back into Minecraft's canonical order.
fn map_dirs(value: &str, f: impl Fn(Direction) -> Direction) -> String {
    let mapped: Vec<String> = value
        .split('_')
        .map(|w| Direction::parse(w).map_or_else(|| w.to_string(), |d| f(d).name().to_string()))
        .collect();
    let horizontal = |w: &str| matches!(w, "north" | "south" | "east" | "west");
    if let [a, b] = mapped.as_slice()
        && horizontal(a)
        && horizontal(b)
    {
        let ns = |w: &str| matches!(w, "north" | "south");
        return match (ns(a), ns(b)) {
            (true, true) => "north_south".into(),
            (false, false) => "east_west".into(),
            (false, true) => format!("{b}_{a}"),
            (true, false) => format!("{a}_{b}"),
        };
    }
    mapped.join("_")
}

fn is_rail_shape(v: &str) -> bool {
    v.starts_with("ascending_")
        || matches!(
            v,
            "north_south" | "east_west" | "north_east" | "north_west" | "south_east" | "south_west"
        )
}

fn permute_sides(s: &mut BlockState, f: impl Fn(Direction) -> Direction) {
    let old: Vec<(Direction, String)> = SIDES
        .iter()
        .filter_map(|d| s.properties.get(d.name()).map(|v| (*d, v.clone())))
        .collect();
    if old.len() != 4 {
        return;
    }
    for (d, v) in old {
        s.properties.insert(f(d).name().into(), v);
    }
}

fn is_stairs(s: &BlockState) -> bool {
    s.properties.contains_key("half")
        && s.properties.contains_key("facing")
        && s.properties
            .get("shape")
            .is_some_and(|v| STAIR_SHAPES.contains(&v.as_str()))
}

fn vanilla_rotate(state: &BlockState, rotation: Rotation) -> BlockState {
    let mut s = state.clone();
    if rotation == Rotation::None {
        return s;
    }
    rotate_facing(&mut s, rotation);
    let quarter = rotation.quarter_turns() % 2 == 1;
    if quarter && let Some(a) = s.properties.get("axis").cloned() {
        let swapped = match a.as_str() {
            "x" => "z",
            "z" => "x",
            other => other,
        };
        s.properties.insert("axis".into(), swapped.into());
    }
    if let Some(r) = s
        .properties
        .get("rotation")
        .and_then(|v| v.parse::<i32>().ok())
    {
        s.properties
            .insert("rotation".into(), rotation.rotate_16(r).to_string());
    }
    permute_sides(&mut s, |d| d.rotate(rotation));
    if let Some(shape) = s
        .properties
        .get("shape")
        .cloned()
        .filter(|v| is_rail_shape(v))
    {
        s.properties
            .insert("shape".into(), map_dirs(&shape, |d| d.rotate(rotation)));
    }
    if let Some(o) = s.properties.get("orientation").cloned() {
        s.properties
            .insert("orientation".into(), map_dirs(&o, |d| d.rotate(rotation)));
    }
    s
}

fn swap_left_right(v: &str) -> String {
    if let Some(p) = v.strip_suffix("_left") {
        format!("{p}_right")
    } else if let Some(p) = v.strip_suffix("_right") {
        format!("{p}_left")
    } else {
        v.to_string()
    }
}

fn vanilla_mirror(state: &BlockState, mirror: Mirror) -> BlockState {
    let mut s = state.clone();
    if mirror == Mirror::None {
        return s;
    }
    let facing = s.properties.get("facing").and_then(|v| Direction::parse(v));

    // StairBlock / DOStairBlock: only stairs facing along the mirrored axis change, and a
    // front-back mirror keeps inner corners as they are (vanilla behaviour, kept on purpose).
    if is_stairs(&s) {
        let facing = facing.expect("checked by is_stairs");
        if facing.mirror(mirror) != facing {
            s.properties
                .insert("facing".into(), facing.opposite().name().into());
            let shape = s.properties["shape"].clone();
            if mirror == Mirror::LeftRight || shape.starts_with("outer_") {
                s.properties.insert("shape".into(), swap_left_right(&shape));
            }
        }
        return s;
    }

    mirror_facing(&mut s, mirror);
    // DoorBlock: hinge always flips.
    if let Some(h) = s.properties.get("hinge").cloned() {
        s.properties.insert(
            "hinge".into(),
            if h == "left" { "right" } else { "left" }.into(),
        );
    }
    // ChestBlock: left/right halves swap.
    if s.name.ends_with("chest")
        && let Some(t) = s
            .properties
            .get("type")
            .cloned()
            .filter(|t| t == "left" || t == "right")
    {
        s.properties.insert(
            "type".into(),
            if t == "left" { "right" } else { "left" }.into(),
        );
    }
    if let Some(r) = s
        .properties
        .get("rotation")
        .and_then(|v| v.parse::<i32>().ok())
    {
        s.properties
            .insert("rotation".into(), mirror.mirror_16(r).to_string());
    }
    permute_sides(&mut s, |d| d.mirror(mirror));
    if let Some(shape) = s
        .properties
        .get("shape")
        .cloned()
        .filter(|v| is_rail_shape(v))
    {
        s.properties
            .insert("shape".into(), map_dirs(&shape, |d| d.mirror(mirror)));
    }
    if let Some(o) = s.properties.get("orientation").cloned() {
        s.properties
            .insert("orientation".into(), map_dirs(&o, |d| d.mirror(mirror)));
    }
    s
}

/// Structurize's `FacingFixer.MIRROR_FIXERS`: glazed terracotta patterns are not symmetric, so the
/// mirrored facing is derived from the unmirrored one.
fn fix_mirrored_facing(mirrored: &mut BlockState, unmirrored: &BlockState) {
    let Some(name) = mirrored
        .name
        .strip_prefix("minecraft:")
        .and_then(|n| n.strip_suffix("_glazed_terracotta"))
    else {
        return;
    };
    let Some(orig) = unmirrored
        .properties
        .get("facing")
        .and_then(|v| Direction::parse(v))
    else {
        return;
    };
    use Direction::*;
    let mapped = match name {
        "magenta" => return,
        "light_gray" | "pink" | "blue" | "cyan" => match orig {
            North => West,
            East => South,
            South => East,
            West => North,
            d => d,
        },
        _ => match orig {
            North => East,
            East => North,
            South => West,
            West => South,
            d => d,
        },
    };
    mirrored
        .properties
        .insert("facing".into(), mapped.name().into());
}

impl BlockTransform for DefaultBlockTransform {
    fn rotate(&self, state: &BlockState, rotation: Rotation) -> BlockState {
        match self.kind(&state.name) {
            TransformKind::Fixed => state.clone(),
            TransformKind::RotateOnly | TransformKind::MirrorFlag => {
                let mut s = state.clone();
                rotate_facing(&mut s, rotation);
                s
            }
            TransformKind::Vanilla => vanilla_rotate(state, rotation),
        }
    }

    fn mirror(&self, state: &BlockState, mirror: Mirror) -> BlockState {
        let mut s = match self.kind(&state.name) {
            TransformKind::Fixed | TransformKind::RotateOnly => state.clone(),
            TransformKind::MirrorFlag => {
                let mut s = state.clone();
                if s.properties.contains_key("mirror") {
                    s.properties
                        .insert("mirror".into(), (mirror != Mirror::None).to_string());
                }
                s
            }
            TransformKind::Vanilla => vanilla_mirror(state, mirror),
        };
        if mirror != Mirror::None {
            fix_mirrored_facing(&mut s, state);
        }
        s
    }
}

// ---------------------------------------------------------------------------------------------
// Blueprint transformation
// ---------------------------------------------------------------------------------------------

const TAG_CORNER_ONE: &str = "corner1";
const TAG_CORNER_TWO: &str = "corner2";
const TAG_POS_TAG_MAP: &str = "posTagMap";
const TAG_TAG_POS: &str = "tagPos";
const TAG_SUBSTITUTION_ID: &str = "structurize:blocktagsubstitution";

fn read_pos(c: &Compound, key: &str) -> Option<Pos> {
    match c.get(key)? {
        Value::Compound(p) => Some(Pos::new(int(p, "x"), int(p, "y"), int(p, "z"))),
        _ => None,
    }
}

fn int(c: &Compound, k: &str) -> i32 {
    match c.get(k) {
        Some(Value::Int(v)) => *v,
        Some(Value::Short(v)) => (*v).into(),
        Some(Value::Byte(v)) => (*v).into(),
        _ => 0,
    }
}

fn write_pos(c: &mut Compound, key: &str, p: Pos) {
    let pos = [("x", p.x), ("y", p.y), ("z", p.z)]
        .into_iter()
        .map(|(k, v)| (k.to_string(), Value::Int(v)))
        .collect();
    c.insert(key.into(), Value::Compound(pos));
}

fn set_te_pos(te: &mut Compound, p: Pos) {
    te.insert("x".into(), Value::Int(p.x));
    te.insert("y".into(), Value::Int(p.y));
    te.insert("z".into(), Value::Int(p.z));
}

/// Rotates the anchor's `blueprintDataProvider` data (tag positions and corners, relative to the anchor).
fn transform_blueprint_data(data: &mut Compound, rm: RotationMirror) {
    // IBlueprintDataProviderBE.writeMapToCompound always writes the list.
    data.entry(TAG_POS_TAG_MAP.into())
        .or_insert_with(|| Value::List(Vec::new()));
    if let Some(Value::List(entries)) = data.get_mut(TAG_POS_TAG_MAP) {
        for e in entries.iter_mut() {
            if let Value::Compound(entry) = e
                && let Some(p) = read_pos(entry, TAG_TAG_POS)
            {
                write_pos(entry, TAG_TAG_POS, rm.apply_to_pos(p));
            }
        }
    }
    for key in [TAG_CORNER_ONE, TAG_CORNER_TWO] {
        // Java reads a missing corner as (0,0,0) and always writes it back.
        let p = read_pos(data, key).unwrap_or_default();
        write_pos(data, key, rm.apply_to_pos(p));
    }
}

/// `BlockEntityTagSubstitution.ReplacementBlock.rotateWithMirror`.
fn transform_tag_substitution(
    te: &mut Compound,
    new_pos: Pos,
    rm: RotationMirror,
    rules: &dyn BlockTransform,
) {
    let Some(Value::Compound(replacement)) = te.get_mut("replacement") else {
        return;
    };
    if let Some(Value::Compound(b)) = replacement.get("b") {
        let Ok(state) = BlockState::from_nbt(&Value::Compound(b.clone())) else {
            return;
        };
        let new_state = rules.transform(&state, rm);
        if new_state.is_air() {
            te.remove("replacement");
            return;
        }
        replacement.insert("b".into(), new_state.to_nbt());
    }
    if let Some(Value::Compound(e)) = replacement.get_mut("e") {
        if e.is_empty() {
            replacement.remove("e");
        } else {
            set_te_pos(e, new_pos);
        }
    }
}

fn wrap_degrees(f: f32) -> f32 {
    let mut f = f % 360.0;
    if f >= 180.0 {
        f -= 360.0;
    }
    if f < -180.0 {
        f += 360.0;
    }
    f
}

fn get_doubles(c: &Compound, k: &str) -> Option<[f64; 3]> {
    match c.get(k)? {
        Value::List(l) if l.len() == 3 => {
            let v: Vec<f64> = l
                .iter()
                .filter_map(|v| {
                    if let Value::Double(d) = v {
                        Some(*d)
                    } else {
                        None
                    }
                })
                .collect();
            (v.len() == 3).then(|| [v[0], v[1], v[2]])
        }
        _ => None,
    }
}

/// `Blueprint.transformEntityInfoWithSettings` for entities stored as NBT.
fn transform_entity(e: &mut Compound, offset: Pos, rm: RotationMirror) {
    let hanging_dir_key = if e.contains_key("Facing") {
        Some(("Facing", true))
    } else if e.contains_key("facing") {
        Some(("facing", false))
    } else {
        None
    };
    let tile = match (e.get("TileX"), e.get("TileY"), e.get("TileZ")) {
        (Some(Value::Int(x)), Some(Value::Int(y)), Some(Value::Int(z))) => {
            Some(Pos::new(*x, *y, *z))
        }
        _ => None,
    };

    // Position: hanging entities use their tile, others their exact position.
    if let Some(p) = get_doubles(e, "Pos") {
        let [x, y, z] = rm.apply_to_vec(p);
        let v = [
            x + f64::from(offset.x),
            y + f64::from(offset.y),
            z + f64::from(offset.z),
        ];
        e.insert(
            "Pos".into(),
            Value::List(v.iter().map(|d| Value::Double(*d)).collect()),
        );
    }
    if let Some(t) = tile {
        let p = rm.apply_to_pos(t);
        e.insert("TileX".into(), Value::Int(p.x + offset.x));
        e.insert("TileY".into(), Value::Int(p.y + offset.y));
        e.insert("TileZ".into(), Value::Int(p.z + offset.z));
    }

    let mut dir = hanging_dir_key.and_then(|(k, is3d)| match e.get(k) {
        Some(Value::Byte(b)) if is3d => Direction::from_data_3d(*b),
        Some(Value::Byte(b)) => Some(Direction::from_data_2d(*b)),
        _ => None,
    });

    // Yaw: Entity.mirror then Entity.rotate. HangingEntity overrides both: it turns its
    // direction and treats mirroring as a 180° turn when facing along the mirrored axis.
    let mut yaw = match e.get("Rotation") {
        Some(Value::List(r)) => match r.first() {
            Some(Value::Float(f)) => Some(*f),
            _ => None,
        },
        _ => None,
    };
    if rm.mirrored {
        match dir {
            Some(d) => {
                let r = Mirror::FrontBack.rotation_for(d);
                if d.is_horizontal() {
                    dir = Some(d.rotate(r));
                }
                yaw = yaw.map(|f| wrap_degrees(f) + 90.0 * f32::from(r.quarter_turns()));
            }
            None => yaw = yaw.map(|f| -wrap_degrees(f)),
        }
    }
    if let Some(d) = dir.filter(|d| d.is_horizontal()) {
        dir = Some(d.rotate(rm.rotation));
    }
    if let (Some(f), Some(Value::List(r))) = (yaw, e.get_mut("Rotation")) {
        r[0] = Value::Float(wrap_degrees(f) + 90.0 * f32::from(rm.rotation.quarter_turns()));
    }
    if let (Some((k, is3d)), Some(d)) = (hanging_dir_key, dir) {
        let v = if is3d {
            d.data_3d()
        } else {
            d.data_2d().unwrap_or(0)
        };
        e.insert(k.into(), Value::Byte(v));
    }
}

impl Blueprint {
    /// Rotates/mirrors the blueprint by `transform_by`, on top of its current orientation
    /// (`Blueprint.setRotationMirrorRelative`).
    pub fn transform_relative(&mut self, transform_by: RotationMirror) {
        self.transform_relative_with(transform_by, &DefaultBlockTransform::default());
    }

    /// Rotates/mirrors the blueprint into the absolute orientation `target` (`setRotationMirror`).
    pub fn set_rotation_mirror(&mut self, target: RotationMirror) {
        self.transform_relative(self.rotation_mirror.difference_towards(target));
    }

    pub fn transform_relative_with(&mut self, rm: RotationMirror, rules: &dyn BlockTransform) {
        if rm == RotationMirror::NONE {
            return;
        }
        let primary = self.primary_offset();
        let (sx, sy, sz) = (self.size_x, self.size_y, self.size_z);
        let (nsx, nsz) = if rm.rotation.quarter_turns() % 2 == 1 {
            (sz, sx)
        } else {
            (sx, sz)
        };

        let extremes = rm.apply_to_pos(Pos::new(sx.into(), sy.into(), sz.into()));
        let min = |v: i32| if v < 0 { -v - 1 } else { 0 };
        let offset = Pos::new(min(extremes.x), min(extremes.y), min(extremes.z));
        let place = |p: Pos| {
            let t = rm.apply_to_pos(p);
            Pos::new(t.x + offset.x, t.y + offset.y, t.z + offset.z)
        };

        let void: Vec<bool> = self
            .palette
            .iter()
            .map(|s| s.name == "minecraft:structure_void")
            .collect();
        self.palette = self
            .palette
            .iter()
            .map(|s| rules.transform(s, rm))
            .collect();

        let mut blocks = vec![0u16; self.blocks.len()];
        let new_index =
            |p: Pos| (p.y as usize * nsz as usize + p.z as usize) * nsx as usize + p.x as usize;
        let mut void_positions = Vec::new();
        for y in 0..sy {
            for z in 0..sz {
                for x in 0..sx {
                    let old = (y as usize * sz as usize + z as usize) * sx as usize + x as usize;
                    let value = self.blocks[old];
                    let pos = Pos::new(x.into(), y.into(), z.into());
                    if void[value as usize] {
                        void_positions.push(pos);
                        continue;
                    }
                    blocks[new_index(place(pos))] = value;
                }
            }
        }
        self.blocks = blocks;

        let mut tile_entities = Vec::with_capacity(self.tile_entities.len());
        for mut te in std::mem::take(&mut self.tile_entities) {
            let Some(p) = te_pos(&te) else { continue };
            if void_positions.contains(&p) {
                continue;
            }
            let np = place(p);
            set_te_pos(&mut te, np);
            if matches!(te.get("id"), Some(Value::String(id)) if id == TAG_SUBSTITUTION_ID) {
                transform_tag_substitution(&mut te, np, rm, rules);
            }
            if let Some(Value::Compound(data)) = te.get_mut(TAG_BLUEPRINT_DATA) {
                transform_blueprint_data(data, rm);
            }
            tile_entities.push(te);
        }
        self.tile_entities = tile_entities;

        for e in &mut self.entities {
            transform_entity(e, offset, rm);
        }

        self.stored_primary_offset = Some(place(primary));
        self.size_x = nsx;
        self.size_z = nsz;
        self.rotation_mirror = self.rotation_mirror.then(rm);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(name: &str, props: &[(&str, &str)]) -> BlockState {
        props
            .iter()
            .fold(BlockState::new(name), |s, (k, v)| s.with(*k, *v))
    }

    fn rot(s: &BlockState, r: Rotation) -> BlockState {
        DefaultBlockTransform::default().rotate(s, r)
    }

    fn mir(s: &BlockState) -> BlockState {
        DefaultBlockTransform::default().mirror(s, Mirror::FrontBack)
    }

    #[test]
    fn difference_towards_is_inverse_of_add() {
        // Port of Structurize's RotationMirrorTest.
        for start in RotationMirror::ALL {
            for end in RotationMirror::ALL {
                assert_eq!(start.then(start.difference_towards(end)), end);
            }
        }
    }

    #[test]
    fn rotation_mirror_tables_match_structurize() {
        use Rotation::*;
        let r = |q, m| RotationMirror::new(q, m);
        // mirrorFB
        assert_eq!(
            r(Clockwise90, false).mirrorate(Mirror::FrontBack),
            r(CounterClockwise90, true)
        );
        assert_eq!(
            r(Clockwise180, true).mirrorate(Mirror::FrontBack),
            r(Clockwise180, false)
        );
        // mirrorLR
        assert_eq!(
            r(None, false).mirrorate(Mirror::LeftRight),
            r(Clockwise180, true)
        );
        assert_eq!(
            r(Clockwise90, false).mirrorate(Mirror::LeftRight),
            r(Clockwise90, true)
        );
        assert_eq!(
            r(CounterClockwise90, true).mirrorate(Mirror::LeftRight),
            r(CounterClockwise90, false)
        );
    }

    #[test]
    fn positions() {
        let rm = |q| RotationMirror::new(q, false);
        let p = Pos::new(1, 2, 3);
        assert_eq!(
            rm(Rotation::Clockwise90).apply_to_pos(p),
            Pos::new(-3, 2, 1)
        );
        assert_eq!(
            rm(Rotation::Clockwise180).apply_to_pos(p),
            Pos::new(-1, 2, -3)
        );
        assert_eq!(
            rm(Rotation::CounterClockwise90).apply_to_pos(p),
            Pos::new(3, 2, -1)
        );
        assert_eq!(
            RotationMirror::new(Rotation::None, true).apply_to_pos(p),
            Pos::new(-1, 2, 3)
        );
        // block centres and vectors agree
        let v = RotationMirror::new(Rotation::Clockwise90, true).apply_to_vec([1.5, 2.0, 3.5]);
        let b = RotationMirror::new(Rotation::Clockwise90, true).apply_to_pos(p);
        assert_eq!(v, [f64::from(b.x) + 0.5, 2.0, f64::from(b.z) + 0.5]);
    }

    #[test]
    fn facing_axis_rotation_sides() {
        let s = st(
            "minecraft:oak_stairs",
            &[
                ("facing", "north"),
                ("half", "bottom"),
                ("shape", "inner_left"),
            ],
        );
        assert_eq!(rot(&s, Rotation::Clockwise90).properties["facing"], "east");
        assert_eq!(
            rot(&s, Rotation::Clockwise90).properties["shape"],
            "inner_left"
        );
        let log = st("minecraft:oak_log", &[("axis", "x")]);
        assert_eq!(
            rot(&log, Rotation::CounterClockwise90).properties["axis"],
            "z"
        );
        assert_eq!(rot(&log, Rotation::Clockwise180).properties["axis"], "x");
        let sign = st("minecraft:oak_sign", &[("rotation", "14")]);
        assert_eq!(
            rot(&sign, Rotation::Clockwise90).properties["rotation"],
            "2"
        );
        assert_eq!(mir(&sign).properties["rotation"], "2");
        let fence = st(
            "minecraft:oak_fence",
            &[
                ("north", "true"),
                ("east", "false"),
                ("south", "false"),
                ("west", "false"),
            ],
        );
        let r = rot(&fence, Rotation::Clockwise90);
        assert_eq!(
            (
                r.properties["east"].as_str(),
                r.properties["north"].as_str()
            ),
            ("true", "false")
        );
        let wall = st(
            "minecraft:cobblestone_wall",
            &[
                ("north", "low"),
                ("east", "tall"),
                ("south", "none"),
                ("west", "none"),
                ("up", "true"),
            ],
        );
        let m = mir(&wall);
        assert_eq!(
            (
                m.properties["west"].as_str(),
                m.properties["east"].as_str(),
                m.properties["north"].as_str()
            ),
            ("tall", "none", "low")
        );
    }

    #[test]
    fn rails() {
        let r = st("minecraft:rail", &[("shape", "north_east")]);
        assert_eq!(
            rot(&r, Rotation::Clockwise90).properties["shape"],
            "south_east"
        );
        assert_eq!(
            rot(&r, Rotation::Clockwise180).properties["shape"],
            "south_west"
        );
        assert_eq!(mir(&r).properties["shape"], "north_west");
        let a = st("minecraft:rail", &[("shape", "ascending_north")]);
        assert_eq!(
            rot(&a, Rotation::CounterClockwise90).properties["shape"],
            "ascending_west"
        );
        let ns = st("minecraft:rail", &[("shape", "north_south")]);
        assert_eq!(
            rot(&ns, Rotation::Clockwise90).properties["shape"],
            "east_west"
        );
        assert_eq!(
            rot(&ns, Rotation::Clockwise180).properties["shape"],
            "north_south"
        );
    }

    #[test]
    fn stairs_mirror_like_vanilla() {
        let along = st(
            "minecraft:oak_stairs",
            &[
                ("facing", "east"),
                ("half", "bottom"),
                ("shape", "outer_left"),
            ],
        );
        let m = mir(&along);
        assert_eq!(
            (
                m.properties["facing"].as_str(),
                m.properties["shape"].as_str()
            ),
            ("west", "outer_right")
        );
        let inner = st(
            "minecraft:oak_stairs",
            &[
                ("facing", "east"),
                ("half", "bottom"),
                ("shape", "inner_left"),
            ],
        );
        let m = mir(&inner);
        assert_eq!(
            (
                m.properties["facing"].as_str(),
                m.properties["shape"].as_str()
            ),
            ("west", "inner_left")
        );
        let m = DefaultBlockTransform::default().mirror(
            &st(
                "minecraft:oak_stairs",
                &[
                    ("facing", "north"),
                    ("half", "bottom"),
                    ("shape", "inner_left"),
                ],
            ),
            Mirror::LeftRight,
        );
        assert_eq!(
            (
                m.properties["facing"].as_str(),
                m.properties["shape"].as_str()
            ),
            ("south", "inner_right")
        );
        // facing across the mirror axis: vanilla leaves the state untouched
        let across = st(
            "minecraft:oak_stairs",
            &[
                ("facing", "north"),
                ("half", "bottom"),
                ("shape", "outer_left"),
            ],
        );
        assert_eq!(mir(&across), across);
    }

    #[test]
    fn doors_chests_terracotta() {
        let door = st(
            "minecraft:oak_door",
            &[
                ("facing", "north"),
                ("hinge", "left"),
                ("half", "lower"),
                ("open", "false"),
                ("powered", "false"),
            ],
        );
        let m = mir(&door);
        assert_eq!(
            (
                m.properties["facing"].as_str(),
                m.properties["hinge"].as_str()
            ),
            ("north", "right")
        );
        let chest = st(
            "minecraft:chest",
            &[
                ("facing", "east"),
                ("type", "left"),
                ("waterlogged", "false"),
            ],
        );
        let m = mir(&chest);
        assert_eq!(
            (
                m.properties["facing"].as_str(),
                m.properties["type"].as_str()
            ),
            ("west", "right")
        );
        let t = st("minecraft:white_glazed_terracotta", &[("facing", "north")]);
        assert_eq!(mir(&t).properties["facing"], "east");
        let t = st("minecraft:cyan_glazed_terracotta", &[("facing", "north")]);
        assert_eq!(mir(&t).properties["facing"], "west");
        let t = st("minecraft:magenta_glazed_terracotta", &[("facing", "east")]);
        assert_eq!(mir(&t).properties["facing"], "west");
    }

    #[test]
    fn mod_specific_kinds() {
        let hut = st("minecolonies:blockhutbuilder", &[("facing", "east")]);
        assert_eq!(
            rot(&hut, Rotation::Clockwise90).properties["facing"],
            "south"
        );
        assert_eq!(mir(&hut), hut, "AbstractColonyBlock does not mirror");
        let dc = st(
            "minecolonies:decorationcontroller",
            &[("facing", "east"), ("mirror", "false")],
        );
        let m = mir(&dc);
        assert_eq!(
            (
                m.properties["facing"].as_str(),
                m.properties["mirror"].as_str()
            ),
            ("east", "true")
        );
        let tape = st(
            "minecolonies:blockconstructiontape",
            &[("facing", "east"), ("corner", "false")],
        );
        assert_eq!(rot(&tape, Rotation::Clockwise90), tape);
        let rack = st("minecolonies:blockminecoloniesrack", &[("facing", "east")]);
        assert_eq!(mir(&rack).properties["facing"], "west");
    }

    #[test]
    fn jigsaw_orientation() {
        let j = st("minecraft:jigsaw", &[("orientation", "north_up")]);
        assert_eq!(
            rot(&j, Rotation::Clockwise90).properties["orientation"],
            "east_up"
        );
        assert_eq!(
            mir(&st("minecraft:jigsaw", &[("orientation", "east_up")])).properties["orientation"],
            "west_up"
        );
    }

    #[test]
    fn blueprint_rotation_moves_blocks_and_anchor() {
        let mut bp = Blueprint::new(3, 1, 2);
        bp.set_block(
            2,
            0,
            0,
            st(
                "minecraft:oak_stairs",
                &[
                    ("facing", "north"),
                    ("half", "bottom"),
                    ("shape", "straight"),
                ],
            ),
        );
        bp.stored_primary_offset = Some(Pos::new(2, 0, 0));
        bp.transform_relative(RotationMirror::new(Rotation::Clockwise90, false));
        assert_eq!(bp.size(), (2, 1, 3));
        // (2,0,0) -> (-0, 0, 2) + (sz-1=1, 0, 0) = (1, 0, 2)
        let s = bp.block_at(1, 0, 2).unwrap();
        assert_eq!(
            (s.name.as_str(), s.properties["facing"].as_str()),
            ("minecraft:oak_stairs", "east")
        );
        assert_eq!(bp.primary_offset(), Pos::new(1, 0, 2));
        assert_eq!(
            bp.rotation_mirror,
            RotationMirror::new(Rotation::Clockwise90, false)
        );

        bp.set_rotation_mirror(RotationMirror::NONE);
        assert_eq!(bp.block_at(2, 0, 0).unwrap().properties["facing"], "north");
        assert_eq!(bp.primary_offset(), Pos::new(2, 0, 0));
    }

    #[test]
    fn entities_and_tile_entities() {
        let mut bp = Blueprint::new(4, 1, 2);
        let mut frame = Compound::new();
        frame.insert("id".into(), Value::String("minecraft:item_frame".into()));
        frame.insert(
            "Pos".into(),
            Value::List(vec![
                Value::Double(3.5),
                Value::Double(0.5),
                Value::Double(0.96875),
            ]),
        );
        frame.insert(
            "Rotation".into(),
            Value::List(vec![Value::Float(0.0), Value::Float(0.0)]),
        );
        frame.insert("Facing".into(), Value::Byte(Direction::South.data_3d()));
        for (k, v) in [("TileX", 3), ("TileY", 0), ("TileZ", 0)] {
            frame.insert(k.into(), Value::Int(v));
        }
        bp.entities.push(frame);
        let mut te = Compound::new();
        te.insert("id".into(), Value::String("minecraft:chest".into()));
        set_te_pos(&mut te, Pos::new(3, 0, 1));
        bp.tile_entities.push(te);

        bp.transform_relative(RotationMirror::new(Rotation::Clockwise90, false));
        let f = &bp.entities[0];
        // tile (3,0,0) -> (0,0,3) + offset (1,0,0) = (1,0,3); facing south -> west
        assert_eq!(
            (f["TileX"].clone(), f["TileZ"].clone()),
            (Value::Int(1), Value::Int(3))
        );
        assert_eq!(f["Facing"], Value::Byte(Direction::West.data_3d()));
        assert_eq!(
            get_doubles(f, "Pos").unwrap(),
            [1.0 - 0.96875 + 1.0, 0.5, 3.5]
        );
        assert_eq!(te_pos(&bp.tile_entities[0]), Some(Pos::new(0, 0, 3)));
    }
}
