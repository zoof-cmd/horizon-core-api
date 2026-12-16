//! Colony modifiers derived from the current datapack and saved research tree.
use std::collections::BTreeMap;
use minecolonies_research::GlobalResearchTree;
use mod_api::{Compound, ServerHost, Tag};

/// Snapshot every currently registered effect, including zero-valued effects
/// without a completed research. Values are recalculated after datapack reloads.
pub fn snapshot(host: &mut dyn ServerHost, colony_id: i32) -> Result<BTreeMap<String, f64>, String> {
    let global = crate::research_data::research().ok_or("research data not loaded")?;
    let manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let mut colonies = manager.colonies.iter().filter(|c| {
        matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id)
    });
    let colony = colonies.next().ok_or("colony not found")?;
    if colonies.next().is_some() { return Err("duplicate colony id".into()); }
    values(&global, colony)
}

/// Resolve one registered modifier. `None` means the effect is not registered.
pub fn strength(host: &mut dyn ServerHost, colony_id: i32, effect: &str) -> Result<Option<f64>, String> {
    Ok(snapshot(host, colony_id)?.get(effect).copied())
}

/// Java's getEffectStrength returns zero even for an unregistered effect.
/// Do not conflate this with a failure to load the colony or its research.
pub fn strength_or_zero(host: &mut dyn ServerHost, colony_id: i32, effect: &str) -> Result<f64, String> {
    Ok(strength_from_snapshot(&snapshot(host, colony_id)?, effect))
}

pub(crate) fn for_colony(colony: &Compound) -> Result<BTreeMap<String, f64>, String> {
    let global = crate::research_data::research().ok_or("research data not loaded")?;
    values(&global, colony)
}

fn strength_from_snapshot(snapshot: &BTreeMap<String, f64>, effect: &str) -> f64 {
    snapshot.get(effect).copied().unwrap_or(0.0)
}

fn values(global: &GlobalResearchTree, colony: &Compound) -> Result<BTreeMap<String, f64>, String> {
    let empty = Compound::new();
    let saved = match colony.get(&"research".into()) {
        Some(Tag::Compound(data)) => data,
        None => &empty,
        _ => return Err("invalid colony research".into()),
    };
    let model = crate::research_nbt::load_tree(global, saved)?;
    Ok(global.effect_categories.keys().map(|id| (id.clone(), model.effects.strength(id))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_research::{LocalResearch, ResearchState};

    #[test]
    fn registers_all_categories_and_uses_strongest_completed_effect() {
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:effects/speed".into(), serde_json::json!({"effect":true,"levels":[0.1,0.5]}));
        files.insert("minecolonies:effects/unused".into(), serde_json::json!({"effect":true}));
        files.insert("minecolonies:civil".into(), serde_json::json!({"branch-name":"civil"}));
        for (name, level) in [("a", 1), ("b", 2)] {
            files.insert(format!("minecolonies:civil/{name}"), serde_json::json!({
                "branch":"minecolonies:civil", "researchLevel":1,
                "effects":[{"id":"minecolonies:effects/speed","level":level}]
            }));
        }
        let global = GlobalResearchTree::from_json(&files);
        let records = ["a", "b"].into_iter().map(|name| {
            let r = LocalResearch { id: format!("minecolonies:civil/{name}"), branch:"minecolonies:civil".into(),
                depth:1, progress:1, state:ResearchState::Finished };
            Tag::Compound(crate::research_nbt::write_record(&r, None).unwrap())
        }).collect();
        let colony: Compound = [("research".into(), Tag::Compound([
            ("researchTree".into(), Tag::List(records)),
        ].into()))].into();
        let values = values(&global, &colony).unwrap();
        assert_eq!(values.get("minecolonies:effects/speed"), Some(&0.5));
        assert_eq!(values.get("minecolonies:effects/unused"), Some(&0.0));
        assert_eq!(strength_from_snapshot(&values, "minecolonies:effects/speed"), 0.5);
        assert_eq!(strength_from_snapshot(&values, "minecolonies:effects/unused"), 0.0);
        assert_eq!(strength_from_snapshot(&values, "minecolonies:effects/absent"), 0.0);
    }
    #[test]
    fn malformed_research_is_not_treated_as_zero_modifiers() {
        let global = GlobalResearchTree::from_json(&Default::default());
        let colony: Compound = [("research".into(), Tag::Int(1))].into();
        assert!(values(&global, &colony).is_err());
    }
}
