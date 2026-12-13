//! Tags in the vanilla datapack format (`data/<ns>/tags/<type>/**.json`), loaded like
//! Minecraft's `TagLoader`: files from later packs append to (or with `"replace": true`
//! replace) earlier ones; entries are element ids or `#tag` references, optionally
//! `{"id": ..., "required": false}`. A tag with a missing required reference is not loaded at
//! all, and neither is any tag that requires it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use crate::datapack::{self, rl};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagEntry {
    pub id: String,
    pub is_tag: bool,
    pub required: bool,
}

impl TagEntry {
    fn parse(v: &Value) -> Result<Self, String> {
        let (raw, required) = match v {
            Value::String(s) => (s.as_str(), true),
            Value::Object(o) => (
                o.get("id")
                    .and_then(Value::as_str)
                    .ok_or("entry without 'id'")?,
                o.get("required").and_then(Value::as_bool).unwrap_or(true),
            ),
            _ => return Err(format!("bad tag entry {v}")),
        };
        let (is_tag, id) = match raw.strip_prefix('#') {
            Some(t) => (true, t),
            None => (false, raw),
        };
        Ok(Self {
            id: rl(id),
            is_tag,
            required,
        })
    }
}

/// Tag folder names changed from plural to singular in Minecraft 1.21 (`blocks` → `block`).
/// Both are read; tags are keyed by the singular name.
pub fn registry_of_folder(folder: &str) -> &str {
    match folder {
        "blocks" => "block",
        "items" => "item",
        "entity_types" => "entity_type",
        "fluids" => "fluid",
        "game_events" => "game_event",
        "functions" => "function",
        f => f,
    }
}

/// The entries of every tag of one registry, before resolution.
#[derive(Debug, Clone, Default)]
pub struct TagLoader {
    /// Registry (`block`, `item`, `worldgen/biome`, ...) → tag id → entries.
    pub tags: BTreeMap<String, BTreeMap<String, Vec<TagEntry>>>,
    pub errors: Vec<(String, String)>,
}

/// Resolved tags of one registry: tag id → elements, in entry order without duplicates.
pub type Tags = BTreeMap<String, Vec<String>>;

impl TagLoader {
    /// One tag file of one pack.
    pub fn add(&mut self, registry: &str, id: &str, json: &Value) {
        let parsed = (|| -> Result<(bool, Vec<TagEntry>), String> {
            let replace = json
                .get("replace")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let values = json
                .get("values")
                .and_then(Value::as_array)
                .ok_or("missing 'values'")?;
            Ok((
                replace,
                values
                    .iter()
                    .map(TagEntry::parse)
                    .collect::<Result<_, _>>()?,
            ))
        })();
        match parsed {
            Ok((replace, entries)) => {
                let list = self
                    .tags
                    .entry(registry.to_owned())
                    .or_default()
                    .entry(id.to_owned())
                    .or_default();
                if replace {
                    list.clear();
                }
                list.extend(entries);
            }
            Err(e) => self.errors.push((format!("{registry} {id}"), e)),
        }
    }

    /// Adds every tag file of a datapack (or a folder holding `data/`). Call once per pack, in
    /// pack order.
    pub fn add_pack(&mut self, root: &Path) -> std::io::Result<()> {
        let files = datapack::read(&[root], "tags")?;
        for (key, json) in &files {
            // key is "ns:<folder...>/<path>"; the registry folder is one segment, or two for
            // `worldgen/<x>`.
            let (ns, rest) = key.split_once(':').unwrap_or(("minecraft", key));
            let mut parts = rest.splitn(3, '/');
            let first = parts.next().unwrap_or("");
            let (folder, path) = if first == "worldgen" {
                let second = parts.next().unwrap_or("");
                (
                    format!("worldgen/{second}"),
                    parts.collect::<Vec<_>>().join("/"),
                )
            } else {
                (first.to_owned(), parts.collect::<Vec<_>>().join("/"))
            };
            if path.is_empty() {
                continue;
            }
            self.add(registry_of_folder(&folder), &format!("{ns}:{path}"), json);
        }
        Ok(())
    }

    /// Resolves the tags of `registry`. `element_exists` checks plain entries against the
    /// registry; `external` supplies tags that are not in the loaded packs (vanilla, other
    /// mods). Returns the loaded tags and, for each tag that failed, its missing references.
    pub fn resolve(
        &self,
        registry: &str,
        element_exists: &dyn Fn(&str) -> bool,
        external: &dyn Fn(&str) -> Option<Vec<String>>,
    ) -> (Tags, BTreeMap<String, Vec<String>>) {
        let empty = BTreeMap::new();
        let defs = self.tags.get(registry).unwrap_or(&empty);
        let mut done = Tags::new();
        let mut failed: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for id in defs.keys() {
            let mut stack = Vec::new();
            build(
                id,
                defs,
                element_exists,
                external,
                &mut done,
                &mut failed,
                &mut stack,
            );
        }
        (done, failed)
    }
}

#[allow(clippy::too_many_arguments)]
fn build(
    id: &str,
    defs: &BTreeMap<String, Vec<TagEntry>>,
    element_exists: &dyn Fn(&str) -> bool,
    external: &dyn Fn(&str) -> Option<Vec<String>>,
    done: &mut Tags,
    failed: &mut BTreeMap<String, Vec<String>>,
    stack: &mut Vec<String>,
) -> bool {
    if done.contains_key(id) {
        return true;
    }
    if failed.contains_key(id) {
        return false;
    }
    let Some(entries) = defs.get(id) else {
        return match external(id) {
            Some(v) => {
                done.insert(id.to_owned(), v);
                true
            }
            None => false,
        };
    };
    if stack.iter().any(|s| s == id) {
        return false;
    }
    stack.push(id.to_owned());
    let mut out: Vec<String> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut missing = Vec::new();
    for e in entries {
        if e.is_tag {
            if build(&e.id, defs, element_exists, external, done, failed, stack) {
                for x in &done[&e.id] {
                    if seen.insert(x.clone()) {
                        out.push(x.clone());
                    }
                }
            } else if e.required {
                missing.push(format!("#{}", e.id));
            }
        } else if element_exists(&e.id) {
            if seen.insert(e.id.clone()) {
                out.push(e.id.clone());
            }
        } else if e.required {
            missing.push(e.id.clone());
        }
    }
    stack.pop();
    if missing.is_empty() {
        done.insert(id.to_owned(), out);
        true
    } else {
        failed.insert(id.to_owned(), missing);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn nested_optional_replace() {
        let mut l = TagLoader::default();
        l.add(
            "item",
            "m:a",
            &json!({"values": ["stone", "#m:b", {"id": "#x:none", "required": false}]}),
        );
        l.add("item", "m:b", &json!({"values": ["dirt", "stone"]}));
        l.add("item", "m:c", &json!({"values": ["#m:missing"]}));
        l.add("item", "m:d", &json!({"values": ["#m:c"]}));
        l.add("item", "m:e", &json!({"values": ["gold"]}));
        l.add("item", "m:e", &json!({"replace": true, "values": ["iron"]}));
        let (tags, failed) = l.resolve("item", &|_| true, &|_| None);
        assert_eq!(tags["m:a"], ["minecraft:stone", "minecraft:dirt"]);
        assert_eq!(tags["m:e"], ["minecraft:iron"]);
        assert_eq!(failed["m:c"], ["#m:missing"]);
        // A tag needing a failed tag fails too.
        assert!(failed.contains_key("m:d"));
    }

    #[test]
    fn cycles_fail() {
        let mut l = TagLoader::default();
        l.add("item", "m:a", &json!({"values": ["#m:b"]}));
        l.add("item", "m:b", &json!({"values": ["#m:a"]}));
        let (tags, failed) = l.resolve("item", &|_| true, &|_| None);
        assert!(tags.is_empty());
        assert_eq!(failed.len(), 2);
    }
}
