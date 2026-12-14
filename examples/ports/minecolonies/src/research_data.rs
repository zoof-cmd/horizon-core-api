//! Datapack research and quest snapshots, published only after successful reload preparation.
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};
use mod_api::{FileToIdConverter, Identifier, ReloadApply, ReloadResourceError, ServerReloadContext, ServerReloadListener};
use serde_json::Value;

static RESEARCH: RwLock<Option<Arc<minecolonies_research::GlobalResearchTree>>> = RwLock::new(None);
static QUESTS: RwLock<Option<Arc<minecolonies_quests::QuestRegistry>>> = RwLock::new(None);

pub(crate) fn research() -> Option<Arc<minecolonies_research::GlobalResearchTree>> {
    RESEARCH.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub(crate) fn quests() -> Option<Arc<minecolonies_quests::QuestRegistry>> {
    QUESTS.read().unwrap_or_else(|e| e.into_inner()).clone()
}

fn parse_files<'a>(files: impl Iterator<Item = (String, &'a [u8])>) -> BTreeMap<String, Value> {
    let mut parsed = BTreeMap::new();
    for (id, bytes) in files {
        match serde_json::from_slice(bytes) {
            Ok(value) => { parsed.insert(id, value); }
            Err(error) => eprintln!("minecolonies: invalid datapack JSON {id}: {error}"),
        }
    }
    parsed
}

enum Kind { Research, Quests }
struct Loader(Kind);
impl ServerReloadListener for Loader {
    fn prepare(&self, context: &ServerReloadContext) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let mut files = Vec::new();
        for id in context.list() {
            let bytes = context.read(id).ok_or_else(|| {
                ReloadResourceError::from((id.clone(), "listed resource disappeared".into()))
            })?;
            files.push((id.to_string(), bytes));
        }
        let files = parse_files(files.into_iter());
        Ok(match self.0 {
            Kind::Research => {
                let value = Arc::new(minecolonies_research::GlobalResearchTree::from_json(&files));
                <dyn ReloadApply>::new(move || {
                    *RESEARCH.write().unwrap_or_else(|e| e.into_inner()) = Some(value);
                })
            }
            Kind::Quests => {
                let value = Arc::new(minecolonies_quests::QuestRegistry::from_json(&files));
                <dyn ReloadApply>::new(move || {
                    *QUESTS.write().unwrap_or_else(|e| e.into_inner()) = Some(value);
                })
            }
        })
    }
}

pub(crate) fn register(event: &mut mod_api::AddServerReloadListenersEvent<'_>) {
    for (id, folder, kind) in [
        ("minecolonies:researches", "researches", Kind::Research),
        ("minecolonies:quests", "colony/quests", Kind::Quests),
    ] {
        event.listeners.add_listener(
            Identifier::parse(id).expect("valid listener id"),
            FileToIdConverter::json(folder).expect("valid datapack directory"),
            Arc::new(Loader(kind)),
        ).expect("unique MineColonies reload listener");
    }
}

pub(crate) fn clear() {
    *RESEARCH.write().unwrap_or_else(|e| e.into_inner()) = None;
    *QUESTS.write().unwrap_or_else(|e| e.into_inner()) = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_json_is_skipped_without_hiding_other_resources() {
        let files = parse_files([
            ("minecolonies:bad".to_owned(), &b"{"[..]),
            ("other:branch".to_owned(), &b"{\"branch-name\":\"test\"}"[..]),
        ].into_iter());
        assert_eq!(files.len(), 1);
        assert_eq!(files["other:branch"]["branch-name"], "test");
    }
}
