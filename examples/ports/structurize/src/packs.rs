//! Server pack registry backed by the selected datapack resources.
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, RwLock};

use mod_api::{
    FileToIdConverter, Identifier, ReloadApply, ReloadResourceError, ServerReloadContext,
    ServerReloadListener,
};
use structurize_packs::{PACK_FORMAT, PackMeta, StructurePacks};

type Files = BTreeMap<(String, String), Vec<u8>>;

#[derive(Default)]
pub(crate) struct ResourcePacks {
    pub registry: StructurePacks,
    files: Files,
    roots: BTreeMap<String, (String, String)>,
    paths: BTreeMap<String, Vec<String>>,
}

impl ResourcePacks {
    fn load(files: Files, mods: &[String]) -> Self {
        let mut result = Self::default();
        for ((namespace, path), bytes) in &files {
            let Some(root) = path.strip_suffix("/pack.json") else {
                continue;
            };
            let mut components = root.split('/');
            let (Some(owner), Some(pack_dir), None) =
                (components.next(), components.next(), components.next())
            else {
                continue;
            };
            if owner != namespace || pack_dir.is_empty() {
                continue;
            }
            let parsed = serde_json::from_slice(bytes)
                .map_err(|e| e.to_string())
                .and_then(|json| {
                    PackMeta::from_json(&json, Path::new(root), owner).map_err(|e| e.to_string())
                });
            let mut meta = match parsed {
                Ok(meta) => meta,
                Err(err) => {
                    eprintln!("structurize: invalid pack {namespace}:{path}: {err}");
                    continue;
                }
            };
            if meta.pack_format != PACK_FORMAT || meta.mods.iter().any(|id| !mods.contains(id)) {
                eprintln!(
                    "structurize: unsupported format or missing mod for pack {}",
                    meta.name
                );
                continue;
            }
            meta.immutable = true;
            result
                .roots
                .insert(meta.name.clone(), (namespace.clone(), root.into()));
            result.registry.packs.insert(meta.name.clone(), meta);
        }
        result.files = files;
        result.paths = result
            .roots
            .keys()
            .map(|name| {
                let (namespace, root) = &result.roots[name];
                let prefix = format!("{root}/");
                let paths = result
                    .files
                    .keys()
                    .filter_map(|(ns, path)| {
                        if ns != namespace {
                            return None;
                        }
                        let sub = path.strip_prefix(&prefix)?;
                        result.blueprint_data(name, sub).map(|_| sub.to_owned())
                    })
                    .collect();
                (name.clone(), paths)
            })
            .collect();
        result
    }

    /// Read a pack-relative blueprint without permitting a path outside its root.
    pub(crate) fn blueprint_data(&self, pack: &str, sub: &str) -> Option<&[u8]> {
        if structurize_packs::safe_pack_name(pack).is_empty()
            || !sub.ends_with(".blueprint")
            || sub
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
            || sub.contains('\\')
        {
            return None;
        }
        let (namespace, root) = self.roots.get(pack)?;
        self.files
            .get(&(namespace.clone(), format!("{root}/{sub}")))
            .map(Vec::as_slice)
    }

    pub(crate) fn blueprint(
        &self,
        pack: &str,
        sub: &str,
    ) -> Option<structurize_blueprint::Blueprint> {
        structurize_blueprint::Blueprint::from_bytes(self.blueprint_data(pack, sub)?).ok()
    }

    /// Server-owned paths, sorted and relative to the selected pack root.
    pub(crate) fn blueprint_paths(&self, pack: &str) -> &[String] {
        self.paths.get(pack).map_or(&[], Vec::as_slice)
    }
}

static MODS: RwLock<Vec<String>> = RwLock::new(Vec::new());
static PACKS: RwLock<Option<Arc<ResourcePacks>>> = RwLock::new(None);

pub(crate) fn set_mods(mods: Vec<String>) {
    *MODS.write().unwrap_or_else(|e| e.into_inner()) = mods;
}

pub(crate) fn snapshot() -> Option<Arc<ResourcePacks>> {
    PACKS.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub(crate) fn clear() {
    *PACKS.write().unwrap_or_else(|e| e.into_inner()) = None;
}

struct Loader {
    mods: Vec<String>,
}
impl ServerReloadListener for Loader {
    fn prepare(
        &self,
        context: &ServerReloadContext,
    ) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let files = context
            .list()
            .map(|id| {
                let bytes = context.read(id).ok_or_else(|| {
                    ReloadResourceError::from((id.clone(), "listed resource disappeared".into()))
                })?;
                Ok((
                    (id.namespace().to_owned(), id.path().to_owned()),
                    bytes.to_vec(),
                ))
            })
            .collect::<Result<_, ReloadResourceError>>()?;
        let packs = Arc::new(ResourcePacks::load(files, &self.mods));
        Ok(<dyn ReloadApply>::new(move || {
            *PACKS.write().unwrap_or_else(|e| e.into_inner()) = Some(packs);
        }))
    }
}

pub(crate) fn register(event: &mut mod_api::AddServerReloadListenersEvent<'_>) {
    let mods = MODS.read().unwrap_or_else(|e| e.into_inner()).clone();
    event
        .listeners
        .add_listener(
            Identifier::parse("structurize:structure_packs").unwrap(),
            FileToIdConverter::new("blueprints", "").unwrap(),
            Arc::new(Loader { mods }),
        )
        .expect("unique structure pack listener");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(name: &str, required: &str) -> Vec<u8> {
        format!(r#"{{"name":"{name}","icon":"i","authors":[],"desc":"","mods":["{required}"],"version":1,"pack-format":1}}"#).into_bytes()
    }

    #[test]
    fn lists_only_blueprints_beneath_the_selected_pack() {
        let files: Files = [
            (
                ("minecolonies".into(), "minecolonies/oak/pack.json".into()),
                sample("Oak", "minecolonies"),
            ),
            (
                (
                    "minecolonies".into(),
                    "minecolonies/oak/huts/builder1.blueprint".into(),
                ),
                vec![1],
            ),
            (
                (
                    "minecolonies".into(),
                    "minecolonies/oak/huts/builder2.blueprint".into(),
                ),
                vec![2],
            ),
            (
                (
                    "minecolonies".into(),
                    "minecolonies/oak/huts/info.json".into(),
                ),
                vec![3],
            ),
            (
                (
                    "minecolonies".into(),
                    "minecolonies/other/secret.blueprint".into(),
                ),
                vec![4],
            ),
        ]
        .into();
        let packs = ResourcePacks::load(files, &["minecolonies".into()]);
        assert_eq!(
            packs.blueprint_paths("Oak"),
            vec!["huts/builder1.blueprint", "huts/builder2.blueprint"]
        );
        assert!(packs.blueprint_paths("Unknown").is_empty());
    }

    #[test]
    fn discovers_packs_and_reads_only_safe_paths() {
        let mut files = Files::new();
        files.insert(
            ("minecolonies".into(), "minecolonies/oak/pack.json".into()),
            sample("Oak", "minecolonies"),
        );
        let blueprint = structurize_blueprint::Blueprint::new(2, 1, 3)
            .to_bytes()
            .unwrap();
        files.insert(
            (
                "minecolonies".into(),
                "minecolonies/oak/huts/a.blueprint".into(),
            ),
            blueprint.clone(),
        );
        files.insert(
            ("minecolonies".into(), "minecolonies/other/pack.json".into()),
            sample("Missing", "absent"),
        );
        let packs = ResourcePacks::load(files, &["minecolonies".into()]);
        assert!(packs.registry.has_pack("Oak"));
        assert!(!packs.registry.has_pack("Missing"));
        assert!(packs.registry.get("Oak").unwrap().immutable);
        assert_eq!(
            packs.blueprint_data("Oak", "huts/a.blueprint"),
            Some(blueprint.as_slice())
        );
        assert_eq!(
            packs.blueprint("Oak", "huts/a.blueprint").unwrap().size(),
            (2, 1, 3)
        );
        assert_eq!(packs.blueprint_data("Oak", "../other/a.blueprint"), None);
        assert_eq!(packs.blueprint_data("Oak", "/huts/a.blueprint"), None);
    }

    #[test]
    fn fresh_snapshot_drops_removed_and_invalid_packs() {
        let key = ("minecolonies".into(), "minecolonies/oak/pack.json".into());
        let original = ResourcePacks::load(
            Files::from([(key.clone(), sample("Oak", "minecolonies"))]),
            &["minecolonies".into()],
        );
        let next = ResourcePacks::load(
            Files::from([(key, b"invalid".to_vec())]),
            &["minecolonies".into()],
        );
        assert!(original.registry.has_pack("Oak"));
        assert!(!next.registry.has_pack("Oak"));
    }

    #[test]
    fn wrong_format_and_wrong_owner_do_not_register() {
        let bad_format = String::from_utf8(sample("Newer", "minecolonies"))
            .unwrap()
            .replace("\"pack-format\":1", "\"pack-format\":2")
            .into_bytes();
        let files = Files::from([
            (
                ("minecolonies".into(), "minecolonies/new/pack.json".into()),
                bad_format,
            ),
            (
                ("minecolonies".into(), "other/oak/pack.json".into()),
                sample("Wrong owner", "minecolonies"),
            ),
        ]);
        let packs = ResourcePacks::load(files, &["minecolonies".into()]);
        assert!(packs.registry.packs.is_empty());
    }

    #[test]
    fn later_pack_name_replaces_both_metadata_and_files() {
        let files = Files::from([
            (
                ("minecolonies".into(), "minecolonies/a/pack.json".into()),
                sample("Oak", "minecolonies"),
            ),
            (
                ("minecolonies".into(), "minecolonies/b/pack.json".into()),
                sample("Oak", "minecolonies"),
            ),
            (
                ("minecolonies".into(), "minecolonies/a/hut.blueprint".into()),
                vec![1],
            ),
            (
                ("minecolonies".into(), "minecolonies/b/hut.blueprint".into()),
                vec![2],
            ),
        ]);
        let packs = ResourcePacks::load(files, &["minecolonies".into()]);
        assert_eq!(
            packs.registry.get("Oak").unwrap().root,
            Path::new("minecolonies/b")
        );
        assert_eq!(packs.blueprint_data("Oak", "hut.blueprint"), Some(&[2][..]));
    }
}
