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

#[cfg(test)]
mod tests {
    use super::*;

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
