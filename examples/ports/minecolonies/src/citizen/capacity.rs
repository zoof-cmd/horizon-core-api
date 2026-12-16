//! Pure calculation from `CitizenManager.calculateMaxCitizens`.
//! The building-manager adapter still needs to supply the live modules.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Housing {
    /// A bed module and a work-at-home module on the same building.
    WorkAtHome { assigned: i32, module_max: i32 },
    Living { assigned: i32, module_max: i32, locked: bool },
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Building {
    pub level: i32,
    pub housing: Housing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Capacity {
    pub current: i32,
    pub potential: i32,
}

/// `research_effect` is None if the global research tree has no citizen cap
/// effect, not merely if the colony's effect strength is zero.
pub(crate) fn calculate(buildings: &[Building], config_cap: i32, research_effect: Option<f64>) -> Capacity {
    let mut current: i32 = 0;
    let mut potential: i32 = 0;
    for building in buildings.iter().filter(|b| b.level > 0) {
        match building.housing {
            Housing::WorkAtHome { assigned, module_max } => {
                current = current.wrapping_add(assigned);
                potential = potential.wrapping_add(module_max.wrapping_sub(assigned));
            }
            Housing::Living { assigned, module_max, locked } => {
                current = current.wrapping_add(if locked { assigned } else { module_max });
            }
            Housing::Other => {}
        }
    }
    potential = potential.wrapping_add(current);
    let research_cap = research_effect.map_or(config_cap, |effect|
        25_i32.max(effect as i32).min(config_cap));
    let cap = |value: i32| value.min(research_cap.min(config_cap)).max(1);
    Capacity { current: cap(current), potential: cap(potential) }
}

/// Rehydrate the building modules needed by `CitizenManager.calculateMaxCitizens`.
pub(crate) fn for_colony(colony: &mod_api::Compound) -> Option<Capacity> {
    let effects = crate::research_effects::for_colony(colony).ok()?;
    from_buildings(colony, effects.get("minecolonies:effects/citizencapaddition").copied())
}

fn from_buildings(colony: &mod_api::Compound, effect: Option<f64>) -> Option<Capacity> {
    use minecolonies_colony::buildings::{Building as ColonyBuilding, BuildingManager, BuildingRegistry, HiringMode};
    use minecolonies_colony::population::{Population, living_module};
    use mod_api::Tag;
    let manager = match colony.get(&"buildingManager".into()) {
        None => return Some(Capacity { current: 1, potential: 1 }),
        Some(Tag::Compound(manager)) => manager,
        _ => return None,
    };
    let entries = match manager.get(&"buildings".into()) {
        None => return Some(Capacity { current: 1, potential: 1 }),
        Some(Tag::List(entries)) => entries,
        _ => return None,
    };
    let registry = BuildingRegistry::minecolonies();
    let mut buildings = BuildingManager::default();
    for entry in entries {
        let Tag::Compound(data) = entry else { return None };
        let Some(Tag::String(kind)) = data.get(&"type".into()) else { return None };
        let Some(Tag::Compound(pos)) = data.get(&"location".into()) else { return None };
        let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) =
            (pos.get(&"x".into()), pos.get(&"y".into()), pos.get(&"z".into())) else { return None };
        let kind = kind.to_string_lossy();
        registry.get(&kind)?;
        let mut building = ColonyBuilding::new(&kind, [*x, *y, *z], "", "");
        building.level = match data.get(&"schematicLevel".into()).or_else(|| data.get(&"buildingLevel".into()))
            .or_else(|| data.get(&"level".into())) {
            None => 0, Some(Tag::Int(value)) => *value, _ => return None,
        };
        if let Some(key) = living_module(&registry, &building) {
            let living = super::housing::read(data, key)?;
            building.assigned.insert(key.to_owned(), living.residents);
            building.hiring_modes.insert(key.to_owned(), *HiringMode::ALL.get(living.hiring_mode as usize)?);
        }
        for (module, _) in registry.workers(&kind) {
            building.assigned.insert(module.key.clone(), super::housing::read(data, &module.key)?.residents);
        }
        if buildings.buildings.insert(building.pos, building).is_some() { return None; }
    }
    let mut population = Population::new(&mut minecolonies_data::rand::JavaRandom::new(0));
    population.calculate_max(&registry, &buildings);
    // TODO(Port) group 5: use the server's max-citizens configuration rather
    // than Population's Java default until the config adapter is connected.
    Some(Capacity { current: population.max(effect), potential: population.potential(effect) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_housing_and_work_at_home_count_like_java() {
        let buildings = [
            Building { level: 1, housing: Housing::Living { assigned: 1, module_max: 4, locked: false } },
            Building { level: 1, housing: Housing::Living { assigned: 2, module_max: 8, locked: true } },
            Building { level: 2, housing: Housing::WorkAtHome { assigned: 1, module_max: 3 } },
            Building { level: 0, housing: Housing::Living { assigned: 0, module_max: 30, locked: false } },
            Building { level: 1, housing: Housing::Other },
        ];
        assert_eq!(calculate(&buildings, 100, None), Capacity { current: 7, potential: 9 });
    }

    #[test]
    fn config_research_and_minimum_are_applied_in_java_order() {
        let buildings = [Building { level: 1,
            housing: Housing::Living { assigned: 0, module_max: 80, locked: false } }];
        assert_eq!(calculate(&buildings, 100, Some(0.0)), Capacity { current: 25, potential: 25 });
        assert_eq!(calculate(&buildings, 30, Some(60.0)), Capacity { current: 30, potential: 30 });
        assert_eq!(calculate(&[], 100, None), Capacity { current: 1, potential: 1 });
    }

    #[test]
    fn colony_snapshot_applies_research_to_housing_capacity() {
        use mod_api::{Compound, Tag};
        let houses = (0..30).map(|x| Tag::Compound([
            ("type".into(), Tag::String("minecolonies:residence".into())),
            ("schematicLevel".into(), Tag::Int(1)),
            ("location".into(), Tag::Compound([
                ("x".into(), Tag::Int(x)), ("y".into(), Tag::Int(64)), ("z".into(), Tag::Int(0)),
            ].into())),
        ].into())).collect();
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(houses)),
        ].into()))].into();
        assert_eq!(from_buildings(&colony, Some(0.0)), Some(Capacity { current: 25, potential: 25 }));
        assert_eq!(from_buildings(&colony, Some(40.0)), Some(Capacity { current: 30, potential: 30 }));
        assert_eq!(from_buildings(&colony, None), Some(Capacity { current: 30, potential: 30 }));
    }
}
