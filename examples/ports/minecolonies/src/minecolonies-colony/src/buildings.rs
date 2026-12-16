//! Buildings: the registry of building types (`ModBuildings`, `BuildingEntry`, `BuildingModules`),
//! building instances (`AbstractSchematicProvider` / `AbstractBuilding` state) and the colony's
//! building manager (`IRegisteredStructureManager` basics).
//!
//! The registry is `data/buildings.json`, generated from MineColonies' Java sources by
//! `tools/extract_buildings.py`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::{Value, json};

use crate::citizen::Skill;

/// How many workers a worker module takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HiringLimit {
    Fixed(u32),
    /// `n * building level`.
    PerLevel(u32),
}

impl HiringLimit {
    pub fn max(self, level: i32) -> u32 {
        match self {
            Self::Fixed(n) => n,
            Self::PerLevel(n) => n * level.max(0) as u32,
        }
    }
}

/// A module that employs citizens (`WorkerBuildingModule` and its kinds).
#[derive(Debug, Clone, PartialEq)]
pub struct WorkerModule {
    pub job: String,
    pub primary: Skill,
    pub secondary: Skill,
    /// Keeps working in the rain.
    pub works_in_rain: bool,
    pub limit: HiringLimit,
    pub guard: bool,
    /// For crafters: the skills that decide crafting quality.
    pub craft_skills: Option<(Skill, Skill)>,
    /// A research effect that must be unlocked before this module hires automatically.
    pub research: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModuleDef {
    pub key: String,
    /// The Java class, e.g. `CraftingWorkerBuildingModule`, `LivingBuildingModule`.
    pub kind: String,
    pub worker: Option<WorkerModule>,
    /// Crafting modules: the job whose crafters take public crafting requests.
    pub crafting_job: Option<String>,
    /// A station (the quarry) answers requests of the citizens it hosts.
    pub station: bool,
    /// Java ItemListModule identifier and constructor defaults.
    pub list_id: Option<String>,
    pub list_default: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuildingType {
    /// `minecolonies:baker`.
    pub id: String,
    /// The Java class.
    pub class: String,
    /// The hut block field in `ModBlocks`.
    pub block: String,
    /// Blueprint file name without level, e.g. `baker` → `baker3.blueprint`.
    pub schematic: String,
    pub max_level: i32,
    pub modules: Vec<String>,
}

/// All building types and modules.
#[derive(Debug, Clone)]
pub struct BuildingRegistry {
    pub types: BTreeMap<String, BuildingType>,
    pub modules: BTreeMap<String, ModuleDef>,
}

fn skill(v: &Value, k: &str) -> Result<Skill, String> {
    let n = v
        .get(k)
        .and_then(Value::as_str)
        .ok_or(format!("missing {k}"))?;
    Skill::from_name(n).ok_or(format!("unknown skill {n}"))
}

impl BuildingRegistry {
    pub fn from_json(v: &Value) -> Result<Self, String> {
        let mut modules = BTreeMap::new();
        for m in v
            .get("modules")
            .and_then(Value::as_array)
            .ok_or("missing modules")?
        {
            let key = m
                .get("key")
                .and_then(Value::as_str)
                .ok_or("module key")?
                .to_owned();
            let worker = match m.get("job").and_then(Value::as_str) {
                None => None,
                Some(job) => {
                    let l = m.get("limit").ok_or("limit")?;
                    let limit = if let Some(n) = l.get("fixed").and_then(Value::as_u64) {
                        HiringLimit::Fixed(n as u32)
                    } else if let Some(n) = l.get("per_level").and_then(Value::as_u64) {
                        HiringLimit::PerLevel(n as u32)
                    } else {
                        return Err(format!("{key}: unsupported hiring limit {l}"));
                    };
                    let craft_skills = match m.get("craft_primary") {
                        Some(_) => Some((skill(m, "craft_primary")?, skill(m, "craft_secondary")?)),
                        None => None,
                    };
                    Some(WorkerModule {
                        job: job.to_owned(),
                        primary: skill(m, "primary")?,
                        secondary: skill(m, "secondary")?,
                        works_in_rain: m.get("rain").and_then(Value::as_bool).unwrap_or(false),
                        limit,
                        guard: m.get("guard").and_then(Value::as_bool).unwrap_or(false),
                        craft_skills,
                        research: m.get("research").and_then(Value::as_str).map(str::to_owned),
                    })
                }
            };
            let kind = m
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let crafting_job = m
                .get("crafting_job")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let station = m.get("station").and_then(Value::as_bool).unwrap_or(false);
            let list_id = m.get("list_id").and_then(Value::as_str).map(str::to_owned);
            let list_default = m.get("list_default").and_then(Value::as_array)
                .map(|items| items.iter().map(|item| item.as_str().map(str::to_owned)
                    .ok_or_else(|| format!("{key}: invalid default item")))
                    .collect::<Result<Vec<_>, _>>())
                .transpose()?.unwrap_or_default();
            modules.insert(
                key.clone(),
                ModuleDef {
                    key,
                    kind,
                    worker,
                    crafting_job,
                    station,
                    list_id,
                    list_default,
                },
            );
        }
        let mut types = BTreeMap::new();
        for b in v
            .get("buildings")
            .and_then(Value::as_array)
            .ok_or("missing buildings")?
        {
            let s = |k: &str| b.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
            let t = BuildingType {
                id: s("id"),
                class: s("class"),
                block: s("block"),
                schematic: s("schematic"),
                max_level: b.get("max_level").and_then(Value::as_i64).unwrap_or(0) as i32,
                modules: b
                    .get("modules")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
            };
            if let Some(m) = t.modules.iter().find(|m| !modules.contains_key(*m)) {
                return Err(format!("{}: unknown module {m}", t.id));
            }
            types.insert(t.id.clone(), t);
        }
        Ok(Self { types, modules })
    }

    /// MineColonies' own buildings.
    pub fn minecolonies() -> &'static Self {
        static R: OnceLock<BuildingRegistry> = OnceLock::new();
        R.get_or_init(|| {
            let v: Value =
                serde_json::from_str(crate::buildings_json::BUILDINGS).expect("buildings.json");
            Self::from_json(&v).expect("buildings.json")
        })
    }

    pub fn get(&self, id: &str) -> Option<&BuildingType> {
        self.types.get(id)
    }

    pub fn by_schematic(&self, name: &str) -> Option<&BuildingType> {
        self.types.values().find(|t| t.schematic == name)
    }

    /// Worker modules of a building type.
    pub fn workers(&self, id: &str) -> impl Iterator<Item = (&ModuleDef, &WorkerModule)> {
        self.get(id)
            .into_iter()
            .flat_map(|t| &t.modules)
            .filter_map(|k| self.modules.get(k))
            .filter_map(|m| m.worker.as_ref().map(|w| (m, w)))
    }

    /// The building types that employ a job.
    pub fn buildings_for_job<'a>(
        &'a self,
        job: &'a str,
    ) -> impl Iterator<Item = &'a BuildingType> + 'a {
        self.types
            .values()
            .filter(move |t| self.workers(&t.id).any(|(_, w)| w.job == job))
    }
}

pub type BlockPos = [i32; 3];

/// One building in a colony.
#[derive(Debug, Clone, PartialEq)]
pub struct Building {
    pub type_id: String,
    /// The hut block, also the building's id in the colony.
    pub pos: BlockPos,
    pub level: i32,
    /// Structure pack (style), e.g. `Medieval Oak`.
    pub pack: String,
    /// Blueprint path in the pack, e.g. `fundamentals/builder2.blueprint`.
    pub path: String,
    pub mirrored: bool,
    /// Rotation 0..3, or -1 when not computed yet.
    pub rotation: i32,
    pub corners: Option<(BlockPos, BlockPos)>,
    pub height: i32,
    pub deconstructed: bool,
    /// The building this one is part of (e.g. a guard tower inside a town hall), or `[0, 0, 0]`.
    pub parent: BlockPos,
    pub custom_name: String,
    /// `AbstractBuilding.prestige`, saved under the Java `prestige` key.
    pub prestige: i32,
    /// Citizens assigned per module key (workers, residents).
    pub assigned: BTreeMap<String, Vec<i32>>,
    /// Hiring mode per module key (`AbstractAssignedCitizenModule.hiringMode`); absent = default.
    pub hiring_modes: BTreeMap<String, HiringMode>,
    /// `isBuilt`: the current level's blueprint is finished.
    pub built: bool,
    /// Builders and miners: the work order they work on, or 0 (`workorder`).
    pub work_order: i32,
    /// Runtime dirty flag; not persisted in building NBT.
    pub dirty: bool,
}

/// `HiringMode`, saved as its ordinal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HiringMode {
    /// Follows the colony's auto-hiring setting.
    #[default]
    Default,
    Auto,
    Manual,
    Locked,
}

impl HiringMode {
    pub const ALL: [Self; 4] = [Self::Default, Self::Auto, Self::Manual, Self::Locked];
}

impl Building {
    pub fn new(type_id: &str, pos: BlockPos, pack: &str, path: &str) -> Self {
        Self {
            type_id: type_id.to_owned(),
            pos,
            level: 0,
            pack: pack.to_owned(),
            path: path.to_owned(),
            mirrored: false,
            rotation: -1,
            corners: None,
            height: 0,
            deconstructed: false,
            parent: [0, 0, 0],
            custom_name: String::new(),
            prestige: 0,
            assigned: BTreeMap::new(),
            hiring_modes: BTreeMap::new(),
            built: false,
            work_order: 0,
            dirty: false,
        }
    }

    /// `AbstractSchematicProvider.getBuildingLevel`.
    pub fn building_level(&self) -> i32 {
        self.level
    }

    /// `AbstractSchematicProvider.getRotation`: unresolved (-1) is retried on
    /// the next call; successful values are cached without marking dirty.
    pub fn rotation_with(&mut self, calculate: impl FnOnce() -> i32) -> i32 {
        if self.rotation == -1 {
            self.rotation = calculate();
        }
        self.rotation
    }

    /// Concrete building's `getMaxBuildingLevel`, according to its registry entry.
    pub fn max_building_level(&self, reg: &BuildingRegistry) -> Option<i32> {
        reg.get(&self.type_id).map(|kind| kind.max_level)
    }

    /// `getBuildingLevelEquivalent`: the gate house's three levels count as 1, 3 and 5.
    pub fn level_equivalent(&self) -> i32 {
        if self.type_id == "minecolonies:gatehouse" {
            return match self.level {
                1 => 1,
                2 => 3,
                3 => 5,
                _ => 0,
            };
        }
        self.level
    }

    /// The blueprint path for another level: the digits before `.blueprint` are replaced.
    pub fn path_for_level(&self, level: i32) -> String {
        let stem = self.path.strip_suffix(".blueprint").unwrap_or(&self.path);
        let base = stem.trim_end_matches(|c: char| c.is_ascii_digit());
        format!("{base}{level}.blueprint")
    }

    /// Beds (`LivingBuildingModule`: one per level; tavern: 4 once built).
    pub fn housing(&self, reg: &BuildingRegistry) -> u32 {
        let Some(t) = reg.get(&self.type_id) else {
            return 0;
        };
        let mut beds = 0;
        for m in &t.modules {
            beds += match m.as_str() {
                "living" => self.level.max(0) as u32,
                "tavern_living" if self.level > 0 => 4,
                _ => 0,
            };
        }
        beds
    }

    pub fn residents(&self) -> &[i32] {
        self.assigned
            .get("living")
            .or_else(|| self.assigned.get("tavern_living"))
            .map_or(&[], Vec::as_slice)
    }

    /// `AbstractSchematicProvider.setCorners` normalizes each axis.
    pub fn set_corners(&mut self, a: BlockPos, b: BlockPos) {
        self.corners = Some((
            [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
            [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
        ));
    }

    /// `serializeNBT` of the schematic part, with Java's key names.
    pub fn to_json(&self) -> Value {
        let pos = |p: &BlockPos| json!({"x": p[0], "y": p[1], "z": p[2]});
        let mut o = json!({
            "type": self.type_id,
            "location": pos(&self.pos),
            "pack": self.pack,
            "path": self.path,
            "schematicLevel": self.level,
            "mirror": self.mirrored,
            "height": self.height,
            "rotation": self.rotation,
            "deconstructed": self.deconstructed,
            "parentSchem": pos(&self.parent),
            "customName": self.custom_name,
            "prestige": self.prestige,
            "assigned": self.assigned,
            "hiringModes": self.hiring_modes.iter().map(|(k, m)| (k.clone(), json!(*m as u32))).collect::<serde_json::Map<_, _>>(),
            "isBuilt": self.built,
        });
        if self.work_order != 0 {
            o["workorder"] = json!(self.work_order);
        }
        if let Some((a, b)) = &self.corners {
            o["corner1"] = pos(a);
            o["corner2"] = pos(b);
        }
        o
    }

    pub fn from_json(v: &Value) -> Option<Self> {
        let pos = |k: &str| -> Option<BlockPos> {
            let p = v.get(k)?;
            let c = |a: &str| p.get(a).and_then(Value::as_i64).unwrap_or(0) as i32;
            Some([c("x"), c("y"), c("z")])
        };
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        let mut b = Building::new(&s("type"), pos("location")?, &s("pack"), &s("path"));
        b.level = v.get("schematicLevel").and_then(Value::as_i64).unwrap_or(0) as i32;
        b.mirrored = v.get("mirror").and_then(Value::as_bool).unwrap_or(false);
        b.height = v.get("height").and_then(Value::as_i64).unwrap_or(0) as i32;
        b.rotation = v.get("rotation").and_then(Value::as_i64).unwrap_or(-1) as i32;
        b.deconstructed = v
            .get("deconstructed")
            .or_else(|| v.get("isDeconstructed"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        b.parent = pos("parentSchem").unwrap_or([0, 0, 0]);
        b.custom_name = s("customName");
        b.prestige = v.get("prestige").and_then(Value::as_i64).unwrap_or(0) as i32;
        if let Some((a, z)) = pos("corner1").zip(pos("corner2")) {
            b.set_corners(a, z);
        }
        if let Some(a) = v.get("assigned").and_then(Value::as_object) {
            for (k, ids) in a {
                let ids = ids
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_i64)
                    .map(|x| x as i32)
                    .collect();
                b.assigned.insert(k.clone(), ids);
            }
        }
        for (k, m) in v
            .get("hiringModes")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            if let Some(m) = m.as_u64().and_then(|i| HiringMode::ALL.get(i as usize)) {
                b.hiring_modes.insert(k.clone(), *m);
            }
        }
        b.work_order = v.get("workorder").and_then(Value::as_i64).unwrap_or(0) as i32;
        b.built = v
            .get("isBuilt")
            .and_then(Value::as_bool)
            .unwrap_or(b.level > 0);
        Some(b)
    }

    pub fn hiring_mode(&self, module: &str) -> HiringMode {
        self.hiring_modes.get(module).copied().unwrap_or_default()
    }

    /// `canAssignCitizens`.
    pub fn can_assign_citizens(&self) -> bool {
        self.level > 0 && self.built
    }
}

/// Why a building could not be added or upgraded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildingError {
    UnknownType(String),
    Occupied(BlockPos),
    NotFound(BlockPos),
    MaxLevel,
}

/// The colony's buildings, by hut position.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuildingManager {
    pub buildings: BTreeMap<BlockPos, Building>,
    /// Runtime notification flag set when a building marks itself dirty.
    pub buildings_dirty: bool,
}

impl BuildingManager {
    /// `AbstractSchematicProvider.setBuildingLevel`, including `markDirty`.
    /// Returns false for Java's no-op when the requested level exceeds the maximum.
    pub fn set_building_level(
        &mut self,
        reg: &BuildingRegistry,
        pos: BlockPos,
        level: i32,
    ) -> Result<bool, BuildingError> {
        let building = self.buildings.get_mut(&pos).ok_or(BuildingError::NotFound(pos))?;
        let max = building.max_building_level(reg)
            .ok_or_else(|| BuildingError::UnknownType(building.type_id.clone()))?;
        if level > max {
            return Ok(false);
        }
        building.deconstructed = false;
        building.level = level;
        building.dirty = true;
        self.buildings_dirty = true;
        Ok(true)
    }

    /// A hut was placed: a level-0 building that waits for its first work order.
    pub fn add(
        &mut self,
        reg: &BuildingRegistry,
        type_id: &str,
        pos: BlockPos,
        pack: &str,
        path: &str,
    ) -> Result<&mut Building, BuildingError> {
        if reg.get(type_id).is_none() {
            return Err(BuildingError::UnknownType(type_id.to_owned()));
        }
        if self.buildings.contains_key(&pos) {
            return Err(BuildingError::Occupied(pos));
        }
        Ok(self
            .buildings
            .entry(pos)
            .or_insert_with(|| Building::new(type_id, pos, pack, path)))
    }

    pub fn remove(&mut self, pos: BlockPos) -> Option<Building> {
        self.buildings.remove(&pos)
    }

    pub fn get(&self, pos: BlockPos) -> Option<&Building> {
        self.buildings.get(&pos)
    }

    pub fn get_mut(&mut self, pos: BlockPos) -> Option<&mut Building> {
        self.buildings.get_mut(&pos)
    }

    /// The building reached a new level (`onUpgradeComplete`): level and path follow.
    pub fn complete_upgrade(
        &mut self,
        reg: &BuildingRegistry,
        pos: BlockPos,
        level: i32,
    ) -> Result<(), BuildingError> {
        let b = self
            .buildings
            .get_mut(&pos)
            .ok_or(BuildingError::NotFound(pos))?;
        let max = reg.get(&b.type_id).map_or(0, |t| t.max_level);
        if level > max {
            return Err(BuildingError::MaxLevel);
        }
        b.path = b.path_for_level(level);
        b.level = level;
        b.deconstructed = false;
        b.built = true;
        Ok(())
    }

    pub fn of_type<'a>(&'a self, type_id: &'a str) -> impl Iterator<Item = &'a Building> + 'a {
        self.buildings
            .values()
            .filter(move |b| b.type_id == type_id)
    }

    pub fn town_hall(&self) -> Option<&Building> {
        self.of_type("minecolonies:townhall").next()
    }

    /// Sum of levels of a building type (research `building` requirements).
    pub fn level_sum(&self, type_id: &str) -> i32 {
        self.of_type(type_id).map(|b| b.level).sum()
    }

    pub fn max_level(&self, type_id: &str) -> i32 {
        self.of_type(type_id).map(|b| b.level).max().unwrap_or(0)
    }

    /// `getMysticalSiteMaxBuildingLevel`.
    pub fn mystical_site_max_level(&self) -> i32 {
        self.max_level("minecolonies:mysticalsite")
    }

    /// Beds in the colony: the citizen limit from housing.
    pub fn housing(&self, reg: &BuildingRegistry) -> u32 {
        self.buildings.values().map(|b| b.housing(reg)).sum()
    }

    pub fn to_json(&self) -> Value {
        Value::Array(self.buildings.values().map(Building::to_json).collect())
    }

    pub fn from_json(v: &Value) -> Self {
        let mut m = Self::default();
        for b in v
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Building::from_json)
        {
            m.buildings.insert(b.pos, b);
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schematic_rotation_starts_uncached_and_stays_uncached_when_missing_from_nbt() {
        let building = Building::new("minecolonies:baker", [1, 64, 2], "Oak", "baker1.blueprint");
        assert_eq!(building.rotation, -1);
        let mut saved = building.to_json();
        saved.as_object_mut().unwrap().remove("rotation");
        assert_eq!(Building::from_json(&saved).unwrap().rotation, -1);
    }

    #[test]
    fn schematic_rotation_retries_failure_and_caches_success() {
        let mut building = Building::new("minecolonies:baker", [1, 64, 2], "Oak", "baker1.blueprint");
        assert_eq!(building.rotation_with(|| -1), -1);
        assert_eq!(building.rotation_with(|| 2), 2);
        assert_eq!(building.rotation_with(|| panic!("cached rotation must not recalculate")), 2);
    }

    #[test]
    fn building_prestige_uses_java_nbt_name_and_defaults() {
        let mut building = Building::new("minecolonies:baker", [1, 64, 2], "Oak", "baker1.blueprint");
        assert_eq!(building.prestige, 0);
        building.prestige = 123;
        let saved = building.to_json();
        assert_eq!(saved["prestige"], 123);
        assert_eq!(Building::from_json(&saved).unwrap().prestige, 123);
        let mut legacy = saved;
        legacy.as_object_mut().unwrap().remove("prestige");
        assert_eq!(Building::from_json(&legacy).unwrap().prestige, 0);
    }

    #[test]
    fn level_setter_matches_java_bounds_and_deconstruction() {
        let registry = BuildingRegistry::minecolonies();
        let mut manager = BuildingManager::default();
        let pos = [1, 64, 2];
        let building = manager.add(registry, "minecolonies:baker", pos, "Oak", "baker1.blueprint").unwrap();
        building.deconstructed = true;
        assert_eq!(manager.get(pos).unwrap().building_level(), 0);
        assert_eq!(manager.get(pos).unwrap().max_building_level(registry), Some(5));
        assert!(!manager.set_building_level(registry, pos, 6).unwrap());
        assert!(manager.get(pos).unwrap().deconstructed);
        assert!(manager.set_building_level(registry, pos, 5).unwrap());
        assert_eq!(manager.get(pos).unwrap().building_level(), 5);
        assert!(!manager.get(pos).unwrap().deconstructed);
        assert!(manager.buildings_dirty);
        assert!(manager.get(pos).unwrap().dirty);
        // Java rejects only levels above the maximum, not negative values.
        assert!(manager.set_building_level(registry, pos, -1).unwrap());
        assert_eq!(manager.get(pos).unwrap().building_level(), -1);
    }

    #[test]
    fn set_corners_normalizes_each_coordinate() {
        let mut building = Building::new(
            "minecolonies:builder",
            [1, 64, 2],
            "Oak",
            "builder1.blueprint",
        );
        building.set_corners([10, -4, 20], [-2, 8, 3]);
        assert_eq!(building.corners, Some(([-2, -4, 3], [10, 8, 20])));
        let mut saved = building.to_json();
        saved["corner1"] = json!({"x":10,"y":-4,"z":20});
        saved["corner2"] = json!({"x":-2,"y":8,"z":3});
        assert_eq!(
            Building::from_json(&saved).unwrap().corners,
            building.corners
        );
    }

    #[test]
    fn deconstructed_uses_java_key_and_reads_legacy_port_saves() {
        let mut b = Building::new(
            "minecolonies:builder",
            [1, 64, 2],
            "Oak",
            "builder1.blueprint",
        );
        b.deconstructed = true;
        let java = b.to_json();
        assert_eq!(java["deconstructed"], true);
        assert!(java.get("isDeconstructed").is_none());
        assert!(Building::from_json(&java).unwrap().deconstructed);
        let mut legacy = java.clone();
        legacy.as_object_mut().unwrap().remove("deconstructed");
        legacy["isDeconstructed"] = json!(true);
        assert!(Building::from_json(&legacy).unwrap().deconstructed);
        legacy["deconstructed"] = json!(false);
        assert!(!Building::from_json(&legacy).unwrap().deconstructed);
    }

    #[test]
    fn registry() {
        let r = BuildingRegistry::minecolonies();
        assert_eq!(r.types.len(), 54);
        let baker = r.get("minecolonies:baker").unwrap();
        assert_eq!((baker.schematic.as_str(), baker.max_level), ("baker", 5));
        let (_, w) = r.workers("minecolonies:baker").next().unwrap();
        assert_eq!(w.job, "minecolonies:baker");
        assert_eq!(
            (w.primary, w.secondary),
            (Skill::Knowledge, Skill::Dexterity)
        );
        assert_eq!(w.craft_skills, Some((Skill::Dexterity, Skill::Knowledge)));
        assert_eq!(r.get("minecolonies:tavern").unwrap().max_level, 3);
        // Pupils: two per school level.
        let (_, s) = r
            .workers("minecolonies:school")
            .find(|(_, w)| w.job == "minecolonies:pupil")
            .unwrap();
        assert_eq!(s.limit.max(3), 6);
        // Guards hired by level, working in the rain.
        let (_, k) = r.workers("minecolonies:barrackstower").next().unwrap();
        assert!(k.guard && k.works_in_rain);
        assert_eq!(k.limit, HiringLimit::PerLevel(1));
        assert!(
            r.buildings_for_job("minecolonies:knight")
                .any(|t| t.id == "minecolonies:guardtower")
        );
    }

    #[test]
    fn manager() {
        let r = BuildingRegistry::minecolonies();
        let mut m = BuildingManager::default();
        m.add(
            r,
            "minecolonies:residence",
            [0, 64, 0],
            "Medieval Oak",
            "fundamentals/residence1.blueprint",
        )
        .unwrap();
        assert_eq!(
            m.add(r, "minecolonies:residence", [0, 64, 0], "x", "y"),
            Err(BuildingError::Occupied([0, 64, 0]))
        );
        assert!(matches!(
            m.add(r, "minecolonies:nope", [1, 1, 1], "", ""),
            Err(BuildingError::UnknownType(_))
        ));
        m.complete_upgrade(r, [0, 64, 0], 1).unwrap();
        m.complete_upgrade(r, [0, 64, 0], 2).unwrap();
        assert_eq!(
            m.get([0, 64, 0]).unwrap().path,
            "fundamentals/residence2.blueprint"
        );
        assert_eq!(m.housing(r), 2);
        m.add(
            r,
            "minecolonies:tavern",
            [10, 64, 0],
            "Medieval Oak",
            "fundamentals/tavern1.blueprint",
        )
        .unwrap();
        assert_eq!(m.housing(r), 2);
        m.complete_upgrade(r, [10, 64, 0], 1).unwrap();
        assert_eq!(m.housing(r), 6);
        assert_eq!(
            m.complete_upgrade(r, [10, 64, 0], 4),
            Err(BuildingError::MaxLevel)
        );
        m.get_mut([0, 64, 0])
            .unwrap()
            .assigned
            .insert("living".into(), vec![1, 2]);
        assert_eq!(m.get([0, 64, 0]).unwrap().residents(), [1, 2]);
        assert_eq!(BuildingManager::from_json(&m.to_json()), m);
    }

    #[test]
    fn gatehouse_equivalent() {
        let mut b = Building::new(
            "minecolonies:gatehouse",
            [0, 0, 0],
            "",
            "gatehouse1.blueprint",
        );
        b.level = 2;
        assert_eq!(b.level_equivalent(), 3);
    }
}
