//! Reader and writer for Structurize `.blueprint` files (format version 1).
//!
//! Port of `com.ldtteam.structurize.blueprints.v1.BlueprintUtil` and the data
//! parts of `Blueprint`. A blueprint file is a gzip-compressed NBT compound:
//!
//! | key             | NBT type        | meaning                                              |
//! |-----------------|-----------------|------------------------------------------------------|
//! | `version`       | byte            | always `1`                                           |
//! | `size_x/y/z`    | short           | dimensions                                           |
//! | `palette`       | list[compound]  | block states, `{Name, Properties?}`                  |
//! | `blocks`        | int array       | palette indices, two `u16` per int, order y → z → x  |
//! | `tile_entities` | list[compound]  | block entity NBT with relative `x`, `y`, `z`         |
//! | `entities`      | list[compound]  | entity NBT with relative `Pos`                       |
//! | `required_mods` | list[string]    | mod ids the blueprint needs                          |
//! | `name`          | string?         | blueprint name                                       |
//! | `architects`    | list[string]?   | authors                                              |
//! | `mcversion`     | int?            | Minecraft data version (missing → 1.12.2 = 1343)     |
//! | `optional_data` | compound?       | per-mod data; `structurize.primary_offset` = anchor  |
//!
//! Data fixing of old block states (Mojang DataFixerUpper) is **not** done here;
//! use [`Blueprint::needs_data_fix`] to detect blueprints that would need it.

use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};

use fastnbt::{IntArray, Value};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};

pub mod snbt;
pub mod transform;
pub use transform::{
    BlockTransform, DefaultBlockTransform, Direction, Mirror, Rotation, RotationMirror,
    TransformKind,
};

pub type Compound = HashMap<String, Value>;

/// Data version used by Structurize when `mcversion` is missing (Minecraft 1.12.2).
pub const DEFAULT_DATA_VERSION: i32 = 1343;
/// Data version of Minecraft 1.20.1, the version MineColonies targets.
pub const DATA_VERSION_1_20_1: i32 = 3465;

/// Key of the Structurize data inside a block entity that makes it a blueprint anchor
/// (`IBlueprintDataProviderBE.TAG_BLUEPRINTDATA`).
pub const TAG_BLUEPRINT_DATA: &str = "blueprintDataProvider";

/// Blocks implementing Structurize's `IAnchorBlock` in Structurize and MineColonies.
pub const ANCHOR_BLOCKS: &[&str] = &[
    "structurize:blocktagsubstitution",
    "minecolonies:blockhutplantationfield",
    "minecolonies:decorationcontroller",
];

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error("nbt error: {0}")]
    Nbt(#[from] fastnbt::error::Error),
    #[error("root tag is not a compound")]
    RootNotCompound,
    #[error("unsupported blueprint version {0}")]
    UnsupportedVersion(i8),
    #[error("missing or malformed field `{0}`")]
    Field(&'static str),
    #[error("negative size {0}x{1}x{2}")]
    NegativeSize(i16, i16, i16),
    #[error("`blocks` holds {got} entries, structure needs {need}")]
    BlocksTooShort { got: usize, need: usize },
    #[error("palette index {index} at ({x}, {y}, {z}) is out of range (palette size {size})")]
    PaletteIndex {
        index: u16,
        x: u16,
        y: u16,
        z: u16,
        size: usize,
    },
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Pos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

/// A block state as stored in the palette: registry name plus string properties.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockState {
    pub name: String,
    pub properties: BTreeMap<String, String>,
}

impl BlockState {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            properties: BTreeMap::new(),
        }
    }

    pub fn with(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.properties.insert(key.into(), value.into());
        self
    }

    pub fn air() -> Self {
        Self::new("minecraft:air")
    }

    /// Namespace of the registry name (`minecraft` when none is given).
    pub fn namespace(&self) -> &str {
        self.name.split_once(':').map_or("minecraft", |(ns, _)| ns)
    }

    pub fn is_air(&self) -> bool {
        matches!(
            self.name.as_str(),
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
        )
    }

    fn from_nbt(value: &Value) -> Result<Self> {
        let Value::Compound(c) = value else {
            return Err(Error::Field("palette"));
        };
        let name = get_string(c, "Name").ok_or(Error::Field("palette.Name"))?;
        let mut properties = BTreeMap::new();
        if let Some(Value::Compound(props)) = c.get("Properties") {
            for (k, v) in props {
                if let Value::String(s) = v {
                    properties.insert(k.clone(), s.clone());
                }
            }
        }
        Ok(Self { name, properties })
    }

    fn to_nbt(&self) -> Value {
        let mut c = Compound::new();
        c.insert("Name".into(), Value::String(self.name.clone()));
        if !self.properties.is_empty() {
            let props = self
                .properties
                .iter()
                .map(|(k, v)| (k.clone(), Value::String(v.clone())))
                .collect();
            c.insert("Properties".into(), Value::Compound(props));
        }
        Value::Compound(c)
    }
}

impl std::fmt::Display for BlockState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)?;
        if !self.properties.is_empty() {
            let props: Vec<_> = self
                .properties
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect();
            write!(f, "[{}]", props.join(","))?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Blueprint {
    size_x: u16,
    size_y: u16,
    size_z: u16,
    pub palette: Vec<BlockState>,
    /// Palette indices, index = `(y * size_z + z) * size_x + x`.
    blocks: Vec<u16>,
    /// Block entity NBT; each carries relative `x`, `y`, `z` ints.
    pub tile_entities: Vec<Compound>,
    /// Entity NBT; `Pos` is relative to the blueprint origin.
    pub entities: Vec<Compound>,
    pub required_mods: Vec<String>,
    pub name: Option<String>,
    pub architects: Option<Vec<String>>,
    /// `mcversion`; `None` means the file had none (treated as 1.12.2).
    pub data_version: Option<i32>,
    /// Anchor stored in `optional_data.structurize.primary_offset`.
    pub stored_primary_offset: Option<Pos>,
    /// Remaining `optional_data` entries of other mods, kept for round trips.
    pub optional_data: Compound,
    /// Orientation relative to the file contents (not saved; files are always `NONE`).
    pub rotation_mirror: RotationMirror,
}

impl Blueprint {
    /// Creates an empty blueprint filled with air (palette index 0).
    pub fn new(size_x: u16, size_y: u16, size_z: u16) -> Self {
        Self {
            size_x,
            size_y,
            size_z,
            palette: vec![BlockState::air()],
            blocks: vec![0; size_x as usize * size_y as usize * size_z as usize],
            tile_entities: Vec::new(),
            entities: Vec::new(),
            required_mods: Vec::new(),
            name: None,
            architects: None,
            data_version: Some(DATA_VERSION_1_20_1),
            stored_primary_offset: None,
            optional_data: Compound::new(),
            rotation_mirror: RotationMirror::NONE,
        }
    }

    pub fn size(&self) -> (u16, u16, u16) {
        (self.size_x, self.size_y, self.size_z)
    }

    pub fn volume(&self) -> usize {
        self.blocks.len()
    }

    fn index(&self, x: u16, y: u16, z: u16) -> Option<usize> {
        (x < self.size_x && y < self.size_y && z < self.size_z).then(|| {
            (y as usize * self.size_z as usize + z as usize) * self.size_x as usize + x as usize
        })
    }

    pub fn palette_index_at(&self, x: u16, y: u16, z: u16) -> Option<u16> {
        self.index(x, y, z).map(|i| self.blocks[i])
    }

    pub fn block_at(&self, x: u16, y: u16, z: u16) -> Option<&BlockState> {
        self.palette_index_at(x, y, z)
            .map(|i| &self.palette[i as usize])
    }

    /// Sets a block, adding the state to the palette if needed.
    /// Returns `false` when the position is outside the blueprint.
    pub fn set_block(&mut self, x: u16, y: u16, z: u16, state: BlockState) -> bool {
        let Some(i) = self.index(x, y, z) else {
            return false;
        };
        let idx = match self.palette.iter().position(|s| *s == state) {
            Some(p) => p,
            None => {
                self.palette.push(state);
                self.palette.len() - 1
            }
        };
        self.blocks[i] = idx as u16;
        true
    }

    /// Iterates over all positions as `(x, y, z, state)` in storage order.
    pub fn iter_blocks(&self) -> impl Iterator<Item = (u16, u16, u16, &BlockState)> + '_ {
        let (sx, sz) = (self.size_x as usize, self.size_z as usize);
        self.blocks.iter().enumerate().map(move |(i, &p)| {
            let x = i % sx;
            let z = (i / sx) % sz;
            let y = i / (sx * sz);
            (x as u16, y as u16, z as u16, &self.palette[p as usize])
        })
    }

    pub fn tile_entity_at(&self, pos: Pos) -> Option<&Compound> {
        self.tile_entities.iter().find(|te| te_pos(te) == Some(pos))
    }

    /// Effective data version (`mcversion`, or 1.12.2 when absent).
    pub fn effective_data_version(&self) -> i32 {
        self.data_version.unwrap_or(DEFAULT_DATA_VERSION)
    }

    /// Whether Structurize would run Mojang's data fixers on this blueprint
    /// when loading it into Minecraft 1.20.1.
    pub fn needs_data_fix(&self) -> bool {
        self.effective_data_version() < DATA_VERSION_1_20_1
    }

    /// The anchor ("primary block") offset, as `Blueprint.getPrimaryBlockOffset()` computes it.
    pub fn primary_offset(&self) -> Pos {
        self.primary_offset_with(|s| ANCHOR_BLOCKS.contains(&s.name.as_str()))
    }

    /// Like [`primary_offset`](Self::primary_offset) with a custom anchor-block predicate.
    ///
    /// Uses the stored offset if present; otherwise the single block that is an anchor
    /// block or has a block entity with [`TAG_BLUEPRINT_DATA`]; otherwise the bottom centre.
    pub fn primary_offset_with(&self, is_anchor_block: impl Fn(&BlockState) -> bool) -> Pos {
        if let Some(p) = self.stored_primary_offset {
            return p;
        }
        let mut found: Vec<Pos> = self
            .iter_blocks()
            .filter(|(_, _, _, s)| is_anchor_block(s))
            .map(|(x, y, z, _)| Pos::new(x.into(), y.into(), z.into()))
            .collect();
        for te in &self.tile_entities {
            if te.contains_key(TAG_BLUEPRINT_DATA)
                && let Some(p) = te_pos(te)
                && !found.contains(&p)
            {
                found.push(p);
            }
        }
        if found.len() == 1 {
            found[0]
        } else {
            Pos::new(i32::from(self.size_x / 2), 0, i32::from(self.size_z / 2))
        }
    }

    /// Parses a blueprint from file bytes (gzip-compressed or raw NBT).
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let raw;
        let nbt = if bytes.starts_with(&[0x1f, 0x8b]) {
            let mut out = Vec::new();
            GzDecoder::new(bytes).read_to_end(&mut out)?;
            raw = out;
            &raw[..]
        } else {
            bytes
        };
        match fastnbt::from_bytes::<Value>(nbt)? {
            Value::Compound(c) => Self::from_nbt(&c),
            _ => Err(Error::RootNotCompound),
        }
    }

    pub fn read_file(path: impl AsRef<std::path::Path>) -> Result<Self> {
        Self::from_bytes(&std::fs::read(path)?)
    }

    pub fn from_nbt(tag: &Compound) -> Result<Self> {
        let version = match tag.get("version") {
            Some(Value::Byte(v)) => *v,
            _ => 0,
        };
        if version != 1 {
            return Err(Error::UnsupportedVersion(version));
        }
        let sx = get_short(tag, "size_x").ok_or(Error::Field("size_x"))?;
        let sy = get_short(tag, "size_y").ok_or(Error::Field("size_y"))?;
        let sz = get_short(tag, "size_z").ok_or(Error::Field("size_z"))?;
        if sx < 0 || sy < 0 || sz < 0 {
            return Err(Error::NegativeSize(sx, sy, sz));
        }
        let (size_x, size_y, size_z) = (sx as u16, sy as u16, sz as u16);

        let required_mods = get_list(tag, "required_mods")
            .ok_or(Error::Field("required_mods"))?
            .iter()
            .filter_map(as_string)
            .collect();

        let palette = get_list(tag, "palette")
            .ok_or(Error::Field("palette"))?
            .iter()
            .map(BlockState::from_nbt)
            .collect::<Result<Vec<_>>>()?;

        let ints: &[i32] = match tag.get("blocks") {
            Some(Value::IntArray(a)) => a,
            _ => return Err(Error::Field("blocks")),
        };
        let blocks = unpack_blocks(ints, size_x, size_y, size_z)?;
        for (i, &p) in blocks.iter().enumerate() {
            if p as usize >= palette.len() {
                let (sxu, szu) = (size_x as usize, size_z as usize);
                return Err(Error::PaletteIndex {
                    index: p,
                    x: (i % sxu) as u16,
                    y: (i / (sxu * szu)) as u16,
                    z: ((i / sxu) % szu) as u16,
                    size: palette.len(),
                });
            }
        }

        let tile_entities =
            compounds(get_list(tag, "tile_entities").ok_or(Error::Field("tile_entities"))?);
        let entities = compounds(get_list(tag, "entities").ok_or(Error::Field("entities"))?);

        let name = get_string(tag, "name");
        let architects =
            get_list(tag, "architects").map(|l| l.iter().filter_map(as_string).collect());
        let data_version = match tag.get("mcversion") {
            Some(Value::Int(v)) => Some(*v),
            _ => None,
        };

        let mut optional_data = match tag.get("optional_data") {
            Some(Value::Compound(c)) => c.clone(),
            _ => Compound::new(),
        };
        let mut stored_primary_offset = None;
        if let Some(Value::Compound(mut structurize)) = optional_data.remove("structurize") {
            if let Some(Value::Compound(p)) = structurize.remove("primary_offset") {
                stored_primary_offset = Some(Pos::new(
                    get_int(&p, "x").unwrap_or(0),
                    get_int(&p, "y").unwrap_or(0),
                    get_int(&p, "z").unwrap_or(0),
                ));
            }
            if !structurize.is_empty() {
                optional_data.insert("structurize".into(), Value::Compound(structurize));
            }
        }

        Ok(Self {
            size_x,
            size_y,
            size_z,
            palette,
            blocks,
            tile_entities,
            entities,
            required_mods,
            name,
            architects,
            data_version,
            stored_primary_offset,
            optional_data,
            rotation_mirror: RotationMirror::NONE,
        })
    }

    /// Serializes to an NBT compound, mirroring `BlueprintUtil.writeBlueprintToNBT`.
    /// Like Structurize, the anchor is always written to `optional_data`.
    pub fn to_nbt(&self) -> Compound {
        let mut t = Compound::new();
        t.insert("version".into(), Value::Byte(1));
        t.insert("size_x".into(), Value::Short(self.size_x as i16));
        t.insert("size_y".into(), Value::Short(self.size_y as i16));
        t.insert("size_z".into(), Value::Short(self.size_z as i16));
        t.insert(
            "palette".into(),
            Value::List(self.palette.iter().map(BlockState::to_nbt).collect()),
        );
        t.insert(
            "blocks".into(),
            Value::IntArray(IntArray::new(pack_blocks(&self.blocks))),
        );
        t.insert(
            "tile_entities".into(),
            Value::List(
                self.tile_entities
                    .iter()
                    .cloned()
                    .map(Value::Compound)
                    .collect(),
            ),
        );
        t.insert(
            "entities".into(),
            Value::List(self.entities.iter().cloned().map(Value::Compound).collect()),
        );
        t.insert(
            "required_mods".into(),
            Value::List(
                self.required_mods
                    .iter()
                    .cloned()
                    .map(Value::String)
                    .collect(),
            ),
        );
        if let Some(name) = &self.name {
            t.insert("name".into(), Value::String(name.clone()));
        }
        if let Some(a) = &self.architects {
            t.insert(
                "architects".into(),
                Value::List(a.iter().cloned().map(Value::String).collect()),
            );
        }
        if let Some(v) = self.data_version {
            t.insert("mcversion".into(), Value::Int(v));
        }
        let mut optional = self.optional_data.clone();
        let mut structurize = match optional.remove("structurize") {
            Some(Value::Compound(c)) => c,
            _ => Compound::new(),
        };
        let p = self.primary_offset();
        let pos = [("x", p.x), ("y", p.y), ("z", p.z)]
            .into_iter()
            .map(|(k, v)| (k.to_string(), Value::Int(v)))
            .collect();
        structurize.insert("primary_offset".into(), Value::Compound(pos));
        optional.insert("structurize".into(), Value::Compound(structurize));
        t.insert("optional_data".into(), Value::Compound(optional));
        t
    }

    /// Gzip-compressed NBT, the on-disk `.blueprint` format.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let nbt = fastnbt::to_bytes(&Value::Compound(self.to_nbt()))?;
        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        enc.write_all(&nbt)?;
        Ok(enc.finish()?)
    }

    pub fn write_file(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        Ok(std::fs::write(path, self.to_bytes()?)?)
    }
}

/// Unpacks `blocks`: each int holds two palette indices, high half first.
fn unpack_blocks(ints: &[i32], sx: u16, sy: u16, sz: u16) -> Result<Vec<u16>> {
    let need = sx as usize * sy as usize * sz as usize;
    if ints.len() * 2 < need {
        return Err(Error::BlocksTooShort {
            got: ints.len() * 2,
            need,
        });
    }
    Ok(ints
        .iter()
        .flat_map(|&v| [(v as u32 >> 16) as u16, v as u16])
        .take(need)
        .collect())
}

/// Packs palette indices two per int. Matches Structurize for indices below 32768;
/// above that Java's sign extension corrupts the high half, which is not reproduced.
fn pack_blocks(blocks: &[u16]) -> Vec<i32> {
    blocks
        .chunks(2)
        .map(|c| ((u32::from(c[0]) << 16) | u32::from(c.get(1).copied().unwrap_or(0))) as i32)
        .collect()
}

pub fn te_pos(te: &Compound) -> Option<Pos> {
    Some(Pos::new(
        get_int(te, "x")?,
        get_int(te, "y")?,
        get_int(te, "z")?,
    ))
}

fn get_short(c: &Compound, k: &str) -> Option<i16> {
    match c.get(k)? {
        Value::Short(v) => Some(*v),
        Value::Byte(v) => Some((*v).into()),
        Value::Int(v) => i16::try_from(*v).ok(),
        _ => None,
    }
}

/// Reads an int like Minecraft's `CompoundTag.getInt`, which accepts any numeric tag.
fn get_int(c: &Compound, k: &str) -> Option<i32> {
    match c.get(k)? {
        Value::Int(v) => Some(*v),
        Value::Short(v) => Some((*v).into()),
        Value::Byte(v) => Some((*v).into()),
        Value::Long(v) => Some(*v as i32),
        _ => None,
    }
}

fn get_string(c: &Compound, k: &str) -> Option<String> {
    c.get(k).and_then(as_string)
}

fn as_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        _ => None,
    }
}

fn get_list<'a>(c: &'a Compound, k: &str) -> Option<&'a [Value]> {
    match c.get(k)? {
        Value::List(l) => Some(l),
        _ => None,
    }
}

fn compounds(list: &[Value]) -> Vec<Compound> {
    list.iter()
        .filter_map(|v| match v {
            Value::Compound(c) => Some(c.clone()),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_unpack_odd_volume() {
        let blocks: Vec<u16> = (0..27).map(|i| (i * 1000 % 40000) as u16).collect();
        let packed = pack_blocks(&blocks);
        assert_eq!(packed.len(), 14);
        assert_eq!(unpack_blocks(&packed, 3, 3, 3).unwrap(), blocks);
    }

    #[test]
    fn packing_matches_java_layout() {
        // Java: ints[0] = blocks[0] << 16 | blocks[1]; trailing odd entry goes to the high half.
        assert_eq!(pack_blocks(&[1, 2, 3]), vec![(1 << 16) | 2, 3 << 16]);
    }

    #[test]
    fn storage_order_is_y_z_x() {
        let mut bp = Blueprint::new(2, 3, 4);
        bp.set_block(1, 2, 3, BlockState::new("minecraft:stone"));
        assert_eq!(
            bp.blocks.iter().position(|&b| b != 0),
            Some((2 * 4 + 3) * 2 + 1)
        );
        let (x, y, z, s) = bp.iter_blocks().find(|b| !b.3.is_air()).unwrap();
        assert_eq!((x, y, z, s.name.as_str()), (1, 2, 3, "minecraft:stone"));
    }

    #[test]
    fn round_trip() {
        let mut bp = Blueprint::new(3, 2, 5);
        bp.name = Some("test".into());
        bp.architects = Some(vec!["someone".into()]);
        bp.required_mods = vec!["domum_ornamentum".into()];
        bp.set_block(
            0,
            0,
            0,
            BlockState::new("minecraft:oak_stairs")
                .with("facing", "north")
                .with("half", "bottom"),
        );
        bp.set_block(2, 1, 4, BlockState::new("domum_ornamentum:framed_light"));
        let mut te = Compound::new();
        te.insert("id".into(), Value::String("minecraft:chest".into()));
        for (k, v) in [("x", 2), ("y", 1), ("z", 4)] {
            te.insert(k.into(), Value::Int(v));
        }
        bp.tile_entities.push(te);
        bp.stored_primary_offset = Some(Pos::new(1, 0, 2));

        let back = Blueprint::from_bytes(&bp.to_bytes().unwrap()).unwrap();
        assert_eq!(back, bp);
        assert_eq!(
            back.tile_entity_at(Pos::new(2, 1, 4)).unwrap()["id"],
            Value::String("minecraft:chest".into())
        );
    }

    #[test]
    fn anchor_detection() {
        let mut bp = Blueprint::new(5, 3, 7);
        assert_eq!(
            bp.primary_offset(),
            Pos::new(2, 0, 3),
            "fallback is bottom centre"
        );

        bp.set_block(
            4,
            1,
            6,
            BlockState::new("minecolonies:decorationcontroller"),
        );
        assert_eq!(
            bp.primary_offset(),
            Pos::new(4, 1, 6),
            "single anchor block"
        );

        let mut te = Compound::new();
        te.insert(TAG_BLUEPRINT_DATA.into(), Value::Compound(Compound::new()));
        for (k, v) in [("x", 0), ("y", 0), ("z", 0)] {
            te.insert(k.into(), Value::Int(v));
        }
        bp.tile_entities.push(te);
        assert_eq!(
            bp.primary_offset(),
            Pos::new(2, 0, 3),
            "two candidates fall back to centre"
        );

        bp.stored_primary_offset = Some(Pos::new(1, 1, 1));
        assert_eq!(bp.primary_offset(), Pos::new(1, 1, 1), "stored offset wins");
    }

    #[test]
    fn rejects_bad_palette_index() {
        let mut nbt = Blueprint::new(1, 1, 2).to_nbt();
        nbt.insert(
            "blocks".into(),
            Value::IntArray(IntArray::new(vec![5 << 16])),
        );
        assert!(matches!(
            Blueprint::from_nbt(&nbt),
            Err(Error::PaletteIndex { index: 5, .. })
        ));
    }
}
