//! Structurize structure packs without a game: `pack.json` (`StructurePackMeta`), pack discovery
//! (`StructurePacks.discoverPackAtPath`), the selected pack, and blueprint lookup within a pack
//! (`getBlueprint(s)`, `getCategories`, `findBlueprint`, `getBlueprintData`).

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use serde_json::Value as Json;
use structurize_blueprint::Blueprint;

pub mod scan;

/// `StructurePacks.PACK_FORMAT`.
pub const PACK_FORMAT: i32 = 1;
/// `Constants.BLUEPRINT_FOLDER`.
pub const BLUEPRINT_FOLDER: &str = "blueprints";
/// `Constants.CLIENT_FOLDER`.
pub const CLIENT_FOLDER: &str = "clients";
/// `Constants.SCANS_FOLDER`.
pub const SCANS_FOLDER: &str = "scans";
/// Owner of packs found in the game folder.
pub const LOCAL: &str = "local";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("pack.json: {0}")]
    Meta(String),
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("blueprint: {0}")]
    Blueprint(String),
}

/// `StructurePackMeta`.
#[derive(Debug, Clone, PartialEq)]
pub struct PackMeta {
    pub name: String,
    pub icon: String,
    pub authors: Vec<String>,
    pub desc: String,
    pub mods: Vec<String>,
    pub root: PathBuf,
    pub pack_format: i32,
    pub version: f64,
    pub owner: String,
    pub immutable: bool,
    pub disabled: bool,
}

/// Gson's `getAsString`: strings as is, numbers and booleans as written.
fn as_string(v: &Json, key: &str) -> Result<String, Error> {
    match v {
        Json::String(s) => Ok(s.clone()),
        Json::Number(n) => Ok(n.to_string()),
        Json::Bool(b) => Ok(b.to_string()),
        _ => Err(Error::Meta(format!("{key} isn't a primitive"))),
    }
}

fn field<'a>(json: &'a Json, key: &str) -> Result<&'a Json, Error> {
    json.get(key)
        .ok_or_else(|| Error::Meta(format!("missing {key}")))
}

/// `Double.parseDouble` (what `getAsDouble` does with a string): trims, allows a `d`/`f` suffix.
fn java_double(s: &str) -> Option<f64> {
    let t = s.trim();
    let t = t.strip_suffix(['d', 'D', 'f', 'F']).unwrap_or(t);
    if t.is_empty() || t.contains(['_', ' ']) {
        return None;
    }
    match t {
        "NaN" => Some(f64::NAN),
        "Infinity" | "+Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        _ if t.chars().all(|c| c.is_ascii_digit() || "+-.eE".contains(c)) => t.parse().ok(),
        _ => None,
    }
}

fn array(json: &Json, key: &str) -> Result<Vec<String>, Error> {
    field(json, key)?
        .as_array()
        .ok_or_else(|| Error::Meta(format!("{key} isn't an array")))?
        .iter()
        .map(|v| as_string(v, key))
        .collect()
}

impl PackMeta {
    /// The `StructurePackMeta(JsonObject, Path, String)` constructor. Any missing or mistyped
    /// field is an error (an exception in Java, which the caller logs).
    pub fn from_json(json: &Json, root: &Path, owner: &str) -> Result<Self, Error> {
        let name = as_string(field(json, "name")?, "name")?;
        let icon = as_string(field(json, "icon")?, "icon")?;
        let authors = array(json, "authors")?;
        let desc = as_string(field(json, "desc")?, "desc")?;
        let mods = array(json, "mods")?;
        let version = match field(json, "version")? {
            Json::Number(n) => n.as_f64(),
            Json::String(s) => java_double(s),
            _ => None,
        }
        .ok_or_else(|| Error::Meta("bad version".into()))?;
        let pack_format = match field(json, "pack-format")? {
            // a number's intValue (fractions truncate)
            Json::Number(n) => n
                .as_i64()
                .map(|i| i as i32)
                .or_else(|| n.as_f64().map(|f| f as i32)),
            // Integer.parseInt on a string
            Json::String(s) => s.parse::<i32>().ok(),
            _ => None,
        }
        .ok_or_else(|| Error::Meta("bad pack-format".into()))?;
        Ok(Self {
            name,
            icon,
            authors,
            desc,
            mods,
            root: root.to_owned(),
            pack_format,
            version,
            owner: owner.to_owned(),
            immutable: false,
            disabled: false,
        })
    }

    /// `getSubPath`: the path as a string with `root/` removed wherever it occurs (a plain text
    /// replace, as in Java; the root itself stays whole).
    pub fn sub_path(&self, path: &Path) -> String {
        let root = self.root.to_string_lossy();
        let path = path.to_string_lossy();
        if root.contains('\\') {
            path.replace(&format!("{root}\\"), "")
        } else {
            path.replace(&format!("{root}/"), "")
        }
    }

    /// `getNormalizedSubPath`: separators as the root uses them.
    pub fn normalized_sub_path(&self, sub: &str) -> String {
        if self.root.to_string_lossy().contains('\\') {
            sub.replace('/', "\\")
        } else {
            sub.replace('\\', "/")
        }
    }

    fn resolve(&self, sub: &str) -> PathBuf {
        self.root.join(self.normalized_sub_path(sub))
    }
}

/// `Utils.getSafePackName`: NFC, path characters to `_`, control characters dropped, trimmed;
/// empty, `.`, `..` and names over 255 characters give `""`.
pub fn safe_pack_name(input: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let s: String = input
        .nfc()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .filter(|c| !(c.is_ascii_control()))
        .collect();
    // String.trim drops everything <= U+0020
    let s = s.trim_matches(|c: char| c <= ' ');
    if s.is_empty() || s == "." || s == ".." || s.encode_utf16().count() > 255 {
        String::new()
    } else {
        s.to_owned()
    }
}

/// A blueprint read from a pack, with what Java sets on it after loading.
#[derive(Debug, Clone)]
pub struct PackBlueprint {
    pub blueprint: Blueprint,
    pub pack: String,
    /// File name without `.blueprint`.
    pub file_name: String,
    /// Directory holding the file.
    pub file_path: PathBuf,
}

/// `StructurePacks.Category`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub sub_path: String,
    pub has_icon: bool,
    pub is_terminal: bool,
    /// The folder itself, listed (as `<path>/.`) when it holds blueprints next to subfolders.
    pub is_current: bool,
}

impl Category {
    fn new(
        meta: &PackMeta,
        path: &Path,
        has_icon: bool,
        is_terminal: bool,
        is_current: bool,
    ) -> Self {
        let mut sub = meta.sub_path(path).replace('\\', "/");
        if let Some(s) = sub.strip_suffix('/') {
            sub = s.to_owned();
        }
        if let Some(s) = sub.strip_prefix('/') {
            sub = s.to_owned();
        }
        if is_current {
            sub.push_str("/.");
        }
        Self {
            sub_path: sub,
            has_icon,
            is_terminal,
            is_current,
        }
    }
}

/// What `discoverPackAtPath` did with a folder.
#[derive(Debug)]
pub enum Discovery {
    /// No `pack.json`.
    NotAPack,
    Registered(String),
    WrongFormat(String),
    MissingMod {
        pack: String,
        module: String,
    },
    Failed(Error),
}

/// Listing order: Java's `Files.list` and `Files.walk` follow the file system; here entries are
/// sorted by name so results don't depend on it.
fn list_sorted(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)?
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<_, _>>()?;
    v.sort();
    Ok(v)
}

fn ends_with_blueprint(p: &Path) -> bool {
    // Java checks `toString().endsWith("blueprint")` here (no dot).
    p.to_string_lossy().ends_with("blueprint")
}

fn stem(p: &Path) -> String {
    p.file_name()
        .map(|f| f.to_string_lossy().replace(".blueprint", ""))
        .unwrap_or_default()
}

/// `StructurePacks`: the registered packs and the selected one.
#[derive(Debug, Clone, Default)]
pub struct StructurePacks {
    pub packs: BTreeMap<String, PackMeta>,
    pub client_packs: BTreeMap<String, PackMeta>,
    pub selected: Option<String>,
}

impl StructurePacks {
    /// `getStructurePack`: server packs first, then client packs.
    pub fn get(&self, name: &str) -> Option<&PackMeta> {
        self.packs.get(name).or_else(|| self.client_packs.get(name))
    }

    pub fn has_pack(&self, name: &str) -> bool {
        self.packs.contains_key(name)
    }

    pub fn remove(&mut self, name: &str) -> Option<PackMeta> {
        self.packs.remove(name)
    }

    pub fn clear(&mut self) {
        self.packs.clear();
        self.client_packs.clear();
        self.selected = None;
    }

    /// `discoverPackAtPath`: reads `element/pack.json`; registers it if the format is 1 and all
    /// its mods are loaded. A later pack of the same name replaces the earlier one.
    pub fn discover(
        &mut self,
        element: &Path,
        immutable: bool,
        mod_list: &[String],
        client: bool,
        owner: &str,
    ) -> Discovery {
        let json_path = element.join("pack.json");
        if !json_path.exists() {
            return Discovery::NotAPack;
        }
        let read = std::fs::read_to_string(&json_path)
            .map_err(Error::from)
            .and_then(|s| serde_json::from_str::<Json>(&s).map_err(|e| Error::Meta(e.to_string())))
            .and_then(|j| PackMeta::from_json(&j, element, owner));
        let mut pack = match read {
            Ok(p) => p,
            Err(e) => return Discovery::Failed(e),
        };
        if pack.pack_format != PACK_FORMAT {
            return Discovery::WrongFormat(pack.name);
        }
        pack.immutable = immutable;
        if let Some(m) = pack.mods.iter().find(|m| !mod_list.contains(m)) {
            return Discovery::MissingMod {
                pack: pack.name.clone(),
                module: m.clone(),
            };
        }
        let name = pack.name.clone();
        if client {
            self.client_packs.insert(name.clone(), pack);
        } else {
            self.packs.insert(name.clone(), pack);
        }
        Discovery::Registered(name)
    }

    /// `ServerStructurePackLoader.onServerStarting`: every folder in each mod's `blueprints/<modid>`
    /// (immutable, owned by that mod), then `<game>/blueprints/*` and
    /// `<game>/blueprints/clients/*/*` (local; the latter as client packs).
    pub fn load_server(
        &mut self,
        mod_folders: &[(String, PathBuf)],
        game_folder: Option<&Path>,
        mod_list: &[String],
    ) -> Vec<(PathBuf, Discovery)> {
        let mut log = Vec::new();
        for (owner, dir) in mod_folders {
            for e in list_sorted(dir).unwrap_or_default() {
                let d = self.discover(&e, true, mod_list, false, owner);
                log.push((e, d));
            }
        }
        if let Some(game) = game_folder {
            let bp = game.join(BLUEPRINT_FOLDER);
            for e in list_sorted(&bp).unwrap_or_default() {
                let d = self.discover(&e, false, mod_list, false, LOCAL);
                log.push((e, d));
            }
            for e in list_sorted(&bp.join(CLIENT_FOLDER)).unwrap_or_default() {
                for sub in list_sorted(&e).unwrap_or_default() {
                    let d = self.discover(&sub, false, mod_list, true, LOCAL);
                    log.push((sub, d));
                }
            }
        }
        log.retain(|(_, d)| !matches!(d, Discovery::NotAPack));
        log
    }

    /// `switchSelectedPack`.
    pub fn switch_selected(&mut self, name: &str) {
        self.selected = self.get(name).map(|p| p.name.clone());
    }

    /// `ensureSelectedPack` / `getSelectedPack`: keeps the selection unless it's gone or
    /// disabled, else picks a random enabled server pack (`next_int(n)` → `0..n`).
    pub fn selected_pack(&mut self, next_int: &mut dyn FnMut(usize) -> usize) -> Option<&PackMeta> {
        let keep = self
            .selected
            .as_deref()
            .and_then(|s| self.get(s))
            .is_some_and(|p| !p.disabled);
        if !keep {
            self.selected = None;
            let enabled: Vec<&String> = self
                .packs
                .values()
                .filter(|p| !p.disabled)
                .map(|p| &p.name)
                .collect();
            if !enabled.is_empty() {
                self.selected = Some(enabled[next_int(enabled.len())].clone());
            }
        }
        let s = self.selected.clone()?;
        self.get(&s)
    }

    /// `getBlueprint(pack, path)`: reads one file; `None` when it can't be read.
    pub fn read_blueprint(pack: &str, path: &Path) -> Option<PackBlueprint> {
        let blueprint = Blueprint::read_file(path).ok()?;
        Some(PackBlueprint {
            blueprint,
            pack: pack.to_owned(),
            file_name: stem(path),
            file_path: path.parent().map(Path::to_owned).unwrap_or_default(),
        })
    }

    /// `getBlueprint(packId, subPath)`.
    pub fn blueprint(&self, pack: &str, sub: &str) -> Option<PackBlueprint> {
        let meta = self.get(pack)?;
        Self::read_blueprint(pack, &meta.resolve(sub))
    }

    /// `getBlueprints`: the blueprints directly in a folder, sorted by file name.
    pub fn blueprints(&self, pack: &str, sub: &str) -> Vec<PackBlueprint> {
        let Some(meta) = self.get(pack) else {
            return Vec::new();
        };
        let mut out: Vec<PackBlueprint> = list_sorted(&meta.resolve(sub))
            .unwrap_or_default()
            .into_iter()
            .filter(|f| !f.is_dir() && ends_with_blueprint(f))
            .filter_map(|f| Self::read_blueprint(pack, &f))
            .collect();
        out.sort_by(|a, b| a.file_name.cmp(&b.file_name));
        out
    }

    /// `getCategories`: the subfolders of a folder (with icon and terminal flags), plus the folder
    /// itself when it holds blueprints too; sorted by path.
    pub fn categories(&self, pack: &str, sub: &str) -> Vec<Category> {
        let Some(meta) = self.get(pack) else {
            return Vec::new();
        };
        let base = meta.resolve(sub);
        let mut cats = Vec::new();
        let mut has_blueprints = false;
        for f in list_sorted(&base).unwrap_or_default() {
            if f.is_dir() {
                let Ok(children) = list_sorted(&f) else {
                    continue;
                };
                let mut c = Category::new(meta, &f, false, true, false);
                for child in children {
                    if child.file_name().is_some_and(|n| n == "icon.png") {
                        c.has_icon = true;
                    } else if child.is_dir() {
                        c.is_terminal = false;
                    }
                }
                cats.push(c);
            } else if f.to_string_lossy().ends_with(".blueprint") {
                has_blueprints = true;
            }
        }
        if has_blueprints && !cats.is_empty() {
            cats.push(Category::new(meta, &base, false, true, true));
        }
        cats.sort_by(|a, b| a.sub_path.cmp(&b.sub_path));
        cats
    }

    /// `findBlueprint(packId, name)`: the first file named `<name>.blueprint` anywhere in the pack
    /// (depth first).
    pub fn find_by_name(&self, pack: &str, name: &str) -> Option<PathBuf> {
        fn walk(dir: &Path, name: &str) -> Option<PathBuf> {
            for f in list_sorted(dir).ok()? {
                if f.is_dir() {
                    if let Some(p) = walk(&f, name) {
                        return Some(p);
                    }
                } else if ends_with_blueprint(&f) && stem(&f) == name {
                    return Some(f);
                }
            }
            None
        }
        let meta = self.get(pack)?;
        // Files.walk visits files before descending into later siblings in listing order.
        walk(&meta.root, name)
    }

    /// `findBlueprint(packId, predicate)`: the first blueprint (depth first) that passes. Files
    /// that don't read are skipped (Java would hand `null` to the predicate).
    pub fn find(&self, pack: &str, pred: &dyn Fn(&PackBlueprint) -> bool) -> Option<PackBlueprint> {
        fn walk(
            pack: &str,
            dir: &Path,
            pred: &dyn Fn(&PackBlueprint) -> bool,
        ) -> Option<PackBlueprint> {
            for f in list_sorted(dir).ok()? {
                if f.is_dir() {
                    if let Some(b) = walk(pack, &f, pred) {
                        return Some(b);
                    }
                } else if ends_with_blueprint(&f)
                    && let Some(b) = StructurePacks::read_blueprint(pack, &f)
                    && pred(&b)
                {
                    return Some(b);
                }
            }
            None
        }
        let meta = self.get(pack)?;
        walk(&meta.name, &meta.root, pred)
    }

    /// `getBlueprintData`: the raw file, only for a safe pack name and a `.blueprint` path that
    /// stays inside the pack.
    pub fn blueprint_data(&self, pack: &str, sub: &str) -> Option<Vec<u8>> {
        if safe_pack_name(pack).is_empty() {
            return None;
        }
        let meta = self.get(pack)?;
        let root = normalize(&std::path::absolute(&meta.root).ok()?);
        let target = normalize(&root.join(meta.normalized_sub_path(sub)));
        if !target.starts_with(&root)
            || !target
                .file_name()
                .is_some_and(|f| f.to_string_lossy().ends_with(".blueprint"))
        {
            return None;
        }
        std::fs::read(target).ok()
    }
}

/// `Path.normalize`: drops `.` and folds `..` lexically.
fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn meta_json() -> Json {
        json!({"icon": "a.png", "name": "Urban Savanna", "authors": ["A", 2], "desc": "d",
               "mods": ["structurize", "minecolonies"], "version": "1", "pack-format": "1"})
    }

    #[test]
    fn meta_parsing() {
        let m = PackMeta::from_json(&meta_json(), Path::new("/p/acacia"), "minecolonies").unwrap();
        assert_eq!(m.name, "Urban Savanna");
        assert_eq!(m.authors, ["A", "2"]);
        assert_eq!((m.version, m.pack_format), (1.0, 1));
        let mut j = meta_json();
        j["pack-format"] = json!("1.0");
        assert!(PackMeta::from_json(&j, Path::new("/p"), "x").is_err());
        j["pack-format"] = json!(1.7);
        assert_eq!(
            PackMeta::from_json(&j, Path::new("/p"), "x")
                .unwrap()
                .pack_format,
            1
        );
        j["version"] = json!(" 2.5d ");
        assert_eq!(
            PackMeta::from_json(&j, Path::new("/p"), "x")
                .unwrap()
                .version,
            2.5
        );
        j.as_object_mut().unwrap().remove("desc");
        assert!(PackMeta::from_json(&j, Path::new("/p"), "x").is_err());
        assert_eq!(
            m.sub_path(Path::new("/p/acacia/fundamentals/builder1.blueprint")),
            "fundamentals/builder1.blueprint"
        );
        assert_eq!(m.sub_path(Path::new("/p/acacia")), "/p/acacia");
        assert_eq!(m.normalized_sub_path("a\\b"), "a/b");
    }

    #[test]
    fn safe_names() {
        assert_eq!(safe_pack_name(" Urban: Savanna? "), "Urban_ Savanna_");
        assert_eq!(safe_pack_name(".."), "");
        assert_eq!(safe_pack_name("a\u{7}b"), "ab");
        assert_eq!(safe_pack_name("e\u{301}"), "\u{e9}");
        assert_eq!(safe_pack_name(&"x".repeat(256)), "");
    }

    #[test]
    fn normalizing() {
        assert_eq!(normalize(Path::new("/a/./b/../c")), PathBuf::from("/a/c"));
    }

    #[test]
    fn selection() {
        let mut s = StructurePacks::default();
        for n in ["A", "B", "C"] {
            let mut j = meta_json();
            j["name"] = json!(n);
            s.packs.insert(
                n.into(),
                PackMeta::from_json(&j, Path::new("/p"), "x").unwrap(),
            );
        }
        s.packs.get_mut("A").unwrap().disabled = true;
        assert_eq!(s.selected_pack(&mut |n| n - 1).unwrap().name, "C");
        s.switch_selected("A");
        assert_eq!(s.selected.as_deref(), Some("A"));
        // a disabled selection is replaced
        assert_eq!(s.selected_pack(&mut |_| 0).unwrap().name, "B");
        s.switch_selected("nope");
        assert!(s.selected.is_none());
    }
}
