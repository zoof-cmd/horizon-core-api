//! Persist university research on the colony's 500-tick pass.
use mod_api::{Compound, LevelRef, ServerHost, Tag};
use minecolonies_research::GlobalResearchTree;

fn universities(colony: &Compound) -> Result<Vec<usize>, &'static str> {
    let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { return Ok(Vec::new()) };
    let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else { return Ok(Vec::new()) };
    let citizens = match colony.get(&"citizens".into()) {
        None => Vec::new(),
        Some(Tag::List(values)) => values.iter().map(|value| match value {
            Tag::Compound(citizen) => match citizen.get(&"id".into()) {
                Some(Tag::Int(id)) => Ok(*id),
                _ => Err("invalid citizen id"),
            },
            _ => Err("invalid citizen"),
        }).collect::<Result<Vec<_>, _>>()?,
        _ => return Err("invalid citizens"),
    };
    let mut counts = Vec::new();
    for value in buildings {
        let Tag::Compound(building) = value else { return Err("invalid building") };
        if !matches!(building.get(&"type".into()), Some(Tag::String(id)) if id.to_string_lossy() == "minecolonies:university") {
            continue;
        }
        let module = match building.get(&"building_modules".into()) {
            Some(Tag::Compound(modules)) => match modules.get(&"university_work".into()) {
                Some(Tag::Compound(module)) => module,
                None => building,
                _ => return Err("invalid university module"),
            },
            None => building,
            _ => return Err("invalid building modules"),
        };
        let count = match module.get(&"residents".into()) {
            Some(Tag::IntArray(ids)) => ids.iter().filter(|id| citizens.contains(id)).count(),
            None => 0,
            _ => return Err("invalid university residents"),
        };
        counts.push(count);
    }
    Ok(counts)
}

fn advance_colony(colony: &mut Compound, global: &GlobalResearchTree) -> Result<bool, String> {
    let counts = universities(colony).map_err(str::to_owned)?;
    if !counts.iter().any(|count| *count > 0) { return Ok(false); }
    let Some(Tag::Compound(original)) = colony.get(&"research".into()) else { return Ok(false) };
    let mut current = original.clone();
    for count in counts {
        if count > 0 {
            (current, _, _) = crate::research_nbt::advance(global, &current, count)?;
        }
    }
    if &current == original { return Ok(false); }
    colony.insert("research".into(), Tag::Compound(current));
    Ok(true)
}

/// Rebuild modifiers from completed saved research rather than saving a second copy.
pub(crate) fn effect_strength(colony: &Compound, effect: &str) -> Option<f64> {
    let global = crate::research_data::research()?;
    let empty = Compound::new();
    let saved = match colony.get(&"research".into()) {
        None => &empty,
        Some(Tag::Compound(saved)) => saved,
        _ => return None,
    };
    let state = crate::research_nbt::load_tree(&global, saved).ok()?;
    Some(state.effects.strength(effect))
}

pub(crate) fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    if level.dimension().id(host).as_deref() != Some(host.dimension()) { return; }
    if !level.game_time(host).is_some_and(|time| time % 500 == 0) { return; }
    let Some(global) = crate::research_data::research() else { return };
    let Ok(mut manager) = crate::colony_manager::read_level(host) else { return };
    let mut changed = false;
    for colony in &mut manager.colonies {
        match advance_colony(colony, &global) {
            Ok(updated) => changed |= updated,
            Err(error) => eprintln!("minecolonies: research not advanced: {error}"),
        }
    }
    if changed {
        if let Err(error) = crate::colony_manager::write_level(host, manager.clone()) {
            eprintln!("minecolonies: failed to persist research: {error:?}");
            return;
        }
    }
    let dimension = host.dimension().to_owned();
    for colony in &manager.colonies {
        crate::citizens::apply_colony_research(host, &dimension, colony);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_assigned_researchers_and_rejects_bad_data() {
        let colony: Compound = [
            ("citizens".into(), Tag::List(vec![Tag::Compound([("id".into(), Tag::Int(3))].into())])),
            ("buildingManager".into(), Tag::Compound([("buildings".into(), Tag::List(vec![
                Tag::Compound([
                    ("type".into(), Tag::String("minecolonies:university".into())),
                    ("building_modules".into(), Tag::Compound([("university_work".into(),
                        Tag::Compound([("residents".into(), Tag::IntArray(vec![3, 7]))].into())
                    )].into())),
                ].into()),
            ]))].into())),
        ].into();
        assert_eq!(universities(&colony), Ok(vec![1]));
    }
    #[test]
    fn colony_pass_advances_and_persists_research_without_losing_fields() {
        use minecolonies_research::{LocalResearch, ResearchState};
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:civil".into(), serde_json::json!({"branch-name":"civil"}));
        files.insert("minecolonies:civil/a".into(), serde_json::json!({"branch":"minecolonies:civil","researchLevel":1}));
        let global = GlobalResearchTree::from_json(&files);
        let record = crate::research_nbt::write_record(&LocalResearch {
            id: "minecolonies:civil/a".into(), branch: "minecolonies:civil".into(),
            depth: 1, progress: 1, state: ResearchState::InProgress,
        }, None).unwrap();
        let mut colony: Compound = [
            ("citizens".into(), Tag::List(vec![Tag::Compound([("id".into(), Tag::Int(3))].into())])),
            ("buildingManager".into(), Tag::Compound([("buildings".into(), Tag::List(vec![
                Tag::Compound([
                    ("type".into(), Tag::String("minecolonies:university".into())),
                    ("building_modules".into(), Tag::Compound([("university_work".into(),
                        Tag::Compound([("residents".into(), Tag::IntArray(vec![3]))].into())
                    )].into())),
                ].into()),
            ]))].into())),
            ("research".into(), Tag::Compound([
                ("researchTree".into(), Tag::List(vec![Tag::Compound(record)])),
                ("other".into(), Tag::Int(7)),
            ].into())),
        ].into();
        assert!(advance_colony(&mut colony, &global).unwrap());
        let Some(Tag::Compound(saved)) = colony.get(&"research".into()) else { panic!() };
        assert_eq!(saved.get(&"other".into()), Some(&Tag::Int(7)));
        let research = crate::research_nbt::load_tree(&global, saved).unwrap();
        assert_eq!(research.get("minecolonies:civil", "minecolonies:civil/a").unwrap().progress, 2);
    }
}
