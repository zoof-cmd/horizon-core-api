//! Persist university research on the colony's 500-tick pass.
use mod_api::{Compound, LevelRef, ServerHost, Tag};
use minecolonies_research::GlobalResearchTree;

fn building_levels(colony: &Compound) -> Result<Vec<(String, u32)>, String> {
    let manager = match colony.get(&"buildingManager".into()) {
        None => return Ok(Vec::new()),
        Some(Tag::Compound(manager)) => manager,
        _ => return Err("invalid building manager".into()),
    };
    let buildings = match manager.get(&"buildings".into()) {
        None => return Ok(Vec::new()),
        Some(Tag::List(buildings)) => buildings,
        _ => return Err("invalid buildings".into()),
    };
    buildings.iter().map(|entry| {
        let Tag::Compound(building) = entry else { return Err("invalid building".into()) };
        let Some(Tag::String(kind)) = building.get(&"type".into()) else { return Err("missing building type".into()) };
        let level = match building.get(&"schematicLevel".into()).or_else(|| building.get(&"buildingLevel".into()))
            .or_else(|| building.get(&"level".into())) {
            None => 0,
            Some(Tag::Int(value)) if *value >= 0 => *value as u32,
            _ => return Err("invalid building level".into()),
        };
        Ok((kind.to_string_lossy(), level))
    }).collect()
}

/// Cost-free instant autostarts can be applied without a player or side effects.
/// TODO(Port) group 6: perform this at Java's load/building-completion hooks,
/// announce costful researches once per load and handle non-instant/creative starts.
fn autostart_instant(colony: &mut Compound, global: &GlobalResearchTree) -> Result<bool, String> {
    use minecolonies_research::{BranchType, ColonyResearch, LocalResearch, ResearchState};
    let levels = building_levels(colony)?;
    let empty = Compound::new();
    let original = match colony.get(&"research".into()) {
        None => &empty,
        Some(Tag::Compound(saved)) => saved,
        _ => return Err("invalid colony research".into()),
    };
    let mut model = crate::research_nbt::load_tree(global, original)?;
    let mut changed = false;
    for id in &global.autostart {
        let Some(research) = global.find(id) else { continue };
        if !research.instant || !research.costs.is_empty() || model.get(&research.branch, id).is_some() {
            continue;
        }
        if !research.requirements.iter().all(|req| model.requirement_met(global, &levels, req)) {
            continue;
        }
        let Some(branch) = global.branch(&research.branch) else { continue };
        if branch.kind != BranchType::Unlockables && ColonyResearch::university_level(&levels) < research.depth {
            continue;
        }
        model.add(LocalResearch { id: id.clone(), branch: research.branch.clone(), depth: research.depth,
            progress: global.base_time(research), state: ResearchState::Finished });
        changed = true;
    }
    if changed {
        model.recompute_effects(global);
        let saved = crate::research_nbt::save_tree(&model, original)?;
        colony.insert("research".into(), Tag::Compound(saved));
    }
    Ok(changed)
}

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
    let mut updated = colony.clone();
    let autostarted = autostart_instant(&mut updated, global)?;
    let counts = universities(&updated).map_err(str::to_owned)?;
    if !counts.iter().any(|count| *count > 0) {
        if autostarted { *colony = updated; }
        return Ok(autostarted);
    }
    let Some(Tag::Compound(original)) = updated.get(&"research".into()) else { return Ok(false) };
    let mut current = original.clone();
    for count in counts {
        if count > 0 {
            (current, _, _) = crate::research_nbt::advance(global, &current, count)?;
        }
    }
    let progressed = &current != original;
    if progressed { updated.insert("research".into(), Tag::Compound(current)); }
    if progressed || autostarted { *colony = updated; }
    Ok(progressed || autostarted)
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
    fn building_levels_accepts_legacy_key_and_prefers_schematic() {
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![
                Tag::Compound([("type".into(), Tag::String("minecolonies:university".into())),
                    ("buildingLevel".into(), Tag::Int(2))].into()),
                Tag::Compound([("type".into(), Tag::String("minecolonies:residence".into())),
                    ("buildingLevel".into(), Tag::Int(4)), ("schematicLevel".into(), Tag::Int(3))].into()),
            ])),
        ].into()))].into();
        assert_eq!(building_levels(&colony).unwrap(), vec![
            ("minecolonies:university".into(), 2), ("minecolonies:residence".into(), 3),
        ]);
    }

    #[test]
    fn instant_autostart_applies_effect_after_university_is_upgraded() {
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:effects/test".into(), serde_json::json!({"effect":true,"levels":[0.5]}));
        files.insert("minecolonies:civil".into(), serde_json::json!({"branch-name":"civil"}));
        files.insert("minecolonies:civil/a".into(), serde_json::json!({
            "branch":"minecolonies:civil", "researchLevel":1, "autostart":true, "instant":true,
            "effects":[{"id":"minecolonies:effects/test","level":1}]
        }));
        let global = GlobalResearchTree::from_json(&files);
        let mut colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound([
                ("type".into(), Tag::String("minecolonies:university".into())),
                ("schematicLevel".into(), Tag::Int(0)),
            ].into())])),
        ].into()))].into();
        assert!(!advance_colony(&mut colony, &global).unwrap());
        let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else { panic!() };
        let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else { panic!() };
        let Tag::Compound(building) = &mut buildings[0] else { panic!() };
        building.insert("schematicLevel".into(), Tag::Int(1));
        assert!(advance_colony(&mut colony, &global).unwrap());
        let Some(Tag::Compound(saved)) = colony.get(&"research".into()) else { panic!() };
        let model = crate::research_nbt::load_tree(&global, saved).unwrap();
        assert_eq!(model.effects.strength("minecolonies:effects/test"), 0.5);
        assert!(!advance_colony(&mut colony, &global).unwrap());
    }

    #[test]
    fn unlockable_instant_autostarts_without_university_and_invalid_nbt_is_untouched() {
        let mut files = minecolonies_research::global::ResearchJson::new();
        files.insert("minecolonies:effects/test".into(), serde_json::json!({"effect":true}));
        files.insert("minecolonies:unlock".into(), serde_json::json!({"branch-name":"unlock", "branch-type":"unlockables"}));
        files.insert("minecolonies:unlock/a".into(), serde_json::json!({
            "branch":"minecolonies:unlock", "researchLevel":1, "autostart":true, "instant":true,
            "effects":[{"id":"minecolonies:effects/test"}]
        }));
        let global = GlobalResearchTree::from_json(&files);
        let mut colony = Compound::new();
        assert!(advance_colony(&mut colony, &global).unwrap());
        let Some(Tag::Compound(saved)) = colony.get(&"research".into()) else { panic!() };
        let model = crate::research_nbt::load_tree(&global, saved).unwrap();
        assert!(model.is_complete("minecolonies:unlock/a"));
        let mut corrupt: Compound = [("research".into(), Tag::Int(1))].into();
        let original = corrupt.clone();
        assert!(advance_colony(&mut corrupt, &global).is_err());
        assert_eq!(corrupt, original);
    }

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
