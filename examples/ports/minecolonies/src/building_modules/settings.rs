//! Java settings factory NBT, using producer definitions extracted from Java.
use std::sync::OnceLock;

use mod_api::{Compound, Tag};
use serde_json::Value;
use super::{ModuleBinding, PersistentBuildingModule};

const DEFINITIONS: &str = include_str!("settings_definitions.json");

fn definitions() -> &'static Value {
    static DATA: OnceLock<Value> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(DEFINITIONS).expect("valid extracted settings"))
}

fn is_choice(id: i16) -> bool { matches!(id, 46 | 50..=56) }

fn make_factory(id: i16, def: &Value) -> Option<Compound> {
    let data: Compound = match id {
        43 => {
            let value = i8::from(def.get("bool")?.as_bool()?);
            [("value".into(), Tag::Byte(value)), ("default".into(), Tag::Byte(value))].into()
        }
        48 | 57 => {
            let value = i32::try_from(def.get("int")?.as_i64()?).ok()?;
            [("value".into(), Tag::Int(value)), ("default".into(), Tag::Int(value))].into()
        }
        47 => {
            let value = def.get("block")?.as_str()?;
            [("value".into(), Tag::String(value.into())), ("default".into(), Tag::String(value.into()))].into()
        }
        59 => {
            let module = def.get("options")?.as_array()?.first()?.as_str()?;
            [("value".into(), Tag::String(module.into()))].into()
        }
        id if is_choice(id) => {
            let index = i32::try_from(def.get("current")?.as_i64()?).ok()?;
            let options = def.get("options")?.as_array()?.iter().map(|option| {
                Some(Tag::Compound([("value".into(), Tag::String(option.as_str()?.into()))].into()))
            }).collect::<Option<Vec<_>>>()?;
            [("value".into(), Tag::Int(index)), ("settings".into(), Tag::List(options))].into()
        }
        _ => return None,
    };
    Some([("NType".into(), Tag::Short(id)), ("Data".into(), Tag::Compound(data))].into())
}

struct Setting {
    key: String,
    id: i16,
    initial: Compound,
    value: Compound,
}

pub(super) struct SettingsModule {
    binding: ModuleBinding,
    settings: Vec<Setting>,
    other: Vec<Tag>,
}

impl SettingsModule {
    pub(super) fn new(building: [i32; 3], key: &str) -> Option<Self> {
        // TODO(Port): Structurize's dynamic iterator registry and configured
        // default are not ported; extracted built-ins use Java's default config.
        let settings = definitions().get(key)?.as_array()?.iter().map(|entry| {
            let key = entry.get("key")?.as_str()?.to_owned();
            let id = i16::try_from(entry.get("factory_id")?.as_i64()?).ok()?;
            let value = make_factory(id, entry.get("default")?)?;
            Some(Setting { key, id, initial: value.clone(), value })
        }).collect::<Option<Vec<_>>>()?;
        Some(Self {
            binding: ModuleBinding { building, producer_key: key.to_owned(), dirty: false },
            settings,
            other: Vec::new(),
        })
    }

    /// Return the serialized Java setting value without altering its type.
    pub(super) fn value(&self, key: &str) -> Option<&Tag> {
        let setting = self.settings.iter().find(|setting| setting.key == key)?;
        let Tag::Compound(data) = setting.value.get(&"Data".into())? else { return None };
        data.get(&"value".into())
    }

    /// Java bool toggles and string choices advance with wraparound.
    pub(super) fn trigger(&mut self, key: &str) -> Result<(), String> {
        let setting = self.settings.iter_mut().find(|setting| setting.key == key).ok_or("setting missing")?;
        let Some(Tag::Compound(data)) = setting.value.get_mut(&"Data".into()) else { return Err("invalid setting data".into()) };
        if setting.id == 43 {
            let Some(Tag::Byte(value)) = data.get_mut(&"value".into()) else { return Err("invalid bool setting".into()) };
            *value = i8::from(*value == 0);
        } else if is_choice(setting.id) {
            let Some(Tag::List(options)) = data.get(&"settings".into()) else { return Err("invalid options".into()) };
            let count = i32::try_from(options.len()).map_err(|_| "too many options")?;
            if count == 0 { return Err("empty options".into()); }
            let Some(Tag::Int(index)) = data.get_mut(&"value".into()) else { return Err("invalid choice".into()) };
            *index = index.wrapping_add(1) % count;
        }
        Ok(())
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
        for entry in list {
            let Tag::Compound(entry) = entry else { return Err("invalid setting entry".into()) };
            let Some(Tag::String(key)) = entry.get(&"key".into()) else { return Err("invalid setting key".into()) };
            let key = key.to_string_lossy();
            let Some(setting) = self.settings.iter_mut().find(|setting| setting.key == key) else {
                self.other.push(Tag::Compound(entry.clone()));
                continue;
            };
            let Some(Tag::Compound(saved)) = entry.get(&"value".into()) else { return Err("invalid setting factory".into()) };
            if saved.get(&"NType".into()) != Some(&Tag::Short(setting.id)) {
                self.other.push(Tag::Compound(entry.clone()));
                continue;
            }
            let Some(Tag::Compound(data)) = saved.get(&"Data".into()) else { return Err("invalid setting data".into()) };
            let valid = match setting.id {
                43 => matches!(data.get(&"value".into()), Some(Tag::Byte(_))) && matches!(data.get(&"default".into()), Some(Tag::Byte(_))),
                48 | 57 => matches!(data.get(&"value".into()), Some(Tag::Int(_))) && matches!(data.get(&"default".into()), Some(Tag::Int(_))),
                47 => matches!(data.get(&"value".into()), Some(Tag::String(_))) && matches!(data.get(&"default".into()), Some(Tag::String(_))),
                59 => matches!(data.get(&"value".into()), Some(Tag::String(_))),
                id if is_choice(id) => matches!(data.get(&"value".into()), Some(Tag::Int(_))) && matches!(data.get(&"settings".into()), Some(Tag::List(_))),
                _ => false,
            };
            if !valid { return Err("invalid setting value".into()); }
            let mut value = saved.clone();
            if is_choice(setting.id) {
                let Some(Tag::Compound(default)) = setting.initial.get(&"Data".into()) else { return Err("invalid default".into()) };
                let Some(Tag::List(options)) = default.get(&"settings".into()) else { return Err("invalid default options".into()) };
                let Some(Tag::Compound(updated)) = value.get_mut(&"Data".into()) else { return Err("invalid data".into()) };
                if setting.id == 56 {
                    // BuilderModeSetting resolves the old selected name in the
                    // current iterator registry, not by the old index.
                    let Some(Tag::Int(index)) = updated.get(&"value".into()) else { return Err("invalid choice".into()) };
                    let Some(Tag::List(old)) = updated.get(&"settings".into()) else { return Err("invalid options".into()) };
                    let selected = usize::try_from(*index).ok().and_then(|i| old.get(i))
                        .and_then(|tag| match tag { Tag::Compound(item) => item.get(&"value".into()), _ => None })
                        .ok_or("invalid builder mode")?;
                    if let Some(index) = options.iter().position(|tag|
                        matches!(tag, Tag::Compound(item) if item.get(&"value".into()) == Some(selected))) {
                        updated.insert("value".into(), Tag::Int(index as i32));
                        updated.insert("settings".into(), Tag::List(options.clone()));
                    }
                    // Unknown third-party iterator: retain the original list
                    // until the Structurize registry can verify it.
                } else {
                    let Some(Tag::Int(index)) = updated.get_mut(&"value".into()) else { return Err("invalid choice".into()) };
                    if *index >= options.len() as i32 { *index = options.len() as i32 - 1; }
                    updated.insert("settings".into(), Tag::List(options.clone()));
                }
            }
            setting.value = value;
        }
        Ok(())
    }

    fn write(&self, target: &mut Compound) -> Result<(), String> {
        let mut list: Vec<Tag> = self.settings.iter().map(|setting| Tag::Compound([
            ("key".into(), Tag::String(setting.key.as_str().into())),
            ("value".into(), Tag::Compound(setting.value.clone())),
        ].into())).collect();
        list.extend(self.other.iter().cloned());
        let list = Tag::List(list);
        // Legacy nested settings remain authoritative on the next read.
        if let Some(value) = target.get_mut(&"settings".into()) {
            let Tag::Compound(nested) = value else { return Err("invalid settings compound".into()) };
            nested.insert("settingslist".into(), list.clone());
        }
        target.insert("settingslist".into(), list);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building_modules::{BuildingModules, read_module};

    #[test]
    fn every_static_producer_constructs_and_roundtrips() {
        for (key, _) in definitions().as_object().unwrap() {
            let module = SettingsModule::new([1, 2, 3], key).unwrap();
            let mut nbt = Compound::default();
            module.write(&mut nbt).unwrap();
            let mut loaded = SettingsModule::new([1, 2, 3], key).unwrap();
            loaded.read(&nbt).unwrap();
            let mut result = Compound::default();
            loaded.write(&mut result).unwrap();
            assert_eq!(result, nbt, "{key}");
        }
    }

    #[test]
    fn beekeeper_settings_roundtrip_and_trigger() {
        let mut building = Compound::default();
        BuildingModules::new("minecolonies:beekeeper", [1, 2, 3]).unwrap().save(&mut building).unwrap();
        let mut module = SettingsModule::new([1, 2, 3], "beekeeper_settings").unwrap();
        read_module(&mut module, &building).unwrap();
        assert_eq!(module.value("minecolonies:breeding"), Some(&Tag::Byte(1)));
        module.trigger("minecolonies:breeding").unwrap();
        assert_eq!(module.value("minecolonies:breeding"), Some(&Tag::Byte(0)));
        module.trigger("minecolonies:beekeeper").unwrap();
        assert_eq!(module.value("minecolonies:beekeeper"), Some(&Tag::Int(1)));
    }

    #[test]
    fn choice_migration_uses_java_default_options_and_clamps_index() {
        let mut module = SettingsModule::new([0, 0, 0], "beekeeper_settings").unwrap();
        let old: Compound = [
            ("NType".into(), Tag::Short(54)),
            ("Data".into(), Tag::Compound([
                ("value".into(), Tag::Int(9)),
                ("settings".into(), Tag::List(vec![])),
            ].into())),
        ].into();
        let source: Compound = [("settingslist".into(), Tag::List(vec![Tag::Compound([
            ("key".into(), Tag::String("minecolonies:beekeeper".into())),
            ("value".into(), Tag::Compound(old)),
        ].into())]))].into();
        module.read(&source).unwrap();
        assert_eq!(module.value("minecolonies:beekeeper"), Some(&Tag::Int(2)));
        let setting = module.settings.iter().find(|s| s.key == "minecolonies:beekeeper").unwrap();
        let Tag::Compound(data) = setting.value.get(&"Data".into()).unwrap() else { panic!() };
        let Tag::Compound(default) = setting.initial.get(&"Data".into()).unwrap() else { panic!() };
        assert_eq!(data.get(&"settings".into()), default.get(&"settings".into()));
    }

    #[test]
    fn builder_mode_matches_by_name_and_preserves_unknown_iterators() {
        let saved = |names: &[&str], index| -> Compound {
            let choices = names.iter().map(|name| Tag::Compound([
                ("value".into(), Tag::String((*name).into())),
            ].into())).collect();
            [("settingslist".into(), Tag::List(vec![Tag::Compound([
                ("key".into(), Tag::String("minecolonies:buildmode".into())),
                ("value".into(), Tag::Compound([
                    ("NType".into(), Tag::Short(56)),
                    ("Data".into(), Tag::Compound([
                        ("value".into(), Tag::Int(index)),
                        ("settings".into(), Tag::List(choices)),
                    ].into())),
                ].into())),
            ].into())]))].into()
        };
        let mut module = SettingsModule::new([0, 0, 0], "builder_settings").unwrap();
        module.read(&saved(&["random", "hilbert"], 1)).unwrap();
        assert_eq!(module.value("minecolonies:buildmode"), Some(&Tag::Int(1)));
        let custom = saved(&["default", "othermod:iterator"], 1);
        let mut module = SettingsModule::new([0, 0, 0], "builder_settings").unwrap();
        module.read(&custom).unwrap();
        let setting = module.settings.iter().find(|s| s.key == "minecolonies:buildmode").unwrap();
        let Tag::Compound(data) = setting.value.get(&"Data".into()).unwrap() else { panic!() };
        assert_eq!(data.get(&"value".into()), Some(&Tag::Int(1)));
        assert!(matches!(data.get(&"settings".into()), Some(Tag::List(items)) if items.len() == 2));
    }

    #[test]
    fn saved_nested_settings_do_not_override_new_values() {
        let mut module = SettingsModule::new([0, 0, 0], "beekeeper_settings").unwrap();
        let mut nested = Compound::default();
        module.write(&mut nested).unwrap();
        let mut target: Compound = [("settings".into(), Tag::Compound(nested))].into();
        module.read(&target).unwrap();
        module.trigger("minecolonies:breeding").unwrap();
        module.write(&mut target).unwrap();
        let mut restored = SettingsModule::new([0, 0, 0], "beekeeper_settings").unwrap();
        restored.read(&target).unwrap();
        assert_eq!(restored.value("minecolonies:breeding"), Some(&Tag::Byte(0)));
    }
}
