//! Crafter recipes: `data/<namespace>/crafterrecipes/**.json` (`CrafterRecipeListener`),
//! `CustomRecipe` and `CustomRecipeManager`.
//!
//! Item ids are kept as strings; the platform's item registry and item tags come in through
//! [`ItemLookup`] when templates are resolved. Item NBT (`id{...}`) is kept as raw SNBT text.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::datapack::rl;

pub const RECIPE: &str = "recipe";
pub const RECIPE_MULTI_OUT: &str = "recipe-multi-out";
pub const TEMPLATE: &str = "recipe-template";
pub const REMOVE: &str = "remove";

/// `ModEquipmentTypes.none`.
pub const NO_TOOL: &str = "minecolonies:none";
pub const AIR: &str = "minecraft:air";

/// An item with optional SNBT data and a count (`ItemStack` as far as recipes need it).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemStack {
    pub id: String,
    /// Raw SNBT, e.g. `{Potion:"minecraft:water"}`.
    pub nbt: Option<String>,
    pub count: u32,
}

impl ItemStack {
    /// `ItemStackUtils.idToItemStack`: `ns:path{snbt}`; no namespace means `minecraft`.
    pub fn parse(item_data: &str) -> Self {
        let (id, nbt) = match item_data.find('{') {
            Some(i) if i > 0 => (&item_data[..i], Some(item_data[i..].to_owned())),
            _ => (item_data, None),
        };
        Self {
            id: rl(id),
            nbt,
            count: 1,
        }
    }

    pub fn empty() -> Self {
        Self {
            id: AIR.to_owned(),
            nbt: None,
            count: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.id == AIR || self.count == 0
    }
}

/// A recipe input (`ItemStorage(JsonObject)`): damage is always ignored; NBT is ignored when
/// `matchType` is `"ignore"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    pub stack: ItemStack,
    pub amount: u32,
    pub ignore_nbt: bool,
}

/// `NbtTagConstants.MATCH_NBTIGNORE`.
pub const MATCH_NBT_IGNORE: &str = "ignore";

/// `CustomRecipe`.
#[derive(Debug, Clone, PartialEq)]
pub struct CustomRecipe {
    pub id: String,
    pub crafter: String,
    pub inputs: Vec<Input>,
    /// Empty stack when the recipe has no `result` (loot table or alternate outputs only).
    pub result: ItemStack,
    pub secondary: Vec<ItemStack>,
    pub alternates: Vec<ItemStack>,
    pub intermediate: String,
    pub research_ids: BTreeSet<String>,
    pub excluded_research_ids: BTreeSet<String>,
    pub min_building_level: i32,
    pub max_building_level: i32,
    pub must_exist: bool,
    pub show_tooltip: bool,
    pub loot_table: Option<String>,
    pub tool: String,
}

/// What a colony knows about research, for [`CustomRecipe::is_valid_for_building`].
pub trait ResearchState {
    fn has_research(&self, id: &str) -> bool;
    fn has_effect(&self, id: &str) -> bool;
    fn effect_strength(&self, id: &str) -> f64;
    fn has_completed(&self, id: &str) -> bool;
}

/// The platform's item registry and item tags.
pub trait ItemLookup {
    fn item_exists(&self, id: &str) -> bool;
    /// Items in an item tag, in registry order.
    fn tag_items(&self, tag: &str) -> Vec<String>;
}

fn int(v: &Value) -> Option<i64> {
    v.as_i64()
        .or_else(|| v.as_f64().map(|f| f as i64))
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

fn ids(v: Option<&Value>) -> BTreeSet<String> {
    match v {
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(rl).collect(),
        Some(v) => v.as_str().map(rl).into_iter().collect(),
        None => BTreeSet::new(),
    }
}

fn stacks(v: Option<&Value>) -> Vec<ItemStack> {
    let mut out = Vec::new();
    for e in v.and_then(Value::as_array).into_iter().flatten() {
        if let Some(item) = e.get("item").and_then(Value::as_str) {
            let mut s = ItemStack::parse(item);
            if let Some(c) = e.get("count").and_then(int) {
                s.count = c.max(0) as u32;
            }
            out.push(s);
        }
    }
    out
}

impl CustomRecipe {
    /// `CustomRecipe.parse`.
    pub fn parse(id: &str, json: &Map<String, Value>) -> Self {
        let get = |k: &str| json.get(k);
        let mut inputs = Vec::new();
        for e in get("inputs")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(o) = e.as_object() else { continue };
            let Some(item) = o.get("item").and_then(Value::as_str) else {
                continue;
            };
            let stack = ItemStack::parse(item);
            if stack.id == AIR {
                continue;
            }
            inputs.push(Input {
                stack,
                amount: o.get("count").and_then(int).unwrap_or(1).max(0) as u32,
                ignore_nbt: o.get("matchType").and_then(Value::as_str) == Some(MATCH_NBT_IGNORE),
            });
        }
        let mut result = get("result")
            .and_then(Value::as_str)
            .map(ItemStack::parse)
            .unwrap_or_else(ItemStack::empty);
        if !result.is_empty()
            && let Some(c) = get("count").and_then(int)
        {
            result.count = c.max(0) as u32;
        }
        let bool_of = |k: &str| get(k).and_then(Value::as_bool).unwrap_or(false);
        Self {
            id: id.to_owned(),
            crafter: get("crafter")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_owned(),
            inputs,
            result,
            secondary: stacks(get("additional-output")),
            alternates: stacks(get("alternate-output")),
            intermediate: get("intermediate")
                .and_then(Value::as_str)
                .map(rl)
                .unwrap_or_else(|| AIR.to_owned()),
            research_ids: ids(get("research-id")),
            excluded_research_ids: ids(get("not-research-id")),
            min_building_level: get("min-building-level").and_then(int).unwrap_or(0) as i32,
            max_building_level: get("max-building-level").and_then(int).unwrap_or(5) as i32,
            must_exist: bool_of("must-exist"),
            show_tooltip: bool_of("show-tooltip"),
            loot_table: get("loot-table").and_then(Value::as_str).map(rl),
            tool: get("tool")
                .and_then(Value::as_str)
                .map(rl)
                .unwrap_or_else(|| NO_TOOL.to_owned()),
        }
    }

    /// Every item this recipe can produce first: the result and the alternates.
    pub fn outputs(&self) -> impl Iterator<Item = &ItemStack> {
        std::iter::once(&self.result)
            .filter(|s| !s.is_empty())
            .chain(&self.alternates)
    }

    /// `CustomRecipe.isValidForBuilding`. `precursor_present` answers the `must-exist` check
    /// (does the building already teach an equal recipe); it is only called when needed.
    ///
    /// As in Java, the exclusion applies only once *all* excluded ids are researched.
    pub fn is_valid_for_building(
        &self,
        building_level: i32,
        research: &dyn ResearchState,
        precursor_present: &dyn Fn(&CustomRecipe) -> bool,
    ) -> bool {
        if self.must_exist && !precursor_present(self) {
            return false;
        }
        let done = |id: &String| unlock_researched(id, research);
        let required = self.research_ids.iter().all(done);
        let excluded = self.excluded_research_ids.iter().all(done);
        required
            && (self.excluded_research_ids.is_empty() || !excluded)
            && building_level >= self.min_building_level
            && building_level <= self.max_building_level
    }
}

/// `CustomRecipe.isUnlockEffectResearched`.
fn unlock_researched(id: &str, r: &dyn ResearchState) -> bool {
    (r.has_effect(id) && r.effect_strength(id) > 0.0) || (r.has_research(id) && r.has_completed(id))
}

/// `ItemStackUtils.parseIdTemplate`: substitutes `[NS]`, `[PATH]` and `[PATH:from=to]` in the
/// id part (not the SNBT part). Returns the new text and whether the item exists.
pub fn parse_id_template(value: &str, base_item: &str, items: &dyn ItemLookup) -> (bool, String) {
    let (ns, path) = base_item
        .split_once(':')
        .unwrap_or(("minecraft", base_item));
    let (id, nbt) = match value.find('{') {
        Some(i) => (&value[..i], &value[i..]),
        None => (value, ""),
    };
    let id = id.replace("[NS]", ns);
    // Regex \[PATH(?::([^=]*)=([^]]*))?]
    let mut out = String::new();
    let mut rest = id.as_str();
    while let Some(i) = rest.find("[PATH") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 5..];
        if let Some(tail) = after.strip_prefix(']') {
            out.push_str(path);
            rest = tail;
            continue;
        }
        let replaced = after.strip_prefix(':').and_then(|a| {
            let eq = a.find('=')?;
            let from = &a[..eq];
            if from.contains(']') {
                return None;
            }
            let b = &a[eq + 1..];
            let end = b.find(']')?;
            Some((path.replace(from, &b[..end]), &b[end + 1..]))
        });
        match replaced {
            Some((p, tail)) => {
                out.push_str(&p);
                rest = tail;
            }
            None => {
                out.push_str("[PATH");
                rest = after;
            }
        }
    }
    out.push_str(rest);
    (items.item_exists(&rl(&out)), out + nbt)
}

/// `include`/`exclude` filter: a string or an array of strings, matched as substrings of the
/// item id.
fn filter_matches(f: Option<&Value>, id: &str, default: bool) -> bool {
    match f {
        None => default,
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).any(|s| id.contains(s)),
        Some(v) => v.as_str().is_some_and(|s| id.contains(s)),
    }
}

/// `CustomRecipe.populateTemplate`: `None` rejects the item.
fn populate_template(
    base: &Map<String, Value>,
    item: &str,
    items: &dyn ItemLookup,
) -> Option<Map<String, Value>> {
    let mut json = base.clone();
    let sub = |o: &mut Map<String, Value>, k: &str| -> bool {
        match o.get(k).and_then(Value::as_str) {
            Some(v) => {
                let (ok, s) = parse_id_template(v, item, items);
                o.insert(k.to_owned(), Value::String(s));
                ok
            }
            None => true,
        }
    };
    for list in ["inputs", "additional-output"] {
        if let Some(Value::Array(a)) = json.get_mut(list) {
            for e in a.iter_mut() {
                if let Some(o) = e.as_object_mut()
                    && !sub(o, "item")
                {
                    return None;
                }
            }
        }
    }
    if !sub(&mut json, "result") {
        return None;
    }
    if let Some(Value::Array(a)) = json.get_mut("alternate-output") {
        a.retain_mut(|e| e.as_object_mut().is_none_or(|o| sub(o, "item")));
    }
    let no_alternates = json
        .get("alternate-output")
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty);
    if !json.contains_key("result") && !json.contains_key("loot-table") && no_alternates {
        return None;
    }
    Some(json)
}

/// `CustomRecipe.parseTemplate`: one recipe per matching item of the tag, with id
/// `<template id>/<item namespace>/<item path>`.
pub fn parse_template(
    id: &str,
    json: &Map<String, Value>,
    items: &dyn ItemLookup,
) -> Result<Vec<CustomRecipe>, String> {
    let tag = json
        .get("tag")
        .and_then(Value::as_str)
        .ok_or("template without 'tag'")?;
    let base = json
        .get(RECIPE)
        .and_then(Value::as_object)
        .ok_or("template without 'recipe'")?;
    let filter = json.get("filter");
    let accept = |item: &str| match filter {
        Some(Value::Object(f)) => {
            filter_matches(f.get("include"), item, true)
                && !filter_matches(f.get("exclude"), item, false)
        }
        f => filter_matches(f, item, true),
    };
    let mut out = Vec::new();
    for item in items.tag_items(&rl(tag)) {
        if !accept(&item) {
            continue;
        }
        let (ns, path) = item.split_once(':').unwrap_or(("minecraft", &item));
        if let Some(r) = populate_template(base, &item, items) {
            out.push(CustomRecipe::parse(&format!("{id}/{ns}/{path}"), &r));
        }
    }
    Ok(out)
}

/// `CustomRecipeManager`, without the loot-table analysis (that needs the platform's loot
/// tables) and the network sync.
#[derive(Debug, Default, Clone)]
pub struct CustomRecipeManager {
    /// Crafter → recipe id → recipe.
    pub recipes: BTreeMap<String, BTreeMap<String, CustomRecipe>>,
    removed: Vec<String>,
    templates: BTreeMap<String, Map<String, Value>>,
    pub errors: Vec<(String, String)>,
}

impl CustomRecipeManager {
    /// `CrafterRecipeListener.apply`: files in id order. Templates wait for
    /// [`Self::resolve_templates`]; removals apply on first query.
    pub fn from_json(files: &BTreeMap<String, Value>) -> Self {
        let mut m = Self::default();
        for (id, v) in files {
            let Some(o) = v.as_object() else {
                m.errors.push((id.clone(), "not a JSON object".to_owned()));
                continue;
            };
            match o.get("type").and_then(Value::as_str).unwrap_or("") {
                RECIPE | RECIPE_MULTI_OUT => m.add(CustomRecipe::parse(id, o)),
                TEMPLATE => {
                    m.templates.insert(id.clone(), o.clone());
                }
                REMOVE => m.remove(&rl(o
                    .get("recipe-id-to-remove")
                    .and_then(Value::as_str)
                    .unwrap_or(""))),
                _ => {}
            }
        }
        m
    }

    pub fn add(&mut self, recipe: CustomRecipe) {
        self.recipes
            .entry(recipe.crafter.clone())
            .or_default()
            .insert(recipe.id.clone(), recipe);
    }

    pub fn remove(&mut self, id: &str) {
        if !self.removed.iter().any(|r| r == id) {
            self.removed.push(id.to_owned());
        }
    }

    /// `removeRecipes`: as in Java, a removal applies to the first crafter (here: in name
    /// order) that has the id.
    fn apply_removals(&mut self) {
        for id in std::mem::take(&mut self.removed) {
            if let Some(map) = self.recipes.values_mut().find(|m| m.contains_key(&id)) {
                map.remove(&id);
            }
        }
    }

    /// `resolveTemplates`, once item tags are known.
    pub fn resolve_templates(&mut self, items: &dyn ItemLookup) {
        for (id, json) in std::mem::take(&mut self.templates) {
            match parse_template(&id, &json, items) {
                Ok(rs) => rs.into_iter().for_each(|r| self.add(r)),
                Err(e) => self.errors.push((id, e)),
            }
        }
    }

    pub fn pending_templates(&self) -> impl Iterator<Item = &str> {
        self.templates.keys().map(String::as_str)
    }

    /// `getRecipes(crafter)`.
    pub fn recipes_for(&mut self, crafter: &str) -> Vec<&CustomRecipe> {
        self.apply_removals();
        self.recipes
            .get(crafter)
            .map(|m| m.values().collect())
            .unwrap_or_default()
    }

    /// `getRecipeByOutput(Item)`: recipes whose result or an alternate is this item.
    pub fn by_output(&mut self, item: &str) -> Vec<&CustomRecipe> {
        self.apply_removals();
        self.recipes
            .values()
            .flat_map(BTreeMap::values)
            .filter(|r| r.outputs().any(|s| s.id == item))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.recipes.values().map(BTreeMap::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct Items;
    impl ItemLookup for Items {
        fn item_exists(&self, id: &str) -> bool {
            [
                "minecraft:oak_log",
                "minecraft:stripped_oak_log",
                "minecraft:oak_wood",
                "minecraft:stripped_oak_wood",
                "minecraft:crimson_stem",
            ]
            .contains(&id)
        }
        fn tag_items(&self, _: &str) -> Vec<String> {
            [
                "minecraft:oak_log",
                "minecraft:stripped_oak_log",
                "minecraft:crimson_stem",
            ]
            .map(String::from)
            .to_vec()
        }
    }

    #[test]
    fn item_ids() {
        let s = ItemStack::parse("minecraft:potion{Potion:\"minecraft:water\"}");
        assert_eq!(s.id, "minecraft:potion");
        assert_eq!(s.nbt.as_deref(), Some("{Potion:\"minecraft:water\"}"));
        assert_eq!(ItemStack::parse("stick").id, "minecraft:stick");
    }

    #[test]
    fn templates() {
        assert_eq!(
            parse_id_template(
                "[NS]:stripped_[PATH:_log=_wood]{a:1}",
                "minecraft:oak_log",
                &Items
            ),
            (true, "minecraft:stripped_oak_wood{a:1}".to_owned())
        );
        assert!(!parse_id_template("[NS]:[PATH:_log=_x]", "minecraft:oak_log", &Items).0);
        let t = json!({"type": "recipe-template", "tag": "minecraft:logs",
            "filter": {"include": ["_log"], "exclude": ["stripped_"]},
            "recipe": {"crafter": "lumberjack_custom", "inputs": [{"item": "[NS]:[PATH]"}],
                "alternate-output": [{"item": "[NS]:stripped_[PATH]"}, {"item": "[NS]:[PATH:_log=_hyphae]"}]}});
        let rs = parse_template(
            "minecolonies:lumberjack/strip",
            t.as_object().unwrap(),
            &Items,
        )
        .unwrap();
        assert_eq!(rs.len(), 1);
        assert_eq!(rs[0].id, "minecolonies:lumberjack/strip/minecraft/oak_log");
        assert_eq!(rs[0].inputs[0].stack.id, "minecraft:oak_log");
        // The missing alternate is dropped, the existing one kept.
        assert_eq!(rs[0].alternates.len(), 1);
        assert_eq!(rs[0].alternates[0].id, "minecraft:stripped_oak_log");
    }

    struct Done(&'static [&'static str]);
    impl ResearchState for Done {
        fn has_research(&self, _: &str) -> bool {
            true
        }
        fn has_effect(&self, _: &str) -> bool {
            false
        }
        fn effect_strength(&self, _: &str) -> f64 {
            0.0
        }
        fn has_completed(&self, id: &str) -> bool {
            self.0.contains(&id)
        }
    }

    #[test]
    fn validity() {
        let r = CustomRecipe::parse(
            "x:y",
            json!({"crafter": "baker", "inputs": [{"item": "wheat", "count": 3}], "result": "bread", "count": 2,
                "research-id": "a:r", "not-research-id": ["a:n1", "a:n2"], "min-building-level": 2})
            .as_object()
            .unwrap(),
        );
        assert_eq!(r.result.count, 2);
        assert_eq!(r.inputs[0].amount, 3);
        let yes = |_: &CustomRecipe| true;
        assert!(!r.is_valid_for_building(3, &Done(&[]), &yes));
        assert!(r.is_valid_for_building(3, &Done(&["a:r"]), &yes));
        assert!(!r.is_valid_for_building(1, &Done(&["a:r"]), &yes));
        // Excluded only when every excluded id is done.
        assert!(r.is_valid_for_building(3, &Done(&["a:r", "a:n1"]), &yes));
        assert!(!r.is_valid_for_building(3, &Done(&["a:r", "a:n1", "a:n2"]), &yes));
    }

    #[test]
    fn removal() {
        let mut files = BTreeMap::new();
        files.insert(
            "m:a".to_owned(),
            json!({"type": "recipe", "crafter": "c", "result": "stone"}),
        );
        files.insert(
            "m:b".to_owned(),
            json!({"type": "remove", "recipe-id-to-remove": "m:a"}),
        );
        let mut m = CustomRecipeManager::from_json(&files);
        assert!(m.recipes_for("c").is_empty());
    }
}
