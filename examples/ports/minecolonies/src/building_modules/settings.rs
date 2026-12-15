//! SettingsModule NBT for the beekeeper producer. Other producers require
//! their exact Java factory classes and defaults before they can be created.
use mod_api::{Compound, Tag};
use super::{ModuleBinding, PersistentBuildingModule};

const MODE: &str = "minecolonies:beekeeper";
const BREEDING: &str = "minecolonies:breeding";
const OPTIONS: [&str; 3] = [
    "com.minecolonies.core.apiary.setting.honeycomb",
    "com.minecolonies.core.apiary.setting.honey",
    "com.minecolonies.core.apiary.setting.both",
];

pub(super) struct SettingsModule {
    binding: ModuleBinding,
    breeding: Compound,
    mode: Compound,
    other: Vec<Tag>,
}

fn factory(id: i16, data: Compound) -> Compound {
    [("NType".into(), Tag::Short(id)), ("Data".into(), Tag::Compound(data))].into()
}

fn options() -> Tag {
    Tag::List(OPTIONS.iter().map(|s| Tag::Compound([
        ("value".into(), Tag::String((*s).into())),
    ].into())).collect())
}

impl SettingsModule {
    pub(super) fn beekeeper(building: [i32; 3]) -> Self {
        Self {
            binding: ModuleBinding { building, producer_key: "beekeeper_settings".into(), dirty: false },
            breeding: factory(43, [("value".into(), Tag::Byte(1)), ("default".into(), Tag::Byte(1))].into()),
            mode: factory(54, [("value".into(), Tag::Int(0)), ("settings".into(), options())].into()),
            other: Vec::new(),
        }
    }
}

impl PersistentBuildingModule for SettingsModule {
    fn binding(&self) -> &ModuleBinding { &self.binding }

    fn read(&mut self, source: &Compound) -> Result<(), String> {
        let source = match source.get(&"settings".into()) {
            Some(Tag::Compound(settings)) => settings,
            Some(_) => return Err("invalid settings compound".into()),
            None => source,
        };
        let list = match source.get(&"settingslist".into()) {
            Some(Tag::List(list)) => list,
            None => return Ok(()),
            _ => return Err("invalid settings list".into()),
        };
        let mut breeding = self.breeding.clone();
        let mut mode = self.mode.clone();
        let mut other = Vec::new();
        for entry in list {
            let Tag::Compound(entry) = entry else { return Err("invalid setting entry".into()) };
            let Some(Tag::String(key)) = entry.get(&"key".into()) else { return Err("invalid setting key".into()) };
            let key = key.to_string_lossy();
            if key != BREEDING && key != MODE { other.push(Tag::Compound(entry.clone())); continue; }
            let Some(Tag::Compound(value)) = entry.get(&"value".into()) else { return Err("invalid setting factory".into()) };
            let expected = if key == BREEDING { 43 } else { 54 };
            if value.get(&"NType".into()) != Some(&Tag::Short(expected)) {
                other.push(Tag::Compound(entry.clone()));
                continue;
            }
            let Some(Tag::Compound(data)) = value.get(&"Data".into()) else { return Err("invalid setting data".into()) };
            if key == BREEDING {
                if !matches!(data.get(&"value".into()), Some(Tag::Byte(_)))
                    || !matches!(data.get(&"default".into()), Some(Tag::Byte(_))) {
                    return Err("invalid bool setting".into());
                }
                breeding = value.clone();
            } else {
                let Some(Tag::Int(index)) = data.get(&"value".into()) else { return Err("invalid choice setting".into()) };
                if !matches!(data.get(&"settings".into()), Some(Tag::List(_))) {
                    return Err("invalid choice options".into());
                }
                let mut updated = value.clone();
                let Some(Tag::Compound(updated_data)) = updated.get_mut(&"Data".into()) else { unreachable!() };
                // StringSetting.updateSetting replaces saved options with current defaults.
                updated_data.insert("value".into(), Tag::Int((*index).min(OPTIONS.len() as i32 - 1)));
                updated_data.insert("settings".into(), options());
                mode = updated;
            }
        }
        self.breeding = breeding;
        self.mode = mode;
        self.other = other;
        Ok(())
    }

    fn write(&self, target: &mut Compound) -> Result<(), String> {
        let mut list = vec![
            Tag::Compound([("key".into(), Tag::String(BREEDING.into())), ("value".into(), Tag::Compound(self.breeding.clone()))].into()),
            Tag::Compound([("key".into(), Tag::String(MODE.into())), ("value".into(), Tag::Compound(self.mode.clone()))].into()),
        ];
        list.extend(self.other.iter().cloned());
        target.insert("settingslist".into(), Tag::List(list));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building_modules::{BuildingModules, read_module, write_module};

    #[test]
    fn beekeeper_defaults_use_java_factory_ids_and_roundtrip() {
        let mut building = Compound::default();
        BuildingModules::new("minecolonies:beekeeper", [1, 2, 3]).unwrap().save(&mut building).unwrap();
        let mut module = SettingsModule::beekeeper([1, 2, 3]);
        read_module(&mut module, &building).unwrap();
        assert_eq!(module.breeding.get(&"NType".into()), Some(&Tag::Short(43)));
        assert_eq!(module.mode.get(&"NType".into()), Some(&Tag::Short(54)));
        write_module(&module, &mut building).unwrap();
    }

    #[test]
    fn choice_migration_uses_java_default_options_and_clamps_index() {
        let mut module = SettingsModule::beekeeper([0, 0, 0]);
        let old = factory(54, [("value".into(), Tag::Int(9)), ("settings".into(), Tag::List(vec![]))].into());
        let source: Compound = [("settingslist".into(), Tag::List(vec![Tag::Compound([
            ("key".into(), Tag::String(MODE.into())), ("value".into(), Tag::Compound(old)),
        ].into())]))].into();
        module.read(&source).unwrap();
        let Tag::Compound(data) = module.mode.get(&"Data".into()).unwrap() else { panic!() };
        assert_eq!(data.get(&"value".into()), Some(&Tag::Int(2)));
        assert_eq!(data.get(&"settings".into()), Some(&options()));
    }
}
