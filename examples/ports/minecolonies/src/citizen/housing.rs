//! Java `LivingBuildingModule`'s persisted residents and hiring mode.
//! This adapter preserves unrelated building and module NBT.
use mod_api::{Compound, Tag};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Living {
    pub residents: Vec<i32>,
    pub hiring_mode: i32,
}

/// Java reads a module compound when present, otherwise its legacy root.
pub(crate) fn read(building: &Compound, module_key: &str) -> Option<Living> {
    let source = match building.get(&"building_modules".into()) {
        Some(Tag::Compound(modules)) => match modules.get(&module_key.into()) {
            Some(Tag::Compound(module)) => module,
            Some(_) => return None,
            None => building,
        },
        Some(_) => return None,
        None => building,
    };
    let residents = match source.get(&"residents".into()) {
        Some(Tag::IntArray(ids)) => ids.clone(),
        None => Vec::new(),
        _ => return None,
    };
    let mode_source = match source.get(&"assigned".into()).or_else(|| source.get(&"living".into())) {
        Some(Tag::Compound(nested)) => nested,
        Some(_) => return None,
        None => source,
    };
    let mode = match mode_source.get(&"buildingHiringMode".into()) {
        Some(Tag::Int(mode)) if (0..=3).contains(mode) => *mode,
        None => 0,
        _ => return None,
    };
    Some(Living { residents, hiring_mode: mode })
}

/// Replace only the living module's residents; malformed prior modules are
/// rejected so the caller cannot silently discard data.
pub(crate) fn write_residents(building: &mut Compound, module_key: &str, residents: &[i32]) -> Option<()> {
    let mut modules = match building.get(&"building_modules".into()) {
        Some(Tag::Compound(modules)) => modules.clone(),
        Some(_) => return None,
        None => Compound::default(),
    };
    let mut module = match modules.get(&module_key.into()) {
        Some(Tag::Compound(module)) => module.clone(),
        Some(_) => return None,
        // Copy legacy fields before upgrading the representation.
        None => {
            let mut module = Compound::default();
            for key in ["residents", "buildingHiringMode", "assigned", "living"] {
                if let Some(value) = building.get(&key.into()) {
                    module.insert(key.into(), value.clone());
                }
            }
            module
        }
    };
    module.insert("residents".into(), Tag::IntArray(residents.to_vec()));
    modules.insert(module_key.into(), Tag::Compound(module));
    building.insert("building_modules".into(), Tag::Compound(modules));
    Some(())
}

/// Update a newborn's family and home in one in-memory colony transaction.
/// The caller persists the resulting colony attachment only after this succeeds.
pub(crate) fn link_birth(
    colony: &mut Compound, home_index: usize, module_key: &str,
    mut child: Compound, parents: [Option<i32>; 2],
) -> Option<()> {
    let mut next = colony.clone();
    let mut citizens = crate::colony_manager::ColonyManager::citizens(&next).ok()?;
    let child_id = match child.get(&"id".into()) { Some(Tag::Int(id)) if *id > 0 => *id, _ => return None };
    if citizens.iter().any(|c| c.get(&"id".into()) == Some(&Tag::Int(child_id)))
        || parents[0].is_some() && parents[0] == parents[1] { return None; }
    let mut siblings = Vec::new();
    let mut names = [String::new(), String::new()];
    for (slot, parent_id) in parents.iter().enumerate() {
        let Some(id) = parent_id else { continue };
        let parent = citizens.iter_mut().find(|c| c.get(&"id".into()) == Some(&Tag::Int(*id)))?;
        let Some(Tag::String(name)) = parent.get(&"name".into()) else { return None };
        names[slot] = name.to_string_lossy();
        let children = match parent.get(&"children".into()) {
            Some(Tag::List(ids)) => ids.iter().map(|v| match v { Tag::Int(id) => Some(*id), _ => None }).collect::<Option<Vec<_>>>()?,
            None => Vec::new(), _ => return None,
        };
        siblings.extend(children.iter().copied());
        let mut children = children;
        if !children.contains(&child_id) { children.push(child_id); }
        parent.insert("children".into(), Tag::List(children.into_iter().map(Tag::Int).collect()));
        if let Some(other) = parents[1 - slot] { parent.insert("partner".into(), Tag::Int(other)); }
    }
    for sibling in &siblings {
        if let Some(citizen) = citizens.iter_mut().find(|c| c.get(&"id".into()) == Some(&Tag::Int(*sibling))) {
            let mut existing = match citizen.get(&"siblings".into()) {
                Some(Tag::List(ids)) => ids.iter().map(|v| match v { Tag::Int(id) => Some(*id), _ => None }).collect::<Option<Vec<_>>>()?,
                None => Vec::new(), _ => return None,
            };
            existing.push(child_id);
            citizen.insert("siblings".into(), Tag::List(existing.into_iter().map(Tag::Int).collect()));
        }
    }
    child.insert("parentA".into(), Tag::String(names[0].as_str().into()));
    child.insert("parentB".into(), Tag::String(names[1].as_str().into()));
    child.insert("siblings".into(), Tag::List(siblings.into_iter().map(Tag::Int).collect()));
    let Some(Tag::Compound(manager)) = next.get_mut(&"buildingManager".into()) else { return None };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else { return None };
    let Some(Tag::Compound(home)) = buildings.get_mut(home_index) else { return None };
    let mut residents = read(home, module_key)?.residents;
    if !residents.contains(&child_id) { residents.push(child_id); }
    write_residents(home, module_key, &residents)?;
    citizens.push(child);
    crate::colony_manager::ColonyManager::set_citizens(&mut next, citizens);
    *colony = next;
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn birth_updates_family_and_home_without_losing_other_nbt() {
        let parent = |id, name: &str| Tag::Compound([
            ("id".into(), Tag::Int(id)),
            ("name".into(), Tag::String(name.into())),
            ("children".into(), Tag::List(vec![])),
            ("opaque".into(), Tag::Long(42)),
        ].into());
        let mut colony: Compound = [
            ("citizens".into(), Tag::List(vec![parent(1, "A"), parent(2, "B")])),
            ("buildingManager".into(), Tag::Compound([("buildings".into(), Tag::List(vec![
                Tag::Compound([("opaque".into(), Tag::Long(7))].into())
            ]))].into())),
        ].into();
        let child: Compound = [("id".into(), Tag::Int(3))].into();
        link_birth(&mut colony, 0, "living", child, [Some(1), Some(2)]).unwrap();
        let citizens = crate::colony_manager::ColonyManager::citizens(&colony).unwrap();
        assert_eq!(citizens[0].get(&"partner".into()), Some(&Tag::Int(2)));
        assert_eq!(citizens[1].get(&"children".into()), Some(&Tag::List(vec![Tag::Int(3)])));
        assert_eq!(citizens[0].get(&"opaque".into()), Some(&Tag::Long(42)));
        assert_eq!(citizens[2].get(&"parentA".into()), Some(&Tag::String("A".into())));
        let Some(Tag::Compound(manager)) = colony.get(&"buildingManager".into()) else { panic!() };
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else { panic!() };
        let Tag::Compound(home) = &buildings[0] else { panic!() };
        assert_eq!(read(home, "living").unwrap().residents, vec![3]);
        assert_eq!(home.get(&"opaque".into()), Some(&Tag::Long(7)));
    }

    #[test]
    fn invalid_birth_leaves_colony_unchanged() {
        let mut colony = Compound::default();
        let before = colony.clone();
        let child = [("id".into(), Tag::Int(3))].into();
        assert!(link_birth(&mut colony, 0, "living", child, [Some(1), None]).is_none());
        assert_eq!(colony, before);
    }

    #[test]
    fn reads_java_module_and_preserves_unrelated_tags_when_assigning() {
        let mut building: Compound = [
            ("other".into(), Tag::Long(17)),
            ("building_modules".into(), Tag::Compound([
                ("living".into(), Tag::Compound([
                    ("residents".into(), Tag::IntArray(vec![1, 2])),
                    ("buildingHiringMode".into(), Tag::Int(3)),
                    ("opaque".into(), Tag::String("keep".into())),
                ].into())),
            ].into())),
        ].into();
        assert_eq!(read(&building, "living"), Some(Living { residents: vec![1, 2], hiring_mode: 3 }));
        write_residents(&mut building, "living", &[1, 2, 3]).unwrap();
        assert_eq!(read(&building, "living").unwrap().residents, vec![1, 2, 3]);
        let Some(Tag::Compound(modules)) = building.get(&"building_modules".into()) else { panic!() };
        let Some(Tag::Compound(living)) = modules.get(&"living".into()) else { panic!() };
        assert_eq!(living.get(&"opaque".into()), Some(&Tag::String("keep".into())));
        assert_eq!(building.get(&"other".into()), Some(&Tag::Long(17)));
    }

    #[test]
    fn upgrades_legacy_root_without_resetting_hiring_mode() {
        let mut building: Compound = [
            ("residents".into(), Tag::IntArray(vec![9])),
            ("buildingHiringMode".into(), Tag::Int(2)),
        ].into();
        write_residents(&mut building, "living", &[9, 10]).unwrap();
        assert_eq!(read(&building, "living"), Some(Living { residents: vec![9, 10], hiring_mode: 2 }));
    }

    #[test]
    fn refuses_corrupt_module_without_mutating_building() {
        let mut building: Compound = [("building_modules".into(), Tag::String("broken".into()))].into();
        let before = building.clone();
        assert_eq!(write_residents(&mut building, "living", &[1]), None);
        assert_eq!(building, before);
    }
}
