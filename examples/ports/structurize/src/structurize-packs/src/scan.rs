//! The scan tool: a world region into a blueprint (`BlueprintUtil.createBlueprint`), the checks
//! and file name of `ItemScanTool.saveStructure` (also behind `/structurize scan`), where the
//! client stores the scan, and the tool's slots (`ScanToolData`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use fastnbt::Value;
use structurize_blueprint::{BlockState, Blueprint, Compound, Pos, TAG_BLUEPRINT_DATA};

use crate::{BLUEPRINT_FOLDER, SCANS_FOLDER, normalize, safe_pack_name};

/// Structurize's mod id; its blocks never make a required mod.
pub const MOD_ID: &str = "structurize";
/// `schematicBlockLimit` default.
pub const DEFAULT_BLOCK_LIMIT: i64 = 100_000;
pub const ANCHOR_POS_OUTSIDE_SCHEMATIC: &str = "item.sceptersteel.badanchorpos";
pub const MAX_SCHEMATIC_SIZE_REACHED: &str = "item.sceptersteel.toobig";
pub const SCAN_BAD_ANCHOR: &str = "com.ldtteam.structurize.gui.scantool.scanbadanchor";

/// An entity as the scanner sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct ScanEntity {
    /// `serializeNBT`.
    pub nbt: Compound,
    /// `position()`.
    pub pos: [f64; 3],
    /// `blockPosition()`, or the attached block for hanging entities (`HangingEntity.getPos`).
    pub block_pos: Pos,
    /// `getType().canSerialize()`.
    pub serializable: bool,
}

/// What the scanner reads from the world.
pub trait ScanWorld {
    fn block_state(&self, pos: Pos) -> BlockState;
    /// `saveWithFullMetadata` of the block entity there.
    fn block_entity(&self, pos: Pos) -> Option<Compound>;
    /// Entities whose boxes touch `[min, max)`.
    fn entities_in(&self, min: [f64; 3], max: [f64; 3]) -> Vec<ScanEntity>;
    /// In `structurize:blueprint_blacklist` (empty in Structurize's own data).
    fn is_blacklisted(&self, _state: &BlockState) -> bool {
        false
    }
    fn mod_loaded(&self, namespace: &str) -> bool;
    /// `instanceof IAnchorBlock`.
    fn is_anchor_block(&self, state: &BlockState) -> bool {
        structurize_blueprint::ANCHOR_BLOCKS.contains(&state.name.as_str())
    }
    /// The block entity there is an `IBlueprintDataProviderBE` (a hut, a decoration controller…).
    fn is_blueprint_provider(&self, pos: Pos) -> bool;
}

/// What `createBlueprint` writes back into the anchor's block entity when the anchor provides
/// blueprint data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderUpdate {
    /// World position of the anchor.
    pub pos: Pos,
    /// `setSchematicName` / `setBlueprintPath`, only when a name was given.
    pub schematic_name: Option<String>,
    pub blueprint_path: Option<String>,
    /// Corners relative to the anchor.
    pub corner1: Pos,
    pub corner2: Pos,
}

/// `FilenameUtils.getBaseName`: the file name without directories and the last extension.
pub fn base_name(name: &str) -> &str {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    match file.rfind('.') {
        Some(i) => &file[..i],
        None => file,
    }
}

fn pos_compound(p: Pos, upper: bool) -> Value {
    let (x, y, z) = if upper {
        ("X", "Y", "Z")
    } else {
        ("x", "y", "z")
    };
    Value::Compound(HashMap::from([
        (x.into(), Value::Int(p.x)),
        (y.into(), Value::Int(p.y)),
        (z.into(), Value::Int(p.z)),
    ]))
}

/// `BlueprintUtil.createBlueprint`: blocks in `betweenClosed` order (x, then y, then z) so the
/// palette fills in that order; blacklisted blocks and blocks of mods that aren't loaded become
/// air; block entities get short `x`/`y`/`z`; entities get positions relative to `pos`; the
/// anchor is the given one or the computed one; a blueprint-data anchor gets the name and
/// corners.
#[allow(clippy::too_many_arguments)]
pub fn create_blueprint(
    world: &dyn ScanWorld,
    pos: Pos,
    save_entities: bool,
    size: (u16, u16, u16),
    name: Option<&str>,
    anchor: Option<Pos>,
) -> (Blueprint, Option<ProviderUpdate>) {
    let (sx, sy, sz) = size;
    let mut bp = Blueprint::new(sx, sy, sz);
    bp.data_version = Some(structurize_blueprint::DATA_VERSION_1_20_1);
    let mut required: Vec<String> = Vec::new();
    for z in 0..sz {
        for y in 0..sy {
            for x in 0..sx {
                let wp = Pos::new(
                    pos.x + i32::from(x),
                    pos.y + i32::from(y),
                    pos.z + i32::from(z),
                );
                let state = world.block_state(wp);
                if world.is_blacklisted(&state) {
                    continue;
                }
                let ns = state.namespace().to_owned();
                if ns != "minecraft" && ns != MOD_ID {
                    if !world.mod_loaded(&ns) {
                        continue; // left as air
                    }
                    if !required.contains(&ns) {
                        required.push(ns);
                    }
                }
                if let Some(mut te) = world.block_entity(wp) {
                    te.insert("x".into(), Value::Short(x as i16));
                    te.insert("y".into(), Value::Short(y as i16));
                    te.insert("z".into(), Value::Short(z as i16));
                    bp.tile_entities.push(te);
                }
                bp.set_block(x, y, z, state);
            }
        }
    }
    bp.required_mods = required;

    if save_entities {
        let min = [f64::from(pos.x), f64::from(pos.y), f64::from(pos.z)];
        let max = [
            min[0] + f64::from(sx),
            min[1] + f64::from(sy),
            min[2] + f64::from(sz),
        ];
        for e in world.entities_in(min, max) {
            if !e.serializable {
                continue;
            }
            let mut tag = e.nbt;
            tag.insert(
                "Pos".into(),
                Value::List(vec![
                    Value::Double(e.pos[0] - min[0]),
                    Value::Double(e.pos[1] - min[1]),
                    Value::Double(e.pos[2] - min[2]),
                ]),
            );
            tag.insert("TileX".into(), Value::Int(e.block_pos.x - pos.x));
            tag.insert("TileY".into(), Value::Int(e.block_pos.y - pos.y));
            tag.insert("TileZ".into(), Value::Int(e.block_pos.z - pos.z));
            bp.entities.push(tag);
        }
    }

    if let Some(a) = anchor {
        bp.stored_primary_offset = Some(Pos::new(a.x - pos.x, a.y - pos.y, a.z - pos.z));
    }
    let offset = bp.primary_offset_with(|s| world.is_anchor_block(s));
    // the offset is computed once in Java and cached, so it's stored here as well
    bp.stored_primary_offset = Some(offset);

    let anchor_world = Pos::new(pos.x + offset.x, pos.y + offset.y, pos.z + offset.z);
    let mut update = None;
    if world.is_blueprint_provider(anchor_world) {
        let corner1 = Pos::new(-offset.x, -offset.y, -offset.z);
        let corner2 = Pos::new(
            i32::from(sx) - 1 - offset.x,
            i32::from(sy) - 1 - offset.y,
            i32::from(sz) - 1 - offset.z,
        );
        let file = name.map(|n| base_name(n).to_owned());
        let te = bp
            .tile_entities
            .iter_mut()
            .find(|t| structurize_blueprint::te_pos(t) == Some(offset));
        if let Some(Value::Compound(data)) = te.and_then(|t| t.get_mut(TAG_BLUEPRINT_DATA)) {
            if let Some(f) = &file {
                data.insert("schematicName".into(), Value::String(f.clone()));
            }
            data.insert("corner1".into(), pos_compound(corner1, false));
            data.insert("corner2".into(), pos_compound(corner2, false));
        }
        update = Some(ProviderUpdate {
            pos: anchor_world,
            schematic_name: file,
            blueprint_path: name.map(str::to_owned),
            corner1,
            corner2,
        });
    }
    if let Some(n) = name {
        bp.name = Some(n.to_owned());
    }
    (bp, update)
}

/// `BoxPreviewData`: two corners and an optional anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScanBox {
    pub pos1: Pos,
    pub pos2: Pos,
    pub anchor: Option<Pos>,
}

impl ScanBox {
    pub fn min(&self) -> Pos {
        Pos::new(
            self.pos1.x.min(self.pos2.x),
            self.pos1.y.min(self.pos2.y),
            self.pos1.z.min(self.pos2.z),
        )
    }

    pub fn max(&self) -> Pos {
        Pos::new(
            self.pos1.x.max(self.pos2.x),
            self.pos1.y.max(self.pos2.y),
            self.pos1.z.max(self.pos2.z),
        )
    }

    pub fn contains(&self, p: Pos) -> bool {
        let (a, b) = (self.min(), self.max());
        (a.x..=b.x).contains(&p.x) && (a.y..=b.y).contains(&p.y) && (a.z..=b.z).contains(&p.z)
    }

    /// Spans as `BoundingBox.getXSpan` etc.
    pub fn spans(&self) -> (i64, i64, i64) {
        let (a, b) = (self.min(), self.max());
        (
            i64::from(b.x - a.x) + 1,
            i64::from(b.y - a.y) + 1,
            i64::from(b.z - a.z) + 1,
        )
    }
}

/// Why `saveStructure` stopped (each a chat message to the player, except the last).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanError {
    /// [`ANCHOR_POS_OUTSIDE_SCHEMATIC`].
    AnchorOutside,
    /// [`MAX_SCHEMATIC_SIZE_REACHED`] with the limit.
    TooBig(i64),
    /// `/structurize scan` without a file name hands Java a `null` name, which throws.
    NoName,
}

/// A finished scan, as sent to the client in `SaveScanMessage`.
#[derive(Debug, Clone)]
pub struct Scan {
    pub blueprint: Blueprint,
    pub file_name: String,
    pub provider: Option<ProviderUpdate>,
    /// [`SCAN_BAD_ANCHOR`]: no anchor given, the computed one is the default centre, and more
    /// than one block holds blueprint data.
    pub bad_anchor_warning: bool,
}

/// `ItemScanTool.saveStructure`. `name` is the slot's name (`None` is Java's `null`); an empty
/// one becomes `SCAN_<now>` with `now` as `yyyy-MM-dd_HH-mm-ss`. `.blueprint` is appended unless
/// the name already contains it anywhere.
pub fn save_structure(
    world: &dyn ScanWorld,
    name: Option<&str>,
    scan_box: &ScanBox,
    save_entities: bool,
    block_limit: i64,
    now: &str,
) -> Result<Scan, ScanError> {
    if let Some(a) = scan_box.anchor
        && !scan_box.contains(a)
    {
        return Err(ScanError::AnchorOutside);
    }
    let (sx, sy, sz) = scan_box.spans();
    if sx * sy * sz > block_limit {
        return Err(ScanError::TooBig(block_limit));
    }
    let name = name.ok_or(ScanError::NoName)?;
    let mut file_name = if name.is_empty() {
        format!("SCAN_{now}")
    } else {
        name.to_owned()
    };
    if !file_name.contains(".blueprint") {
        file_name.push_str(".blueprint");
    }
    // Java casts the spans to short.
    let size = (sx as i16 as u16, sy as i16 as u16, sz as i16 as u16);
    let (blueprint, provider) = create_blueprint(
        world,
        scan_box.min(),
        save_entities,
        size,
        Some(&file_name),
        scan_box.anchor,
    );
    let (bx, _, bz) = blueprint.size();
    let centre = Pos::new(i32::from(bx / 2), 0, i32::from(bz / 2));
    let bad_anchor_warning = scan_box.anchor.is_none()
        && blueprint.primary_offset() == centre
        && blueprint
            .tile_entities
            .iter()
            .filter(|t| t.contains_key(TAG_BLUEPRINT_DATA))
            .count()
            > 1;
    Ok(Scan {
        blueprint,
        file_name,
        provider,
        bad_anchor_warning,
    })
}

/// `ClientStructurePackLoader.handleSaveScanMessage`: where the client writes a scan,
/// `<game>/blueprints/<safe user name, lower-cased>/scans/<file>`; `None` when the name would
/// leave that folder or is the folder itself.
pub fn scan_save_path(game_dir: &Path, user_name: &str, file_name: &str) -> Option<PathBuf> {
    let pack = safe_pack_name(user_name).to_lowercase();
    let folder = normalize(
        &std::path::absolute(
            game_dir
                .join(BLUEPRINT_FOLDER)
                .join(pack)
                .join(SCANS_FOLDER),
        )
        .ok()?,
    );
    let target = normalize(&folder.join(file_name));
    (target.starts_with(&folder) && target != folder).then_some(target)
}

/// `ScanToolData`: the tool's 10 slots in its item tag.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanToolData {
    pub tag: Compound,
}

pub const NUM_SLOTS: i32 = 10;
const NBT_SLOTS: &str = "structurize:slots";
const NBT_CURRENT: &str = "structurize:cur";

/// A slot: a name and a box.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScanSlot {
    pub name: String,
    pub scan_box: ScanBox,
}

fn read_block_pos(v: Option<&Value>) -> Pos {
    let get = |k: &str| match v {
        Some(Value::Compound(c)) => match c.get(k) {
            Some(Value::Int(i)) => *i,
            Some(Value::Short(i)) => i32::from(*i),
            Some(Value::Byte(i)) => i32::from(*i),
            Some(Value::Long(i)) => *i as i32,
            _ => 0,
        },
        _ => 0,
    };
    Pos::new(get("X"), get("Y"), get("Z"))
}

impl ScanSlot {
    pub fn read(tag: &Compound) -> Self {
        Self {
            name: match tag.get("n") {
                Some(Value::String(s)) => s.clone(),
                _ => String::new(),
            },
            scan_box: ScanBox {
                pos1: read_block_pos(tag.get("c1")),
                pos2: read_block_pos(tag.get("c2")),
                anchor: tag.contains_key("a").then(|| read_block_pos(tag.get("a"))),
            },
        }
    }

    pub fn write(&self) -> Compound {
        let mut t = HashMap::new();
        t.insert("c1".into(), pos_compound(self.scan_box.pos1, true));
        t.insert("c2".into(), pos_compound(self.scan_box.pos2, true));
        if let Some(a) = self.scan_box.anchor {
            t.insert("a".into(), pos_compound(a, true));
        }
        t.insert("n".into(), Value::String(self.name.clone()));
        t
    }

    pub fn is_empty(&self) -> bool {
        self.name.is_empty()
    }
}

impl ScanToolData {
    /// `getCurrentSlotId`: clamped to `0..=9`; a tool that never moved is on slot 1.
    pub fn current_slot_id(&self) -> i32 {
        match self.tag.get(NBT_CURRENT) {
            None => 1,
            Some(v) => {
                let i = match v {
                    Value::Int(i) => *i,
                    Value::Short(i) => i32::from(*i),
                    Value::Byte(i) => i32::from(*i),
                    Value::Long(i) => *i as i32,
                    _ => 0,
                };
                i.clamp(0, NUM_SLOTS - 1)
            }
        }
    }

    fn slots(&self) -> Vec<Compound> {
        match self.tag.get(NBT_SLOTS) {
            Some(Value::List(l)) => l
                .iter()
                .map(|v| match v {
                    Value::Compound(c) => c.clone(),
                    _ => HashMap::new(),
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn current_slot(&self) -> ScanSlot {
        let cur = self.current_slot_id() as usize;
        self.slots()
            .get(cur)
            .map(ScanSlot::read)
            .unwrap_or_default()
    }

    /// `setCurrentSlotData`: pads the list with empty slots up to the current one.
    pub fn set_current_slot(&mut self, slot: Option<&ScanSlot>) {
        let cur = self.current_slot_id() as usize;
        let mut slots = self.slots();
        while cur >= slots.len() {
            slots.push(HashMap::new());
        }
        slots[cur] = slot.map(ScanSlot::write).unwrap_or_default();
        self.tag.insert(
            NBT_SLOTS.into(),
            Value::List(slots.into_iter().map(Value::Compound).collect()),
        );
    }

    pub fn move_to(&mut self, slot: i32) {
        self.tag.insert(NBT_CURRENT.into(), Value::Int(slot));
    }

    pub fn next_slot(&mut self) {
        self.move_to((self.current_slot_id() + 1) % NUM_SLOTS);
    }

    pub fn prev_slot(&mut self) {
        self.move_to((self.current_slot_id() + NUM_SLOTS - 1) % NUM_SLOTS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct World {
        blocks: BTreeMap<Pos, BlockState>,
        tes: BTreeMap<Pos, Compound>,
        entities: Vec<ScanEntity>,
    }

    impl ScanWorld for World {
        fn block_state(&self, p: Pos) -> BlockState {
            self.blocks.get(&p).cloned().unwrap_or_else(BlockState::air)
        }
        fn block_entity(&self, p: Pos) -> Option<Compound> {
            self.tes.get(&p).cloned()
        }
        fn entities_in(&self, min: [f64; 3], max: [f64; 3]) -> Vec<ScanEntity> {
            self.entities
                .iter()
                .filter(|e| (0..3).all(|i| e.pos[i] >= min[i] && e.pos[i] < max[i]))
                .cloned()
                .collect()
        }
        fn is_blacklisted(&self, s: &BlockState) -> bool {
            s.name == "minecraft:bedrock"
        }
        fn mod_loaded(&self, ns: &str) -> bool {
            ns != "gone"
        }
        fn is_blueprint_provider(&self, p: Pos) -> bool {
            self.tes
                .get(&p)
                .is_some_and(|t| t.contains_key(TAG_BLUEPRINT_DATA))
        }
    }

    fn world() -> World {
        let mut w = World::default();
        let o = Pos::new(10, 64, 20);
        let at = |x, y, z| Pos::new(o.x + x, o.y + y, o.z + z);
        w.blocks
            .insert(at(0, 0, 0), BlockState::new("minecraft:stone"));
        w.blocks
            .insert(at(1, 0, 0), BlockState::new("domum_ornamentum:panel"));
        w.blocks.insert(at(2, 0, 0), BlockState::new("gone:thing"));
        w.blocks
            .insert(at(0, 1, 0), BlockState::new("minecraft:bedrock"));
        w.blocks
            .insert(at(2, 1, 1), BlockState::new("minecolonies:blockhutbuilder"));
        w.blocks
            .insert(at(0, 0, 1), BlockState::new("minecraft:dirt"));
        let mut te: Compound = HashMap::new();
        te.insert(
            "id".into(),
            Value::String("minecolonies:colonybuilding".into()),
        );
        te.insert(TAG_BLUEPRINT_DATA.into(), Value::Compound(HashMap::new()));
        w.tes.insert(at(2, 1, 1), te);
        w.entities.push(ScanEntity {
            nbt: HashMap::from([("id".into(), Value::String("minecraft:item_frame".into()))]),
            pos: [11.5, 64.5, 20.03],
            block_pos: at(1, 0, -1),
            serializable: true,
        });
        w.entities.push(ScanEntity {
            nbt: HashMap::new(),
            pos: [11.0, 64.0, 21.0],
            block_pos: at(1, 0, 1),
            serializable: false,
        });
        w
    }

    #[test]
    fn creates_blueprint() {
        let w = world();
        let (bp, up) = create_blueprint(
            &w,
            Pos::new(10, 64, 20),
            true,
            (3, 2, 2),
            Some("huts/builder1.blueprint"),
            None,
        );
        let names: Vec<&str> = bp.palette.iter().map(|s| s.name.as_str()).collect();
        // betweenClosed order: (0,0,0) stone, (1,0,0) panel, (2,0,0) unloaded mod → air, then
        // y=1: bedrock is skipped; z=1 rows: dirt, then the hut
        assert_eq!(
            names,
            [
                "minecraft:air",
                "minecraft:stone",
                "domum_ornamentum:panel",
                "minecraft:dirt",
                "minecolonies:blockhutbuilder"
            ]
        );
        assert_eq!(bp.required_mods, ["domum_ornamentum", "minecolonies"]);
        assert_eq!(bp.block_at(2, 0, 0).unwrap().name, "minecraft:air");
        assert_eq!(bp.block_at(0, 1, 0).unwrap().name, "minecraft:air");
        assert_eq!(bp.entities.len(), 1);
        let e = &bp.entities[0];
        assert_eq!(e["TileZ"], Value::Int(-1));
        match &e["Pos"] {
            Value::List(l) => assert_eq!(l[0], Value::Double(1.5)),
            other => panic!("{other:?}"),
        }
        assert_eq!(bp.primary_offset(), Pos::new(2, 1, 1));
        let up = up.unwrap();
        assert_eq!(up.pos, Pos::new(12, 65, 21));
        assert_eq!(up.schematic_name.as_deref(), Some("builder1"));
        assert_eq!(
            (up.corner1, up.corner2),
            (Pos::new(-2, -1, -1), Pos::new(0, 0, 0))
        );
        let te = &bp.tile_entities[0];
        assert_eq!(te["x"], Value::Short(2));
        match &te[TAG_BLUEPRINT_DATA] {
            Value::Compound(d) => {
                assert_eq!(d["schematicName"], Value::String("builder1".into()));
                assert!(d.contains_key("corner2"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(bp.name.as_deref(), Some("huts/builder1.blueprint"));
        // round trip through the file format keeps the anchor
        let again = Blueprint::from_bytes(&bp.to_bytes().unwrap()).unwrap();
        assert_eq!(again.primary_offset(), Pos::new(2, 1, 1));
    }

    #[test]
    fn save_structure_checks() {
        let w = world();
        let b = ScanBox {
            pos1: Pos::new(12, 65, 21),
            pos2: Pos::new(10, 64, 20),
            anchor: Some(Pos::new(10, 64, 20)),
        };
        let s = save_structure(
            &w,
            Some(""),
            &b,
            true,
            DEFAULT_BLOCK_LIMIT,
            "2026-12-04_07-00-00",
        )
        .unwrap();
        assert_eq!(s.file_name, "SCAN_2026-12-04_07-00-00.blueprint");
        assert_eq!(s.blueprint.primary_offset(), Pos::new(0, 0, 0));
        assert!(s.provider.is_none());
        assert!(!s.bad_anchor_warning);
        let s = save_structure(
            &w,
            Some("my.blueprint.old"),
            &b,
            false,
            DEFAULT_BLOCK_LIMIT,
            "x",
        )
        .unwrap();
        assert_eq!(s.file_name, "my.blueprint.old");
        let out = ScanBox {
            anchor: Some(Pos::new(0, 0, 0)),
            ..b
        };
        assert_eq!(
            save_structure(&w, Some("a"), &out, true, 10, "x").unwrap_err(),
            ScanError::AnchorOutside
        );
        assert_eq!(
            save_structure(&w, Some("a"), &b, true, 11, "x").unwrap_err(),
            ScanError::TooBig(11)
        );
        assert_eq!(
            save_structure(&w, None, &b, true, 100, "x").unwrap_err(),
            ScanError::NoName
        );
    }

    #[test]
    fn paths_and_slots() {
        let g = Path::new("/game");
        assert_eq!(
            scan_save_path(g, "Steve", "a/b.blueprint").unwrap(),
            PathBuf::from("/game/blueprints/steve/scans/a/b.blueprint")
        );
        assert!(scan_save_path(g, "Steve", "../../x.blueprint").is_none());
        assert!(scan_save_path(g, "Steve", ".").is_none());
        assert_eq!(base_name("a/b/c.d.blueprint"), "c.d");

        let mut d = ScanToolData::default();
        assert_eq!(d.current_slot_id(), 1);
        assert!(d.current_slot().is_empty());
        let slot = ScanSlot {
            name: "house".into(),
            scan_box: ScanBox {
                pos1: Pos::new(1, 2, 3),
                pos2: Pos::new(4, 5, 6),
                anchor: Some(Pos::new(2, 2, 3)),
            },
        };
        d.set_current_slot(Some(&slot));
        assert_eq!(d.current_slot(), slot);
        match &d.tag[NBT_SLOTS] {
            Value::List(l) => assert_eq!(l.len(), 2),
            other => panic!("{other:?}"),
        }
        d.prev_slot();
        d.prev_slot();
        assert_eq!(d.current_slot_id(), 9);
        d.next_slot();
        assert_eq!(d.current_slot_id(), 0);
        d.move_to(42);
        assert_eq!(d.current_slot_id(), 9);
    }
}
