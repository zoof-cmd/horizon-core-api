//! Java `StandardFactoryController` / `LocalResearchFactory` records.
use minecolonies_research::{ColonyResearch, EffectManager, GlobalResearchTree, LocalResearch, ResearchState};
use mod_api::{Compound, Tag};

const LOCAL_RESEARCH_ID: i16 = 29;

fn string(data: &Compound, key: &str) -> Result<String, String> {
    match data.get(&key.into()) {
        Some(Tag::String(value)) => value.to_string().map_err(|_| format!("invalid {key}")),
        _ => Err(format!("missing or invalid {key}")),
    }
}
fn number(data: &Compound, key: &str) -> Result<u32, String> {
    match data.get(&key.into()) {
        Some(Tag::Int(value)) if *value >= 0 => Ok(*value as u32),
        _ => Err(format!("missing or invalid {key}")),
    }
}

/// Decode the `NType`/`Data` wrapper used in the colony's `research.researchTree`.
pub(crate) fn read_record(wrapper: &Compound) -> Result<LocalResearch, String> {
    if wrapper.get(&"NType".into()) != Some(&Tag::Short(LOCAL_RESEARCH_ID)) {
        return Err("not a local research factory record".into());
    }
    let Some(Tag::Compound(data)) = wrapper.get(&"Data".into()) else {
        return Err("missing research Data".into());
    };
    let state = match number(data, "state")? {
        0 => ResearchState::NotStarted,
        1 => ResearchState::InProgress,
        2 => ResearchState::Finished,
        _ => return Err("invalid research state".into()),
    };
    Ok(LocalResearch {
        id: string(data, "id")?,
        branch: string(data, "branch")?,
        depth: number(data, "depth")?,
        progress: number(data, "progress")?,
        state,
    })
}

/// Update a prior wrapper in place, retaining fields owned by other mods.
pub(crate) fn write_record(research: &LocalResearch, original: Option<&Compound>) -> Result<Compound, String> {
    let mut wrapper = original.cloned().unwrap_or_default();
    let mut data = match wrapper.get(&"Data".into()) {
        Some(Tag::Compound(data)) => data.clone(),
        None => Compound::new(),
        _ => return Err("invalid research Data".into()),
    };
    let depth = i32::try_from(research.depth).map_err(|_| "research depth overflow")?;
    let progress = i32::try_from(research.progress).map_err(|_| "research progress overflow")?;
    let state = match research.state {
        ResearchState::NotStarted => 0,
        ResearchState::InProgress => 1,
        ResearchState::Finished => 2,
    };
    data.insert("state".into(), Tag::Int(state));
    data.insert("id".into(), Tag::String(research.id.as_str().into()));
    data.insert("branch".into(), Tag::String(research.branch.as_str().into()));
    data.insert("progress".into(), Tag::Int(progress));
    data.insert("depth".into(), Tag::Int(depth));
    wrapper.insert("NType".into(), Tag::Short(LOCAL_RESEARCH_ID));
    wrapper.insert("Data".into(), Tag::Compound(data));
    Ok(wrapper)
}

/// Load the Java `research` compound. Malformed entries are refused, not dropped.
pub(crate) fn load_tree(global: &GlobalResearchTree, research: &Compound) -> Result<ColonyResearch, String> {
    let entries = match research.get(&"researchTree".into()) {
        None => Vec::new(),
        Some(Tag::List(values)) => values.iter().map(|value| match value {
            Tag::Compound(wrapper) => read_record(wrapper),
            _ => Err("invalid researchTree entry".into()),
        }).collect::<Result<Vec<_>, _>>()?,
        _ => return Err("invalid researchTree".into()),
    };
    Ok(ColonyResearch::load(global, entries))
}

fn matches_saved_research(model: &ColonyResearch, old: &LocalResearch, current: &LocalResearch) -> bool {
    if old.id == current.id && old.branch == current.branch { return true; }
    if !old.branch.starts_with("minecraft:") || model.get(&old.branch, &old.id).is_some() { return false; }
    let id_path = old.id.split_once(':').map_or(old.id.as_str(), |(_, path)| path);
    let branch_path = old.branch.split_once(':').map_or(old.branch.as_str(), |(_, path)| path);
    current.id == format!("minecolonies:{id_path}") && current.branch == format!("minecolonies:{branch_path}")
}

/// Save the model into the Java compound, keeping wrapper extensions.
pub(crate) fn save_tree(model: &ColonyResearch, original: &Compound) -> Result<Compound, String> {
    let previous = match original.get(&"researchTree".into()) {
        None => &[][..],
        Some(Tag::List(entries)) => entries.as_slice(),
        _ => return Err("invalid researchTree".into()),
    };
    let previous = previous.iter().map(|entry| match entry {
        Tag::Compound(wrapper) => Ok((read_record(wrapper)?, wrapper)),
        _ => Err("invalid researchTree entry".into()),
    }).collect::<Result<Vec<_>, String>>()?;
    if previous.iter().any(|(old, _)| model.all().filter(|item| matches_saved_research(model, old, item)).count() != 1)
        || model.all().any(|item| previous.iter().filter(|(old, _)| matches_saved_research(model, old, item)).count() > 1) {
        return Err("research migration needs explicit preservation of old records".into());
    }
    let mut entries = Vec::new();
    for item in model.all() {
        let original = previous.iter()
            .find(|(old, _)| matches_saved_research(model, old, item))
            .map(|(_, wrapper)| *wrapper);
        entries.push(Tag::Compound(write_record(item, original)?));
    }
    let mut out = original.clone();
    out.insert("researchTree".into(), Tag::List(entries));
    Ok(out)
}

/// Remove exactly one research record without discarding other NBT.
/// Completed research requires a creative player or a paid reset transaction.
pub(crate) fn reset_research(
    global: &GlobalResearchTree, original: &Compound, branch: &str, id: &str, allow_finished: bool,
) -> Result<Option<Compound>, String> {
    let mut model = load_tree(global, original)?;
    let Some(local) = model.get(branch, id) else { return Ok(None) };
    if local.state != ResearchState::InProgress && !(allow_finished && local.state == ResearchState::Finished) {
        return Ok(None);
    }
    let Some(Tag::List(entries)) = original.get(&"researchTree".into()) else {
        return Err("missing researchTree".into());
    };
    let mut remaining = Vec::with_capacity(entries.len());
    let mut removed = 0;
    for entry in entries {
        let Tag::Compound(wrapper) = entry else { return Err("invalid researchTree entry".into()) };
        let research = read_record(wrapper)?;
        if matches_saved_research(&model, &research, local) {
            removed += 1;
        } else {
            remaining.push(entry.clone());
        }
    }
    if removed != 1 { return Err("ambiguous research record".into()); }
    // TODO(Port) group 6: Java's server reset ignores immutable, whereas
    // ColonyResearch::reset currently enforces the UI's immutable rule.
    if model.reset(global, id).is_err() { return Ok(None); }
    let mut base = original.clone();
    base.insert("researchTree".into(), Tag::List(remaining));
    Ok(Some(save_tree(&model, &base)?))
}

/// Advance a loaded university research step; the caller owns persistence.
pub(crate) fn advance(
    global: &GlobalResearchTree,
    original: &Compound,
    researchers: usize,
) -> Result<(Compound, Vec<String>, EffectManager), String> {
    let mut model = load_tree(global, original)?;
    let finished = model.university_tick(global, researchers);
    let saved = save_tree(&model, original)?;
    Ok((saved, finished, model.effects))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_factory_record_roundtrips_and_preserves_extensions() {
        let research = LocalResearch {
            id: "minecolonies:civil/a".into(), branch: "minecolonies:civil".into(),
            depth: 2, progress: 17, state: ResearchState::InProgress,
        };
        let mut wrapper = write_record(&research, None).unwrap();
        assert_eq!(wrapper.get(&"NType".into()), Some(&Tag::Short(29)));
        wrapper.insert("foreign".into(), Tag::Byte(1));
        let Tag::Compound(data) = wrapper.get_mut(&"Data".into()).unwrap() else { panic!() };
        data.insert("extra".into(), Tag::Int(8));
        assert_eq!(read_record(&wrapper).unwrap(), research);
        assert_eq!(write_record(&research, Some(&wrapper)).unwrap(), wrapper);
    }
    #[test]
    fn rejects_wrong_type_and_overflow_instead_of_truncating() {
        assert!(read_record(&Compound::new()).is_err());
        let research = LocalResearch {
            id: "a:b".into(), branch: "a:c".into(), depth: u32::MAX,
            progress: 0, state: ResearchState::NotStarted,
        };
        assert!(write_record(&research, None).is_err());
    }
    #[test]
    fn colony_tree_load_save_keeps_java_wrappers_and_other_fields() {
        let research = LocalResearch {
            id: "minecolonies:civil/a".into(), branch: "minecolonies:civil".into(),
            depth: 1, progress: 17, state: ResearchState::InProgress,
        };
        let mut record = write_record(&research, None).unwrap();
        record.insert("extension".into(), Tag::Int(9));
        let original: Compound = [
            ("researchTree".into(), Tag::List(vec![Tag::Compound(record)])),
            ("other".into(), Tag::Byte(1)),
        ].into();
        let global = GlobalResearchTree::from_json(&Default::default());
        let model = load_tree(&global, &original).unwrap();
        assert_eq!(save_tree(&model, &original).unwrap(), original);
    }
    #[test]
    fn advance_preserves_factory_record_and_progresses() {
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:civil".into(), serde_json::json!({"branch-name":"civil"}));
        files.insert("minecolonies:civil/a".into(), serde_json::json!({"branch":"minecolonies:civil","researchLevel":1}));
        let global = GlobalResearchTree::from_json(&files);
        let research = LocalResearch {
            id: "minecolonies:civil/a".into(), branch: "minecolonies:civil".into(),
            depth: 1, progress: 1, state: ResearchState::InProgress,
        };
        let original: Compound = [("researchTree".into(), Tag::List(vec![Tag::Compound(write_record(&research, None).unwrap())]))].into();
        let (saved, _, _) = advance(&global, &original, 1).unwrap();
        let loaded = load_tree(&global, &saved).unwrap();
        assert_eq!(loaded.get("minecolonies:civil", "minecolonies:civil/a").unwrap().progress, 2);
    }

    #[test]
    fn cancel_removes_only_one_running_research_and_preserves_extensions() {
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:civil".into(), serde_json::json!({"branch-name":"civil"}));
        for id in ["a", "b"] {
            files.insert(format!("minecolonies:civil/{id}"), serde_json::json!({"branch":"minecolonies:civil","researchLevel":1}));
        }
        let global = GlobalResearchTree::from_json(&files);
        let record = |id: &str, state| write_record(&LocalResearch {
            id: format!("minecolonies:civil/{id}"), branch: "minecolonies:civil".into(),
            depth: 1, progress: 3, state,
        }, None).unwrap();
        let finished = record("b", ResearchState::Finished);
        let running = record("a", ResearchState::InProgress);
        let original: Compound = [
            ("researchTree".into(), Tag::List(vec![Tag::Compound(running.clone()), Tag::Compound(finished.clone())])),
            ("extension".into(), Tag::Int(7)),
        ].into();
        let saved = reset_research(&global, &original, "minecolonies:civil", "minecolonies:civil/a", false).unwrap().unwrap();
        assert_eq!(saved.get(&"researchTree".into()), Some(&Tag::List(vec![Tag::Compound(finished)])));
        assert_eq!(saved.get(&"extension".into()), Some(&Tag::Int(7)));
        assert!(reset_research(&global, &saved, "minecolonies:civil", "minecolonies:civil/b", false).unwrap().is_none());
        let reset = reset_research(&global, &saved, "minecolonies:civil", "minecolonies:civil/b", true).unwrap().unwrap();
        assert_eq!(reset.get(&"researchTree".into()), Some(&Tag::List(vec![])));
        assert_eq!(reset.get(&"extension".into()), Some(&Tag::Int(7)));
        let duplicate: Compound = [("researchTree".into(), Tag::List(vec![Tag::Compound(running.clone()), Tag::Compound(running)]))].into();
        assert!(reset_research(&global, &duplicate, "minecolonies:civil", "minecolonies:civil/a", false).is_err());
    }

    #[test]
    fn migration_keeps_factory_extensions_and_can_cancel_old_namespace() {
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:civil".into(), serde_json::json!({"branch-name":"civil"}));
        files.insert("minecolonies:civil/a".into(), serde_json::json!({"branch":"minecolonies:civil","researchLevel":1}));
        let global = GlobalResearchTree::from_json(&files);
        let mut record = write_record(&LocalResearch {
            id: "minecraft:civil/a".into(), branch: "minecraft:civil".into(),
            depth: 1, progress: 3, state: ResearchState::InProgress,
        }, None).unwrap();
        record.insert("extension".into(), Tag::Int(9));
        let original: Compound = [("researchTree".into(), Tag::List(vec![Tag::Compound(record)]))].into();
        let model = load_tree(&global, &original).unwrap();
        let saved = save_tree(&model, &original).unwrap();
        let Some(Tag::List(entries)) = saved.get(&"researchTree".into()) else { panic!() };
        let Tag::Compound(wrapper) = &entries[0] else { panic!() };
        assert_eq!(wrapper.get(&"extension".into()), Some(&Tag::Int(9)));
        assert_eq!(read_record(wrapper).unwrap().id, "minecolonies:civil/a");
        let reset = reset_research(&global, &original, "minecolonies:civil", "minecolonies:civil/a", false).unwrap().unwrap();
        assert_eq!(reset.get(&"researchTree".into()), Some(&Tag::List(vec![])));
    }

    #[test]
    fn migration_refuses_colliding_old_and_new_records() {
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:civil".into(), serde_json::json!({"branch-name":"civil"}));
        files.insert("minecolonies:civil/a".into(), serde_json::json!({"branch":"minecolonies:civil","researchLevel":1}));
        let global = GlobalResearchTree::from_json(&files);
        let make = |namespace| Tag::Compound(write_record(&LocalResearch {
            id: format!("{namespace}:civil/a"), branch: format!("{namespace}:civil"),
            depth: 1, progress: 1, state: ResearchState::InProgress,
        }, None).unwrap());
        let original: Compound = [("researchTree".into(), Tag::List(vec![make("minecraft"), make("minecolonies")]))].into();
        let model = load_tree(&global, &original).unwrap();
        assert!(save_tree(&model, &original).is_err());
        assert!(reset_research(&global, &original, "minecolonies:civil", "minecolonies:civil/a", false).is_err());
    }
}
