//! Block tags as `TagLoader` builds them: files from several data roots merged in order
//! (`replace` drops what came before), tag references resolved, and a tag with a missing
//! required reference dropped whole.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use serde_json::Value as Json;

use crate::{Error, parse_rl};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagEntry {
    pub id: String,
    /// `#ns:tag` reference rather than an element.
    pub tag: bool,
    pub required: bool,
}

impl TagEntry {
    fn parse(v: &Json) -> Result<Self, Error> {
        let (raw, required) = match v {
            Json::String(s) => (s.as_str(), true),
            Json::Object(o) => (
                o.get("id")
                    .and_then(Json::as_str)
                    .ok_or_else(|| Error::Json(format!("tag entry without id: {v}")))?,
                o.get("required").and_then(Json::as_bool).unwrap_or(true),
            ),
            _ => return Err(Error::Json(format!("bad tag entry: {v}"))),
        };
        let (tag, id) = match raw.strip_prefix('#') {
            Some(t) => (true, t),
            None => (false, raw),
        };
        Ok(Self {
            id: parse_rl(id)?,
            tag,
            required,
        })
    }
}

/// Tag files before resolution, merged across data roots.
#[derive(Debug, Clone, Default)]
pub struct TagFiles {
    pub entries: BTreeMap<String, Vec<TagEntry>>,
}

impl TagFiles {
    /// Adds one tag file's JSON (`{"replace": bool, "values": [...]}`).
    pub fn add_json(&mut self, id: &str, json: &Json) -> Result<(), Error> {
        let values = json
            .get("values")
            .and_then(Json::as_array)
            .ok_or_else(|| Error::Json(format!("{id}: no values")))?;
        let parsed = values
            .iter()
            .map(TagEntry::parse)
            .collect::<Result<Vec<_>, _>>()?;
        let list = self.entries.entry(id.to_owned()).or_default();
        if json.get("replace").and_then(Json::as_bool) == Some(true) {
            list.clear();
        }
        list.extend(parsed);
        Ok(())
    }

    /// Adds every block tag under a `data` directory (`<ns>/tags/blocks/**.json`, or
    /// `tags/block` in newer packs). Returns the files that failed to parse.
    pub fn load_data_dir(&mut self, data: &Path) -> Vec<(String, Error)> {
        let mut failed = Vec::new();
        let Ok(namespaces) = std::fs::read_dir(data) else {
            return failed;
        };
        let mut namespaces: Vec<_> = namespaces.flatten().collect();
        namespaces.sort_by_key(|e| e.file_name());
        for ns in namespaces {
            let name = ns.file_name().to_string_lossy().into_owned();
            for sub in ["tags/blocks", "tags/block"] {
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
                    let res = std::fs::read_to_string(p)
                        .map_err(|e| Error::Io(e.to_string()))
                        .and_then(|s| {
                            serde_json::from_str::<Json>(&s).map_err(|e| Error::Json(e.to_string()))
                        })
                        .and_then(|j| self.add_json(&id, &j));
                    if let Err(e) = res {
                        failed.push((id, e));
                    }
                }
            }
        }
        failed
    }

    /// `TagLoader.build`: resolves references depth first. `is_element` says whether a block
    /// id is registered. Returns the tags and, for each dropped tag, its missing references
    /// (`#` marks tags). A reference that closes a cycle counts as missing.
    pub fn resolve(&self, is_element: &dyn Fn(&str) -> bool) -> (Tags, Vec<(String, Vec<String>)>) {
        let mut st = Resolver {
            files: self,
            is_element,
            done: BTreeMap::new(),
            visiting: HashSet::new(),
            failed: Vec::new(),
        };
        for id in self.entries.keys() {
            st.visit(id);
        }
        let tags = st
            .done
            .into_iter()
            .filter_map(|(k, v)| v.map(|v| (k, v)))
            .collect();
        (Tags { tags }, st.failed)
    }
}

struct Resolver<'a> {
    files: &'a TagFiles,
    is_element: &'a dyn Fn(&str) -> bool,
    done: BTreeMap<String, Option<Vec<String>>>,
    visiting: HashSet<String>,
    failed: Vec<(String, Vec<String>)>,
}

impl Resolver<'_> {
    fn visit(&mut self, id: &str) {
        if self.done.contains_key(id) || !self.visiting.insert(id.to_owned()) {
            return;
        }
        let entries = &self.files.entries[id];
        for e in entries.iter().filter(|e| e.tag) {
            if self.files.entries.contains_key(&e.id) {
                self.visit(&e.id);
            }
        }
        let mut values: Vec<String> = Vec::new();
        let mut missing = Vec::new();
        for e in entries {
            if e.tag {
                match self.done.get(&e.id) {
                    Some(Some(vals)) => {
                        for v in vals {
                            if !values.contains(v) {
                                values.push(v.clone());
                            }
                        }
                    }
                    _ if e.required => missing.push(format!("#{}", e.id)),
                    _ => {}
                }
            } else if (self.is_element)(&e.id) {
                if !values.contains(&e.id) {
                    values.push(e.id.clone());
                }
            } else if e.required {
                missing.push(e.id.clone());
            }
        }
        self.visiting.remove(id);
        if missing.is_empty() {
            self.done.insert(id.to_owned(), Some(values));
        } else {
            self.failed.push((id.to_owned(), missing));
            self.done.insert(id.to_owned(), None);
        }
    }
}

/// Resolved block tags: tag id → blocks in insertion order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tags {
    pub tags: BTreeMap<String, Vec<String>>,
}

impl Tags {
    pub fn get(&self, tag: &str) -> &[String] {
        self.tags.get(tag).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn contains(&self, tag: &str, block: &str) -> bool {
        self.get(tag).iter().any(|b| b == block)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resolves_like_tag_loader() {
        let mut f = TagFiles::default();
        f.add_json("a:base", &json!({"values": ["stone", "minecraft:dirt"]}))
            .unwrap();
        f.add_json("a:top", &json!({"values": ["#a:base", "a:x", "stone"]}))
            .unwrap();
        f.add_json("a:opt", &json!({"values": [{"id": "#a:nope", "required": false}, {"id": "a:gone", "required": false}, "a:x"]}))
            .unwrap();
        f.add_json("a:broken", &json!({"values": ["#a:nope", "a:x"]}))
            .unwrap();
        f.add_json("a:on_broken", &json!({"values": ["#a:broken"]}))
            .unwrap();
        f.add_json("a:cyc1", &json!({"values": ["#a:cyc2"]}))
            .unwrap();
        f.add_json("a:cyc2", &json!({"values": ["#a:cyc1"]}))
            .unwrap();
        // a second pack adds, a third replaces
        f.add_json("a:r", &json!({"values": ["a:x"]})).unwrap();
        f.add_json("a:r", &json!({"values": ["stone"]})).unwrap();
        f.add_json("a:q", &json!({"values": ["a:x"]})).unwrap();
        f.add_json("a:q", &json!({"replace": true, "values": ["stone"]}))
            .unwrap();
        let (tags, failed) = f.resolve(&|b| b != "a:gone");
        assert_eq!(
            tags.get("a:top"),
            ["minecraft:stone", "minecraft:dirt", "a:x"]
        );
        assert_eq!(tags.get("a:opt"), ["a:x"]);
        assert_eq!(tags.get("a:r"), ["a:x", "minecraft:stone"]);
        assert_eq!(tags.get("a:q"), ["minecraft:stone"]);
        assert!(tags.get("a:broken").is_empty());
        let failed: BTreeMap<_, _> = failed.into_iter().collect();
        assert_eq!(failed["a:broken"], vec!["#a:nope".to_owned()]);
        assert_eq!(failed["a:on_broken"], vec!["#a:broken".to_owned()]);
        assert!(failed.contains_key("a:cyc1") || failed.contains_key("a:cyc2"));
        assert!(tags.contains("a:top", "a:x"));
        assert!(f.add_json("a:bad", &json!({"values": [3]})).is_err());
    }
}
