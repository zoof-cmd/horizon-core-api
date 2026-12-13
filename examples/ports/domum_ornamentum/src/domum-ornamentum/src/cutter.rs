//! The architect's cutter: `ArchitectsCutterRecipe` (+ serializer) and the menu logic of
//! `ArchitectsCutterContainer`.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use fastnbt::Value;
use serde_json::Value as Json;

use crate::blocks::{Block, FramedLightType, Kind, TimberFrameType};
use crate::texture::TEXTURE_DATA;
use crate::{Error, MOD_ID, MaterialTextureData, Registry, all_blocks, block, max_component_count};

pub const AIR: &str = "minecraft:air";
pub const RECIPE_TYPE: &str = "domum_ornamentum:architects_cutter";

pub type Compound = HashMap<String, Value>;

/// An item stack: item id, count and optional tag.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemStack {
    pub item: String,
    pub count: i32,
    pub tag: Option<Compound>,
}

impl ItemStack {
    pub fn new(item: &str, count: i32) -> Self {
        Self {
            item: item.to_owned(),
            count,
            tag: None,
        }
    }

    pub fn empty() -> Self {
        Self::new(AIR, 0)
    }

    pub fn is_empty(&self) -> bool {
        self.item == AIR || self.count <= 0
    }

    /// `getItem`: air for an empty stack.
    pub fn item(&self) -> &str {
        if self.is_empty() { AIR } else { &self.item }
    }

    pub fn tag_mut(&mut self) -> &mut Compound {
        self.tag.get_or_insert_with(HashMap::new)
    }

    /// The `textureData` on the item, if any.
    pub fn texture_data(&self, is_block: &dyn Fn(&str) -> bool) -> Option<MaterialTextureData> {
        match self.tag.as_ref()?.get(TEXTURE_DATA)? {
            Value::Compound(c) => MaterialTextureData::from_nbt(c, is_block).ok(),
            _ => None,
        }
    }
}

/// `BlockUtils.getMaterializedItemStack`: the item a textured block entity drops or is picked
/// as: one of the block with the entity's `textureData`.
pub fn materialized_item(block_id: &str, data: &MaterialTextureData) -> ItemStack {
    let mut s = ItemStack::new(block_id, 1);
    s.tag_mut()
        .insert(TEXTURE_DATA.into(), Value::Compound(data.to_nbt()));
    s
}

#[derive(Debug, Clone, PartialEq)]
pub struct CutterRecipe {
    pub id: String,
    /// The block made.
    pub block: String,
    /// `-1` when the file has none.
    pub count: i32,
    /// Extra item tag, e.g. `{type:"FULL"}`.
    pub additional_tag: Compound,
}

impl CutterRecipe {
    /// `ArchitectsCutterRecipeSerializer.fromJson`. With both `nbt` and `block` the block is
    /// read from the file; otherwise (or when the NBT doesn't parse, which Java only logs) the
    /// block is the recipe id itself and the count is still read.
    pub fn from_json(id: &str, json: &Json) -> Result<Self, Error> {
        let count = match json.get("count") {
            Some(c) => json_int(c)?,
            None => -1,
        };
        if let (Some(nbt), Some(b)) = (json.get("nbt"), json.get("block")) {
            let parsed = match nbt {
                Json::Object(_) => {
                    let text = serde_json::to_string_pretty(nbt)
                        .map_err(|e| Error::Json(e.to_string()))?;
                    crate::snbt::parse_compound(&text)
                }
                Json::String(s) => crate::snbt::parse_compound(s),
                other => return Err(Error::Json(format!("{id}: nbt is {other}"))),
            };
            let block = b
                .as_str()
                .ok_or_else(|| Error::Json(format!("{id}: block isn't a string")))?;
            if let Ok(tag) = parsed {
                return Ok(Self {
                    id: id.to_owned(),
                    block: crate::parse_rl(block)?,
                    count,
                    additional_tag: tag,
                });
            }
        }
        Ok(Self {
            id: id.to_owned(),
            block: id.to_owned(),
            count,
            additional_tag: HashMap::new(),
        })
    }

    fn textured_block(&self) -> Option<&'static crate::Block> {
        block(&self.block).filter(|b| b.is_textured())
    }

    /// `matches`: every component needs a block item from its tag in its slot. An empty slot
    /// fails even for an optional component (air isn't a block item).
    pub fn matches(&self, inputs: &[ItemStack], reg: &dyn Registry) -> bool {
        let Some(b) = self.textured_block() else {
            return false;
        };
        b.components.iter().enumerate().all(|(i, c)| {
            let item = inputs.get(i).map_or(AIR, ItemStack::item);
            reg.block_of_item(item)
                .is_some_and(|blk| reg.has_tag(&blk, &c.valid_skins))
        })
    }

    /// `assemble`: the block with `textureData` from the inputs (empty optional slots skipped)
    /// and the additional tag; the count is `max(components, count)`.
    pub fn assemble(&self, inputs: &[ItemStack], reg: &dyn Registry) -> ItemStack {
        let Some(b) = self.textured_block() else {
            return ItemStack::empty();
        };
        let mut data = BTreeMap::new();
        for (i, c) in b.components.iter().enumerate() {
            let stack = inputs.get(i).cloned().unwrap_or_else(ItemStack::empty);
            if stack.is_empty() && c.optional {
                continue;
            }
            let Some(blk) = reg.block_of_item(stack.item()) else {
                return ItemStack::empty();
            };
            if !reg.has_tag(&blk, &c.valid_skins) {
                return ItemStack::empty();
            }
            data.insert(c.id.clone(), blk);
        }
        let mut result = materialized_item(&self.block, &MaterialTextureData(data));
        result.count = (b.components.len() as i32).max(self.count);
        for (k, v) in &self.additional_tag {
            result.tag_mut().insert(k.clone(), v.clone());
        }
        result
    }

    /// `getResultItem`: one of the block with the additional tag (no tag when that's empty).
    pub fn result_item(&self) -> ItemStack {
        if self.textured_block().is_none() {
            return ItemStack::empty();
        }
        let mut s = ItemStack::new(&self.block, 1);
        for (k, v) in &self.additional_tag {
            s.tag_mut().insert(k.clone(), v.clone());
        }
        s
    }
}

fn json_int(v: &Json) -> Result<i32, Error> {
    // Gson's getAsInt: numbers (truncated) and numeric strings.
    match v {
        Json::Number(n) => n
            .as_i64()
            .map(|i| i as i32)
            .or_else(|| n.as_f64().map(|f| f as i32))
            .ok_or_else(|| Error::Json(format!("bad count {v}"))),
        Json::String(s) => s
            .trim()
            .parse()
            .map_err(|_| Error::Json(format!("bad count {v}"))),
        _ => Err(Error::Json(format!("bad count {v}"))),
    }
}

/// Loads every recipe of type `domum_ornamentum:architects_cutter` under a `data` directory
/// (`<ns>/recipes/**.json`, or `recipe` in newer packs), keyed `ns:path`.
pub fn load_recipes(data: &Path) -> (Vec<CutterRecipe>, Vec<(String, Error)>) {
    let mut out = Vec::new();
    let mut failed = Vec::new();
    let Ok(namespaces) = std::fs::read_dir(data) else {
        return (out, failed);
    };
    let mut namespaces: Vec<_> = namespaces.flatten().collect();
    namespaces.sort_by_key(|e| e.file_name());
    for ns in namespaces {
        let name = ns.file_name().to_string_lossy().into_owned();
        for sub in ["recipes", "recipe"] {
            let root = ns.path().join(sub);
            for e in walkdir::WalkDir::new(&root)
                .sort_by_file_name()
                .into_iter()
                .flatten()
            {
                let p = e.path();
                if !e.file_type().is_file() || p.extension().is_none_or(|x| x != "json") {
                    continue;
                }
                let rel = p.strip_prefix(&root).unwrap_or(p).with_extension("");
                let id = format!("{name}:{}", rel.to_string_lossy().replace('\\', "/"));
                let json = match std::fs::read_to_string(p)
                    .map_err(|e| Error::Io(e.to_string()))
                    .and_then(|s| {
                        serde_json::from_str::<Json>(&s).map_err(|e| Error::Json(e.to_string()))
                    }) {
                    Ok(j) => j,
                    Err(e) => {
                        failed.push((id, e));
                        continue;
                    }
                };
                if json.get("type").and_then(Json::as_str) != Some(RECIPE_TYPE) {
                    continue;
                }
                match CutterRecipe::from_json(&id, &json) {
                    Ok(r) => out.push(r),
                    Err(e) => failed.push((id, e)),
                }
            }
        }
    }
    (out, failed)
}

/// The cutter's item groups in display order (`ModBlocks.getOrComputeItemGroups`, a
/// `LinkedHashMap`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemGroups(Vec<(String, Vec<ItemStack>)>);

impl ItemGroups {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.0.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &Vec<ItemStack>> {
        self.0.iter().map(|(_, v)| v)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &Vec<ItemStack>)> {
        self.0.iter().map(|(k, v)| (k, v))
    }

    pub fn get(&self, group: &str) -> Option<&Vec<ItemStack>> {
        self.0.iter().find(|(k, _)| k == group).map(|(_, v)| v)
    }

    /// The group at display position `i`.
    pub fn nth(&self, i: usize) -> Option<(&String, &Vec<ItemStack>)> {
        self.0.get(i).map(|(k, v)| (k, v))
    }
}

/// `SortedBlocks.groupSortingIndex`.
fn group_sort_index(group: &str) -> i32 {
    let path = group.split_once(':').map_or(group, |(_, p)| p);
    match path {
        "avanilla" => 1,
        "btimberframe" => 2,
        "cshingle" => 3,
        "etrapdoor" => 4,
        "ddoor" => 5,
        "fpanel" => 6,
        "hpaperwall" => 7,
        "ilight" => 8,
        "gpillar" => 9,
        "kpost" => 10,
        "jbrick" => 11,
        // Java unboxes a missing index and throws; every DO group has one.
        _ => i32::MAX,
    }
}

/// `SortedBlocks.getSortIndex`: "most commonly used first" within a group; blocks without an
/// index (paper walls) sort last, in registry order.
fn item_sort_index(b: &Block, ty: Option<&str>) -> f64 {
    use FramedLightType as L;
    use TimberFrameType as T;
    let ty = ty.unwrap_or_default();
    let name = b.id.split_once(':').map_or(b.id.as_str(), |(_, p)| p);
    match b.kind {
        Kind::TimberFrame(t) => match t {
            T::Framed => 1.0,
            T::DoubleCrossed => 2.0,
            T::Plain => 3.0,
            T::SideFramed => 4.0,
            T::UpGated => 5.0,
            T::DownGated => 6.0,
            T::OneCrossedLr => 7.0,
            T::OneCrossedRl => 8.0,
            T::HorizontalPlain => 9.0,
            T::SideFramedHorizontal => 10.0,
        },
        Kind::DynamicTimberFrame => 3.1,
        Kind::Stair => 11.0,
        Kind::Slab => 12.0,
        Kind::Fence => 13.0,
        Kind::FenceGate => 14.0,
        Kind::Wall => 15.0,
        Kind::Shingle => match name {
            "shingle" => 16.0,
            "shingle_flat" => 17.0,
            "shingle_flat_lower" => 18.0,
            "shingle_steep" => 19.0,
            "shingle_steep_lower" => 20.0,
            _ => f64::MAX,
        },
        Kind::ShingleSlab => 21.0,
        Kind::FancyDoor => match ty {
            "FULL" => 22.0,
            "CREEPER" => 27.0,
            _ => f64::MAX,
        },
        Kind::Door => match ty {
            "VERTICALLY_STRIPED" => 23.0,
            "WAFFLE" => 24.0,
            "PORT_MANTEAU" => 25.0,
            "FULL" => 26.0,
            _ => f64::MAX,
        },
        Kind::Trapdoor => match ty {
            "WAFFLE" => 27.0,
            "HORIZONTALLY_SQUIGGLY_STRIPED" => 28.0,
            "VERTICALLY_STRIPED" => 30.0,
            "HORIZONTALLY_STRIPED" => 31.0,
            "PORT_MANTEAU" => 32.0,
            "VERTICAL_BARS" => 33.0,
            "HORIZONTAL_BARS" => 34.0,
            "VERTICALLY_SQUIGGLY_STRIPED" => 35.0,
            "FULL" => 36.0,
            "SLOT" => 38.0,
            "PORTHOLE" => 39.0,
            "MOULDING" => 40.0,
            "COFFER" => 41.0,
            "BOSS" => 42.0,
            "ROUNDEL" => 43.0,
            _ => f64::MAX,
        },
        Kind::FancyTrapdoor => match ty {
            "FULL" => 29.0,
            "CREEPER" => 37.0,
            _ => f64::MAX,
        },
        Kind::Panel => match ty {
            "FULL" => 44.0,
            "WAFFLE" => 45.0,
            "VERTICALLY_STRIPED" => 46.0,
            "HORIZONTALLY_STRIPED" => 47.0,
            "PORT_MANTEAU" => 48.0,
            "MOULDING" => 49.0,
            "COFFER" => 50.0,
            "VERTICAL_BARS" => 51.0,
            "HORIZONTAL_BARS" => 52.0,
            "VERTICALLY_SQUIGGLY_STRIPED" => 53.0,
            "HORIZONTALLY_SQUIGGLY_STRIPED" => 54.0,
            "SLOT" => 55.0,
            "PORTHOLE" => 56.0,
            "ROUNDEL" => 57.0,
            "BOSS" => 58.0,
            _ => f64::MAX,
        },
        Kind::Pillar => match name {
            "squarepillar" => 59.0,
            "blockypillar" => 60.0,
            "blockpillar" => 61.0,
            _ => f64::MAX,
        },
        Kind::FramedLight(t) => match t {
            L::Center => 62.0,
            L::Lantern => 63.0,
            L::Framed => 64.0,
            L::Vertical => 65.0,
            L::Crossed => 66.0,
            L::Horizontal => 67.0,
            L::Four => 68.0,
        },
        Kind::AllBrick => match name {
            "light_brick" => 69.0,
            _ => 71.0,
        },
        Kind::AllBrickStair => match name {
            "light_brick_stair" => 70.0,
            _ => 72.0,
        },
        Kind::Post => match ty {
            "PLAIN" => 73.0,
            "DOUBLE" => 74.0,
            "QUAD" => 75.0,
            "HEAVY" => 76.0,
            "TURNED" => 77.0,
            "PINCHED" => 78.0,
            _ => f64::MAX,
        },
        _ => f64::MAX,
    }
}

/// `ModBlocks.getOrComputeItemGroups`: cutter tab → variants, each a stack of the block with
/// its `type` (if any) and every component at its default material. Variants are stably
/// sorted by `SortedBlocks.sortItems` and the tabs by `sortGroups`.
pub fn item_groups() -> ItemGroups {
    let mut groups: Vec<(String, Vec<(f64, ItemStack)>)> = Vec::new();
    for b in all_blocks() {
        let Some(g) = b.group() else { continue };
        let pos = match groups.iter().position(|(k, _)| *k == g) {
            Some(p) => p,
            None => {
                groups.push((g, Vec::new()));
                groups.len() - 1
            }
        };
        for t in b.variant_types() {
            let mut s = materialized_item(&b.id, &MaterialTextureData::defaults(b));
            if let Some(t) = t {
                s.tag_mut().insert("type".into(), Value::String(t.into()));
            }
            groups[pos].1.push((item_sort_index(b, t), s));
        }
    }
    groups.sort_by_key(|(g, _)| group_sort_index(g));
    ItemGroups(
        groups
            .into_iter()
            .map(|(g, mut list)| {
                list.sort_by(|a, b| a.0.total_cmp(&b.0));
                (g, list.into_iter().map(|(_, s)| s).collect())
            })
            .collect(),
    )
}

/// `doesItemStackContainsMaterialForSlot`: can `stack` go into input `slot`? Without a variant:
/// if any textured block accepts it there; with one: if that variant's block does.
pub fn may_place(
    slot: usize,
    stack: &ItemStack,
    variant: Option<&ItemStack>,
    reg: &dyn Registry,
) -> bool {
    if stack.is_empty() {
        return true;
    }
    let Some(blk) = reg.block_of_item(stack.item()) else {
        return false;
    };
    if slot >= max_component_count() {
        return false;
    }
    match variant {
        None => all_blocks()
            .iter()
            .filter_map(|b| b.components.get(slot))
            .any(|c| reg.has_tag(&blk, &c.valid_skins)),
        Some(v) => match reg
            .block_of_item(v.item())
            .and_then(|b| block(&b))
            .and_then(|b| b.components.get(slot))
        {
            Some(c) => reg.has_tag(&blk, &c.valid_skins),
            None => false,
        },
    }
}

/// `ArchitectsCutterContainer` without slots on screen: inputs, the recipes they allow, the
/// selected group and variant, and the output.
#[derive(Debug, Clone)]
pub struct CutterMenu {
    pub inputs: Vec<ItemStack>,
    /// `inputItemStacks`: what the inputs held when recipes were last computed.
    seen: Vec<String>,
    /// Matching recipes, sorted by block then id.
    pub recipes: Vec<CutterRecipe>,
    pub output: ItemStack,
    pub group: Option<String>,
    pub variant: Option<ItemStack>,
    /// `setRecipeUsed`.
    pub recipe_used: Option<String>,
    groups: ItemGroups,
}

impl Default for CutterMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl CutterMenu {
    pub fn new() -> Self {
        let n = max_component_count();
        Self {
            inputs: vec![ItemStack::empty(); n],
            seen: vec![AIR.to_owned(); n],
            recipes: Vec::new(),
            output: ItemStack::empty(),
            group: None,
            variant: None,
            recipe_used: None,
            groups: item_groups(),
        }
    }

    pub fn groups(&self) -> &ItemGroups {
        &self.groups
    }

    /// Puts a stack into an input slot (no `may_place` check; the slot does that) and reacts
    /// as `setChanged` → `slotsChanged` does.
    pub fn set_input(
        &mut self,
        slot: usize,
        stack: ItemStack,
        all: &[CutterRecipe],
        reg: &dyn Registry,
    ) {
        self.inputs[slot] = stack;
        self.slots_changed(all, reg);
    }

    /// `slotsChanged`: recomputes recipes only when an input's item changed (counts don't
    /// count).
    pub fn slots_changed(&mut self, all: &[CutterRecipe], reg: &dyn Registry) {
        let changed = self
            .inputs
            .iter()
            .zip(&self.seen)
            .any(|(s, seen)| s.item() != seen);
        if !changed {
            return;
        }
        self.seen = self.inputs.iter().map(|s| s.item().to_owned()).collect();
        self.recipes.clear();
        self.output = ItemStack::empty();
        if !self.inputs.iter().all(ItemStack::is_empty) {
            self.recipes = all
                .iter()
                .filter(|r| r.matches(&self.inputs, reg))
                .cloned()
                .collect();
            self.recipes
                .sort_by(|a, b| a.block.cmp(&b.block).then_with(|| a.id.cmp(&b.id)));
        }
        self.update_result(reg);
    }

    /// `updateRecipeResultSlot`, quirks included: the output is cleared, then a recipe with a
    /// tag fills it when any tag entry equals the variant's, but the loop goes on, so a later
    /// recipe can replace it; one without a tag ends it.
    fn update_result(&mut self, reg: &dyn Registry) {
        self.output = ItemStack::empty();
        let Some(variant) = self
            .variant
            .clone()
            .filter(|v| !self.recipes.is_empty() && reg.block_of_item(v.item()).is_some())
        else {
            self.output = ItemStack::empty();
            return;
        };
        for r in &self.recipes {
            let result = r.result_item();
            if result.item() != variant.item() {
                continue;
            }
            if let Some(tag) = &result.tag {
                let hit = tag
                    .iter()
                    .any(|(k, v)| variant.tag.as_ref().and_then(|t| t.get(k)) == Some(v));
                if hit {
                    self.recipe_used = Some(r.id.clone());
                    self.output = r.assemble(&self.inputs, reg);
                }
                continue;
            }
            self.recipe_used = Some(r.id.clone());
            self.output = r.assemble(&self.inputs, reg);
            break;
        }
    }

    /// `clickMenuButton`: ids below the group count pick a group and its first variant, the
    /// rest a variant of the current group; with no group picked yet the last group is taken.
    pub fn click_button(&mut self, id: usize, reg: &dyn Registry) -> Result<(), Error> {
        if let Some((g, list)) = self.groups.nth(id) {
            self.group = Some(g.clone());
            self.output = ItemStack::empty();
            // Java's `get(0)` throws on an empty group; DO has none.
            self.variant = Some(list.first().ok_or(Error::NoGroup)?.clone());
            self.update_result(reg);
            return Ok(());
        }
        if self.group.is_none() {
            self.group = self.groups.keys().last().cloned();
        }
        let dif = id - self.groups.len();
        let group = self.group.as_ref().ok_or(Error::NoGroup)?;
        let list = self.groups.get(group).ok_or(Error::NoGroup)?;
        if let Some(v) = list.get(dif) {
            self.variant = Some(v.clone());
            self.update_result(reg);
        }
        Ok(())
    }

    /// The output slot's `onTake`: one of each required input is used up (not in creative),
    /// each use updating the menu as `setChanged` does, then the output is recomputed.
    /// Returns the stack taken.
    pub fn take_output(
        &mut self,
        creative: bool,
        all: &[CutterRecipe],
        reg: &dyn Registry,
    ) -> ItemStack {
        let taken = std::mem::replace(&mut self.output, ItemStack::empty());
        self.output = taken.clone();
        let required = match reg.block_of_item(taken.item()).and_then(|b| block(&b)) {
            Some(b) if b.is_textured() => b.components.len(),
            _ => 1,
        };
        for i in 0..self.inputs.len() {
            if i < required && !self.inputs[i].is_empty() && !creative {
                self.inputs[i].count -= 1;
                if self.inputs[i].count <= 0 {
                    self.inputs[i] = ItemStack::empty();
                }
                self.slots_changed(all, reg);
            }
        }
        self.update_result(reg);
        taken
    }
}

/// Group names as the cutter shows them: `cuttergroup.domum_ornamentum.<path>`.
pub fn group_translation_key(group: &str) -> String {
    let path = group.split_once(':').map_or(group, |(_, p)| p);
    format!("cuttergroup.{MOD_ID}.{path}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SimpleRegistry, TagFiles};
    use serde_json::json;

    fn reg() -> SimpleRegistry {
        let mut f = TagFiles::default();
        f.add_json(
            "domum_ornamentum:trapdoors_materials",
            &json!({"values": ["oak_planks", "spruce_planks"]}),
        )
        .unwrap();
        f.add_json(
            "domum_ornamentum:fancy_doors_materials",
            &json!({"values": ["oak_planks", "acacia_planks"]}),
        )
        .unwrap();
        SimpleRegistry {
            tags: f.resolve(&|_| true).0,
        }
    }

    fn recipes() -> Vec<CutterRecipe> {
        vec![
            CutterRecipe::from_json(
                "domum_ornamentum:panel_full",
                &json!({"type": RECIPE_TYPE, "block": "domum_ornamentum:panel", "count": 4, "nbt": "{type:\"FULL\"}"}),
            )
            .unwrap(),
            CutterRecipe::from_json(
                "domum_ornamentum:panel_boss",
                &json!({"type": RECIPE_TYPE, "block": "domum_ornamentum:panel", "count": 4, "nbt": {"type": "BOSS"}}),
            )
            .unwrap(),
            CutterRecipe::from_json(
                "domum_ornamentum:fancy_door_full",
                &json!({"type": RECIPE_TYPE, "block": "domum_ornamentum:fancy_door", "count": 1, "nbt": "{type:\"FULL\"}"}),
            )
            .unwrap(),
        ]
    }

    #[test]
    fn recipe_parsing() {
        let r = CutterRecipe::from_json(
            "domum_ornamentum:plain",
            &json!({"type": RECIPE_TYPE, "count": 2}),
        )
        .unwrap();
        assert_eq!(r.block, "domum_ornamentum:plain");
        assert_eq!(r.count, 2);
        // bad NBT: block falls back to the id
        let r = CutterRecipe::from_json(
            "domum_ornamentum:x",
            &json!({"type": RECIPE_TYPE, "block": "domum_ornamentum:panel", "nbt": "{"}),
        )
        .unwrap();
        assert_eq!((r.block.as_str(), r.count), ("domum_ornamentum:x", -1));
        assert_eq!(
            group_translation_key("domum_ornamentum:fpanel"),
            "cuttergroup.domum_ornamentum.fpanel"
        );
    }

    #[test]
    fn assemble_and_match() {
        let reg = reg();
        let rs = recipes();
        let spruce = ItemStack::new("minecraft:spruce_planks", 3);
        assert!(rs[0].matches(std::slice::from_ref(&spruce), &reg));
        assert!(!rs[0].matches(&[ItemStack::new("minecraft:stone", 1)], &reg));
        let out = rs[0].assemble(std::slice::from_ref(&spruce), &reg);
        assert_eq!(out.count, 4);
        assert_eq!(
            out.tag.as_ref().unwrap()["type"],
            Value::String("FULL".into())
        );
        let td = out.texture_data(&|_| true).unwrap();
        assert_eq!(
            td.0["minecraft:block/oak_planks"],
            "minecraft:spruce_planks"
        );
        // the fancy door's optional slot: assemble skips it, matches still wants it
        let oak = ItemStack::new("minecraft:oak_planks", 1);
        let one = [oak.clone(), ItemStack::empty()];
        assert!(!rs[2].matches(&one, &reg));
        let door = rs[2].assemble(&one, &reg);
        assert_eq!(door.count, 2);
        assert_eq!(door.texture_data(&|_| true).unwrap().0.len(), 1);
        assert!(rs[2].matches(&[oak, ItemStack::new("minecraft:acacia_planks", 1)], &reg));
        assert!(rs[0].result_item().tag.is_some());
    }

    #[test]
    fn menu_flow() {
        let reg = reg();
        let all = recipes();
        let mut m = CutterMenu::new();
        assert_eq!(m.inputs.len(), 2);
        assert_eq!(m.groups().len(), 11);
        let keys: Vec<_> = m.groups().keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            [
                "domum_ornamentum:avanilla",
                "domum_ornamentum:btimberframe",
                "domum_ornamentum:cshingle",
                "domum_ornamentum:etrapdoor",
                "domum_ornamentum:ddoor",
                "domum_ornamentum:fpanel",
                "domum_ornamentum:hpaperwall",
                "domum_ornamentum:ilight",
                "domum_ornamentum:gpillar",
                "domum_ornamentum:kpost",
                "domum_ornamentum:jbrick",
            ]
        );
        // a variant click before any group click falls back to the last group
        m.click_button(20, &reg).unwrap();
        assert_eq!(m.group.as_deref(), Some("domum_ornamentum:jbrick"));
        assert!(m.variant.is_none());
        let fpanel = m
            .groups()
            .keys()
            .position(|g| g == "domum_ornamentum:fpanel")
            .unwrap();
        m.click_button(fpanel, &reg).unwrap();
        // picking a group picks its first variant: FULL panels sort first, BOSS last
        let ty = |m: &CutterMenu| m.variant.as_ref().unwrap().tag.as_ref().unwrap()["type"].clone();
        assert_eq!(ty(&m), Value::String("FULL".into()));
        m.click_button(11 + 14, &reg).unwrap();
        assert_eq!(ty(&m), Value::String("BOSS".into()));
        assert!(m.output.is_empty());
        assert!(may_place(
            0,
            &ItemStack::new("minecraft:spruce_planks", 1),
            m.variant.as_ref(),
            &reg
        ));
        assert!(!may_place(
            1,
            &ItemStack::new("minecraft:spruce_planks", 1),
            m.variant.as_ref(),
            &reg
        ));
        m.set_input(0, ItemStack::new("minecraft:spruce_planks", 2), &all, &reg);
        assert_eq!(
            m.recipes.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            ["domum_ornamentum:panel_boss", "domum_ornamentum:panel_full"]
        );
        assert_eq!(
            m.output.tag.as_ref().unwrap()["type"],
            Value::String("BOSS".into())
        );
        assert_eq!(
            m.recipe_used.as_deref(),
            Some("domum_ornamentum:panel_boss")
        );
        let got = m.take_output(false, &all, &reg);
        assert_eq!(got.count, 4);
        assert_eq!(m.inputs[0].count, 1);
        assert!(!m.output.is_empty());
        m.take_output(false, &all, &reg);
        assert!(m.inputs[0].is_empty());
        assert!(m.output.is_empty() && m.recipes.is_empty());
        // creative keeps the inputs
        m.set_input(0, ItemStack::new("minecraft:oak_planks", 1), &all, &reg);
        m.take_output(true, &all, &reg);
        assert_eq!(m.inputs[0].count, 1);
    }
}
