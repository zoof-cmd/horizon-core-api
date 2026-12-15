//! The global research tree, loaded from datapack JSON (`researches/` folders).
//! Port of `ResearchListener`, `GlobalResearch`, `GlobalResearchBranch`, `ResearchEffectCategory`,
//! the research costs and the research requirements.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use serde_json::{Map, Value};

/// `ResearchConstants.BASE_RESEARCH_TIME`: 60 * 60 / 25 / 2 colony ticks.
pub const BASE_RESEARCH_TIME: u32 = 60 * 60 / 25 / 2;
/// `ResearchConstants.MAX_DEPTH`.
pub const MAX_DEPTH: u32 = 6;
/// Seconds per colony research tick (the university ticks every 25 seconds).
pub const SECONDS_PER_PROGRESS: f64 = 25.0;

/// Parses a `ResourceLocation`: no namespace means `minecraft`.
pub fn resource_location(s: &str) -> String {
    if s.contains(':') {
        s.to_owned()
    } else {
        format!("minecraft:{s}")
    }
}

fn split_rl(id: &str) -> (&str, &str) {
    id.split_once(':').unwrap_or(("minecraft", id))
}

/// `ResearchBranchType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BranchType {
    #[default]
    Default,
    Unlockables,
}

/// `GlobalResearchBranch`: display and timing data of a branch.
#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    pub id: String,
    /// Translation key (or a capitalised path when the branch has no JSON).
    pub name: String,
    pub subtitle: String,
    pub kind: BranchType,
    pub base_time: f64,
    pub sort_order: i32,
    pub hidden: bool,
}

impl Branch {
    fn default_name(id: &str) -> String {
        let (_, path) = split_rl(id);
        let mut c = path.chars();
        match c.next() {
            Some(f) => f.to_uppercase().chain(c).collect(),
            None => String::new(),
        }
    }

    /// `GlobalResearchBranch(ResourceLocation)`.
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            name: Self::default_name(id),
            subtitle: String::new(),
            kind: BranchType::Default,
            base_time: 1.0,
            sort_order: 1000,
            hidden: false,
        }
    }

    /// `GlobalResearchBranch(ResourceLocation, JsonObject)`: wrongly typed fields fall back to defaults.
    pub fn from_json(id: &str, json: &Map<String, Value>) -> Self {
        let mut b = Self::new(id);
        if let Some(Value::String(s)) = json.get(BRANCH_NAME_PROP) {
            b.name = s.clone();
        }
        if let Some(Value::String(s)) = json.get("subtitle") {
            b.subtitle = s.clone();
        }
        if let Some(t) = json.get(BASE_TIME_PROP).and_then(Value::as_f64) {
            b.base_time = t;
        }
        if let Some(n) = json.get("sortOrder").and_then(Value::as_f64) {
            b.sort_order = n as i32;
        }
        if let Some(Value::String(t)) = json.get(BRANCH_TYPE_PROP) {
            b.kind = if t == "unlockables" {
                BranchType::Unlockables
            } else {
                BranchType::Default
            };
        }
        if let Some(Value::Bool(h)) = json.get("hidden") {
            b.hidden = *h;
        }
        b
    }

    /// `getBaseTime`: progress points needed for a research at `depth`.
    pub fn base_time(&self, depth: u32) -> u32 {
        (f64::from(BASE_RESEARCH_TIME) * self.base_time * 2f64.powi(depth as i32 - 1)) as u32
    }

    /// `getHoursTime`.
    pub fn hours(&self, depth: u32) -> f64 {
        f64::from(self.base_time(depth)) * SECONDS_PER_PROGRESS / 60.0 / 60.0
    }
}

/// `ResearchEffectCategory`: the strength of an effect at each level.
#[derive(Debug, Clone, PartialEq)]
pub struct EffectCategory {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    /// Absolute strength per level, with level 0 = 0.
    pub levels: Vec<f64>,
}

impl EffectCategory {
    pub fn max_level(&self) -> usize {
        self.levels.len() - 1
    }

    /// Strength at `level`.
    pub fn get(&self, level: usize) -> f64 {
        self.levels[level]
    }

    /// `getDisplay`: what this level adds over the previous one.
    pub fn display(&self, level: usize) -> f64 {
        if level == 0 {
            0.0
        } else {
            self.levels[level] - self.levels[level - 1]
        }
    }
}

/// `GlobalResearchEffect`: one effect a finished research applies.
#[derive(Debug, Clone, PartialEq)]
pub struct ResearchEffect {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub level: usize,
    /// Absolute strength.
    pub strength: f64,
    /// Relative strength (for display).
    pub display: f64,
}

impl ResearchEffect {
    /// `overrides`: a stronger effect replaces a weaker one.
    pub fn overrides(&self, other: &ResearchEffect) -> bool {
        self.strength.abs() > other.strength.abs()
    }
}

/// `IResearchCost`: items taken when a research starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cost {
    /// `minecolonies:item_simple`.
    Item { item: String, count: u32 },
    /// `minecolonies:item_tag`: any item of the tag.
    Tag { tag: String, count: u32 },
    /// `minecolonies:item_list`: any of the items.
    List { items: Vec<String>, count: u32 },
}

impl Cost {
    pub fn count(&self) -> u32 {
        match self {
            Cost::Item { count, .. } | Cost::Tag { count, .. } | Cost::List { count, .. } => *count,
        }
    }

    fn from_json(kind: &str, json: &Map<String, Value>) -> Option<Result<Self, String>> {
        let count = json
            .get("quantity")
            .and_then(Value::as_i64)
            .unwrap_or(1)
            .max(1) as u32;
        let string = |k: &str| match json.get(k) {
            Some(Value::String(s)) => Ok(resource_location(s)),
            _ => Err(format!("missing '{k}'")),
        };
        Some(match kind {
            "minecolonies:item_simple" => string("item").map(|item| Cost::Item { item, count }),
            "minecolonies:item_tag" => string("tag").map(|tag| Cost::Tag { tag, count }),
            "minecolonies:item_list" => match json.get("items") {
                Some(Value::Array(a)) => Ok(Cost::List {
                    items: a
                        .iter()
                        .filter_map(Value::as_str)
                        .map(resource_location)
                        .collect(),
                    count,
                }),
                _ => Err("missing 'items'".to_owned()),
            },
            _ => return None,
        })
    }
}

/// `IResearchRequirement`: conditions on the colony to start a research.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Requirement {
    /// `minecolonies:building` (sum of levels of all buildings of this type) and
    /// `minecolonies:single-building` (one building of at least this level).
    Building {
        building: String,
        level: u32,
        single: bool,
    },
    /// `minecolonies:alternate-building`: any of these buildings, summed per type.
    AlternateBuildings {
        buildings: BTreeSet<String>,
        level: u32,
    },
    /// `minecolonies:research`: another research is finished.
    Research { research: String },
}

/// `BuildingResearchRequirement.parseFallbackBuildingKey`: bare names are MineColonies buildings.
fn building_key(s: &str) -> String {
    if s.contains(':') {
        s.to_owned()
    } else {
        format!("minecolonies:{s}")
    }
}

impl Requirement {
    fn from_json(kind: &str, json: &Map<String, Value>) -> Option<Result<Self, String>> {
        let level = json.get("level").and_then(Value::as_i64).unwrap_or(0) as u32;
        Some(match kind {
            "minecolonies:building" | "minecolonies:single-building" => {
                match json.get("building") {
                    Some(Value::String(b)) => Ok(Requirement::Building {
                        building: building_key(b),
                        level,
                        single: kind == "minecolonies:single-building",
                    }),
                    _ => Err("missing 'building'".to_owned()),
                }
            }
            "minecolonies:alternate-building" => match json.get("alternate-buildings") {
                Some(Value::Array(a)) => Ok(Requirement::AlternateBuildings {
                    buildings: a
                        .iter()
                        .filter_map(Value::as_str)
                        .map(building_key)
                        .collect(),
                    level,
                }),
                _ => Err("missing 'alternate-buildings'".to_owned()),
            },
            "minecolonies:research" => match json.get("research") {
                Some(Value::String(r)) => Ok(Requirement::Research {
                    research: resource_location(r),
                }),
                _ => Err("missing 'research'".to_owned()),
            },
            _ => return None,
        })
    }
}

/// `GlobalResearch`.
#[derive(Debug, Clone, PartialEq)]
pub struct Research {
    pub id: String,
    pub parent: Option<String>,
    pub branch: String,
    /// Translation key.
    pub name: String,
    pub subtitle: String,
    pub icon: Option<String>,
    /// University level needed (`researchLevel`), 1..=6.
    pub depth: u32,
    pub sort_order: i32,
    /// `exclusiveChildResearch`: only one child may be researched.
    pub only_child: bool,
    pub hidden: bool,
    pub autostart: bool,
    pub instant: bool,
    /// `no-reset`.
    pub immutable: bool,
    pub costs: Vec<Cost>,
    pub requirements: Vec<Requirement>,
    pub effects: Vec<ResearchEffect>,
    pub children: Vec<String>,
}

pub(crate) const EFFECT_PROP: &str = "effect";
pub(crate) const BRANCH_NAME_PROP: &str = "branch-name";
pub(crate) const BRANCH_TYPE_PROP: &str = "branch-type";
pub(crate) const BASE_TIME_PROP: &str = "base-time";

fn is_meta_file(json: &Map<String, Value>) -> bool {
    json.contains_key(EFFECT_PROP)
        || json.contains_key(BRANCH_NAME_PROP)
        || json.contains_key(BASE_TIME_PROP)
        || json.contains_key(BRANCH_TYPE_PROP)
}

/// The research datapack contents: id (`namespace:path`) → JSON object.
pub type ResearchJson = BTreeMap<String, Value>;

/// Reads `data/<namespace>/researches/**.json` from each datapack root (later roots override
/// earlier ones, like datapack order). A root may also be a single namespace's `researches` folder,
/// given as `(namespace, folder)` through [`read_researches_folder`].
pub fn read_datapacks(roots: &[&Path]) -> std::io::Result<ResearchJson> {
    let mut out = ResearchJson::new();
    for root in roots {
        let data = root.join("data");
        let data = if data.is_dir() {
            data
        } else {
            root.to_path_buf()
        };
        for ns in std::fs::read_dir(&data)? {
            let ns = ns?;
            let folder = ns.path().join("researches");
            if folder.is_dir() {
                read_researches_folder(&ns.file_name().to_string_lossy(), &folder, &mut out)?;
            }
        }
    }
    Ok(out)
}

/// Reads every `.json` under `folder` as `namespace:relative/path`.
pub fn read_researches_folder(
    namespace: &str,
    folder: &Path,
    out: &mut ResearchJson,
) -> std::io::Result<()> {
    fn walk(base: &Path, dir: &Path, ns: &str, out: &mut ResearchJson) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let p = e?.path();
            if p.is_dir() {
                walk(base, &p, ns, out)?;
            } else if p.extension().is_some_and(|x| x == "json") {
                let rel = p.strip_prefix(base).unwrap().with_extension("");
                let rel = rel.to_string_lossy().replace('\\', "/");
                let text = std::fs::read_to_string(&p)?;
                let v: Value = serde_json::from_str(&text).map_err(|e| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("{}: {e}", p.display()),
                    )
                })?;
                out.insert(format!("{ns}:{rel}"), v);
            }
        }
        Ok(())
    }
    walk(folder, folder, namespace, out)
}

/// `GlobalResearchTree` as filled by `ResearchListener`.
#[derive(Debug, Clone, Default)]
pub struct GlobalResearchTree {
    /// branch → research id → research.
    pub branches: BTreeMap<String, BTreeMap<String, Research>>,
    pub branch_data: BTreeMap<String, Branch>,
    pub effect_categories: BTreeMap<String, EffectCategory>,
    /// Research ids in load order of `autostart` researches.
    pub autostart: Vec<String>,
    /// Problems found while loading (Java logs them and skips the entry).
    pub warnings: Vec<String>,
}

impl GlobalResearchTree {
    /// `ResearchListener.apply`.
    pub fn from_json(object: &ResearchJson) -> Self {
        let mut tree = Self {
            effect_categories: parse_effect_categories(object),
            ..Self::default()
        };
        let (remove_researches, remove_branches) = parse_removes(object);
        let mut map = tree.parse_researches(object, &remove_researches, &remove_branches);
        tree.calc_tree(&mut map);
        for branch in tree.branches.keys() {
            let data = match object.get(branch).and_then(Value::as_object) {
                Some(json) => Branch::from_json(branch, json),
                None => Branch::new(branch),
            };
            tree.branch_data.insert(branch.clone(), data);
        }
        tree
    }

    fn parse_researches(
        &mut self,
        object: &ResearchJson,
        remove_researches: &BTreeSet<String>,
        remove_branches: &BTreeSet<String>,
    ) -> BTreeMap<String, Research> {
        let mut map = BTreeMap::new();
        for (id, json) in object {
            let Some(json) = json.as_object() else {
                continue;
            };
            if is_meta_file(json) || remove_researches.contains(id) {
                continue;
            }
            let Some(branch) = json
                .get("branch")
                .and_then(Value::as_str)
                .map(resource_location)
            else {
                self.warnings.push(format!(
                    "Research '{id}' is missing the required 'branch' property."
                ));
                continue;
            };
            if remove_branches.contains(&branch) {
                continue;
            }
            let int = |k: &str, d: i64| json.get(k).and_then(Value::as_i64).unwrap_or(d);
            let boolean = |k: &str| json.get(k).and_then(Value::as_bool).unwrap_or(false);
            let string = |k: &str| json.get(k).and_then(Value::as_str).map(str::to_owned);
            let (ns, path) = split_rl(id);
            let mut r = Research {
                id: id.clone(),
                parent: string("parentResearch").map(|p| resource_location(&p)),
                branch,
                name: string("name").unwrap_or_else(|| {
                    format!("com.{ns}.research.{}.name", path.replace(['/', ' '], "."))
                }),
                subtitle: string("subtitle").unwrap_or_default(),
                icon: string("icon"),
                depth: int("researchLevel", 1) as u32,
                sort_order: int("sortOrder", 1000) as i32,
                only_child: boolean("exclusiveChildResearch"),
                hidden: boolean("hidden"),
                autostart: boolean("autostart"),
                instant: boolean("instant"),
                immutable: boolean("no-reset"),
                costs: Vec::new(),
                requirements: Vec::new(),
                effects: Vec::new(),
                children: Vec::new(),
            };
            let empty = Vec::new();
            let array = |k: &str| json.get(k).and_then(Value::as_array).unwrap_or(&empty);
            // Old data may list costs among the requirements.
            for (i, req) in array("requirements").iter().enumerate() {
                let Some(req) = req.as_object() else { continue };
                let Some(kind) = req
                    .get("type")
                    .and_then(Value::as_str)
                    .map(resource_location)
                else {
                    self.warnings.push(format!(
                        "Research '{id}' requirement #{i} is missing the required 'type' property."
                    ));
                    continue;
                };
                if let Some(r2) = Requirement::from_json(&kind, req) {
                    match r2 {
                        Ok(x) => r.requirements.push(x),
                        Err(e) => self
                            .warnings
                            .push(format!("Research '{id}' requirement #{i} is invalid. {e}")),
                    }
                } else if let Some(c) = Cost::from_json(&kind, req) {
                    match c {
                        Ok(x) => r.costs.push(x),
                        Err(e) => self
                            .warnings
                            .push(format!("Research '{id}' requirement #{i} is invalid. {e}")),
                    }
                } else {
                    self.warnings.push(format!(
                        "Research '{id}' requirement #{i} is invalid, type '{kind}' does not exist."
                    ));
                }
            }
            for (i, cost) in array("costs").iter().enumerate() {
                let Some(cost) = cost.as_object() else {
                    continue;
                };
                let Some(kind) = cost
                    .get("type")
                    .and_then(Value::as_str)
                    .map(resource_location)
                else {
                    self.warnings.push(format!(
                        "Research '{id}' cost #{i} is missing the required 'type' property."
                    ));
                    continue;
                };
                match Cost::from_json(&kind, cost) {
                    Some(Ok(c)) => r.costs.push(c),
                    Some(Err(e)) => self
                        .warnings
                        .push(format!("Research '{id}' cost #{i} is invalid. {e}")),
                    None => {}
                }
            }
            for (i, e) in array("effects").iter().enumerate() {
                let Some(e) = e.as_object() else { continue };
                // Current format {id, level}; the deprecated one is {"<effect id>": level}.
                let (effect_id, level) = if let Some(eid) = e.get("id") {
                    let Some(eid) = eid.as_str() else { continue };
                    (
                        resource_location(eid),
                        e.get("level").and_then(Value::as_i64).unwrap_or(1),
                    )
                } else if let Some((k, v)) = e.iter().next() {
                    let Some(l) = v.as_i64() else {
                        self.warnings.push(format!(
                            "Research '{id}' effect #{i} value is not a number."
                        ));
                        continue;
                    };
                    (resource_location(k), l)
                } else {
                    self.warnings
                        .push(format!("Research '{id}' effect #{i} is empty."));
                    continue;
                };
                let Some(cat) = self.effect_categories.get(&effect_id) else {
                    self.warnings.push(format!("Research '{id}' effect #{i} looking for non-existent research effect {effect_id}"));
                    continue;
                };
                let level = level.max(0) as usize;
                if level > cat.max_level() {
                    self.warnings.push(format!(
                        "Research '{id}' effect #{i} requested higher effect strength than exists."
                    ));
                    continue;
                }
                r.effects.push(ResearchEffect {
                    id: effect_id,
                    name: cat.name.clone(),
                    subtitle: cat.subtitle.clone(),
                    level,
                    strength: cat.get(level),
                    display: cat.display(level),
                });
            }
            map.insert(id.clone(), r);
        }
        map
    }

    /// `ResearchListener.calcResearchTree`: drops researches whose parent is missing or not exactly one
    /// level up (repeatedly, since dropping a parent orphans its children), then links children.
    fn calc_tree(&mut self, map: &mut BTreeMap<String, Research>) {
        loop {
            let before = map.len();
            let bad: Vec<(String, String)> = map
                .values()
                .filter_map(|r| {
                    let parent = r.parent.as_ref().and_then(|p| map.get(p));
                    if parent.is_none() && r.depth > 1 {
                        return Some((r.id.clone(), "Parent does not exist.".to_owned()));
                    }
                    let offset = r.depth as i64 - parent.map_or(0, |p| p.depth as i64);
                    match offset {
                        1 => None,
                        o if o < 1 => Some((r.id.clone(), "Chosen parent is invalid, parent is a child or a sibling of this research.".to_owned())),
                        _ => Some((r.id.clone(), "Parent cannot be set multiple levels deep, research must be a direct child of the parent.".to_owned())),
                    }
                })
                .collect();
            for (id, why) in bad {
                self.warnings.push(format!(
                    "Research '{id}' could not be attached to tree. {why}"
                ));
                map.remove(&id);
            }
            if map.len() == before {
                break;
            }
        }
        let links: Vec<(String, String)> = map
            .values()
            .filter_map(|r| r.parent.as_ref().map(|p| (p.clone(), r.id.clone())))
            .collect();
        for (parent, child) in links {
            map.get_mut(&parent).unwrap().children.push(child);
        }
        for r in std::mem::take(map).into_values() {
            if r.autostart {
                self.autostart.push(r.id.clone());
            }
            self.branches
                .entry(r.branch.clone())
                .or_default()
                .insert(r.id.clone(), r);
        }
    }

    pub fn research(&self, branch: &str, id: &str) -> Option<&Research> {
        self.branches.get(branch)?.get(id)
    }

    /// `GlobalResearchTree.getPrimaryResearch`: root ids in Java resource-id order.
    pub fn primary_research(&self, branch: &str) -> Vec<&str> {
        let mut ids: Vec<_> = self.branches.get(branch).into_iter().flat_map(|researches| researches.values())
            .filter(|research| research.parent.is_none())
            .map(|research| research.id.as_str())
            .collect();
        ids.sort_by(|a, b| {
            let (a_namespace, a_path) = split_rl(a);
            let (b_namespace, b_path) = split_rl(b);
            a_path.cmp(b_path).then_with(|| a_namespace.cmp(b_namespace))
        });
        ids
    }

    /// Finds a research in any branch.
    pub fn find(&self, id: &str) -> Option<&Research> {
        self.branches.values().find_map(|b| b.get(id))
    }

    /// `hasResearchEffect`: some research gives this effect.
    pub fn has_effect(&self, effect: &str) -> bool {
        self.branches
            .values()
            .flat_map(|b| b.values())
            .any(|r| r.effects.iter().any(|e| e.id == effect))
    }

    pub fn has_research(&self, id: &str) -> bool {
        self.find(id).is_some()
    }

    pub fn branch(&self, id: &str) -> Option<&Branch> {
        self.branch_data.get(id)
    }

    /// All researches.
    pub fn all(&self) -> impl Iterator<Item = &Research> {
        self.branches.values().flat_map(|b| b.values())
    }

    /// Progress points needed to finish `r`.
    pub fn base_time(&self, r: &Research) -> u32 {
        self.branch(&r.branch).map_or_else(
            || Branch::new(&r.branch).base_time(r.depth),
            |b| b.base_time(r.depth),
        )
    }

    /// Branch ids sorted for display (`sortOrder`, then id).
    pub fn sorted_branches(&self) -> Vec<&Branch> {
        let mut v: Vec<&Branch> = self.branch_data.values().collect();
        v.sort_by(|a, b| {
            a.sort_order
                .cmp(&b.sort_order)
                .then_with(|| a.id.cmp(&b.id))
        });
        v
    }
}

fn parse_effect_categories(object: &ResearchJson) -> BTreeMap<String, EffectCategory> {
    let mut out = BTreeMap::new();
    for (id, json) in object {
        let Some(json) = json.as_object() else {
            continue;
        };
        if !json.contains_key(EFFECT_PROP) {
            continue;
        }
        let (ns, path) = split_rl(id);
        let name = json
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| {
                format!(
                    "com.{ns}.research.{}.description",
                    path.replace(['/', ' '], ".")
                )
            });
        let subtitle = json
            .get("subtitle")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let mut levels = vec![0.0];
        match json.get("levels").and_then(Value::as_array) {
            Some(a) => levels.extend(a.iter().filter_map(Value::as_f64)),
            None => levels.push(1.0),
        }
        out.insert(
            id.clone(),
            EffectCategory {
                id: id.clone(),
                name,
                subtitle,
                levels,
            },
        );
    }
    out
}

/// `ResearchListener.parseRemoveResearches`: `(researches, branches)` removed by datapacks.
fn parse_removes(object: &ResearchJson) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut researches, mut branches) = (BTreeSet::new(), BTreeSet::new());
    for (id, json) in object {
        let Some(json) = json.as_object() else {
            continue;
        };
        let Some(remove) = json.get("remove") else {
            continue;
        };
        let target = if json.contains_key(BRANCH_NAME_PROP) || json.contains_key(BASE_TIME_PROP) {
            &mut branches
        } else {
            &mut researches
        };
        match remove {
            Value::Array(a) => {
                target.extend(a.iter().filter_map(Value::as_str).map(resource_location))
            }
            Value::String(s) => {
                target.insert(resource_location(s));
            }
            Value::Bool(true) => {
                target.insert(id.clone());
            }
            _ => {}
        }
    }
    (researches, branches)
}

/// Reverse index: effect id → researches giving it (`researchEffectsIds`).
pub fn effect_index(tree: &GlobalResearchTree) -> HashMap<&str, Vec<&Research>> {
    let mut m: HashMap<&str, Vec<&Research>> = HashMap::new();
    for r in tree.all() {
        for e in &r.effects {
            m.entry(e.id.as_str()).or_default().push(r);
        }
    }
    m
}

#[cfg(test)]
mod primary_tests {
    use super::*;
    #[test]
    fn primary_research_is_sorted_and_excludes_children() {
        let mut files = ResearchJson::new();
        files.insert("test:branch".into(), serde_json::json!({"branch-name":"test"}));
        for id in ["z", "a"] {
            files.insert(format!("test:{id}"), serde_json::json!({"branch":"test:branch","researchLevel":1}));
        }
        files.insert("other:b".into(), serde_json::json!({"branch":"test:branch","researchLevel":1}));
        files.insert("test:child".into(), serde_json::json!({
            "branch":"test:branch", "researchLevel":2, "parentResearch":"test:a"
        }));
        let tree = GlobalResearchTree::from_json(&files);
        assert_eq!(tree.primary_research("test:branch"), vec!["test:a", "other:b", "test:z"]);
        assert!(tree.primary_research("test:absent").is_empty());
    }
}
