//! Adapter from persisted NBT into the existing pure citizen model.
//!
//! `original` is retained: the pure model does not represent chat handlers or
//! the types of item components, so it must not be used as a replacement save.
use minecolonies_colony::citizen::CitizenData;
use minecolonies_data::{colony::Diseases, rand::Rand};
use mod_api::{Compound, Tag};
use serde_json::{Map, Number, Value};

use super::inventory::Inventory;

pub(crate) struct LoadedCitizen {
    pub model: CitizenData,
    pub inventory: Inventory,
    pub original: Compound,
    baseline: Value,
    baseline_inventory: Inventory,
    baseline_happiness: minecolonies_colony::citizen::HappinessHandler,
    baseline_skills: minecolonies_colony::citizen::Skills,
}

fn new_field(key: &str, value: &Value) -> Option<Tag> {
    if key == "textureUUID" {
        let text = value.as_str()?.replace('-', "");
        return Some(super::uuid::nbt_uuid(u128::from_str_radix(&text, 16).ok()?));
    }
    match value {
        Value::Bool(_) | Value::Number(_) | Value::String(_) => super::tag(value),
        Value::Object(_) if matches!(key, "pos" | "nextrespawnpos" | "beds" | "workPos") => super::tag(value),
        Value::Array(values) if matches!(key, "children" | "siblings") => Some(Tag::List(
            values.iter().map(|value| Some(Tag::Int(i32::try_from(value.as_i64()?).ok()?)))
                .collect::<Option<Vec<_>>>()?)),
        Value::Array(values) if matches!(key, "avquests" | "partquests" | "finavquests" | "finpartquests" | "lastfoods") =>
            Some(Tag::List(values.iter().map(|value| Some(Tag::String(value.as_str()?.into())))
                .collect::<Option<Vec<_>>>()?)),
        _ => None,
    }
}

/// Update a represented value without rebuilding unrelated or unknown NBT.
fn merge_tag(key: &str, original: &Tag, before: &Value, after: &Value) -> Option<Tag> {
    if before == after { return Some(original.clone()); }
    Some(match original {
        Tag::Byte(_) => Tag::Byte(if let Some(value) = after.as_bool() {
            i8::from(value)
        } else { i8::try_from(after.as_i64()?).ok()? }),
        Tag::Short(_) => Tag::Short(i16::try_from(after.as_i64()?).ok()?),
        Tag::Int(_) => Tag::Int(i32::try_from(after.as_i64()?).ok()?),
        Tag::Long(_) => Tag::Long(after.as_i64()?),
        Tag::Float(_) => {
            let value = after.as_f64()? as f32;
            if !value.is_finite() { return None; }
            Tag::Float(value.to_bits())
        }
        Tag::Double(_) => {
            let value = after.as_f64()?;
            if !value.is_finite() { return None; }
            Tag::Double(value.to_bits())
        }
        Tag::String(_) => Tag::String(after.as_str()?.into()),
        Tag::IntArray(_) if key == "textureUUID" => return new_field(key, after),
        Tag::IntArray(_) => Tag::IntArray(after.as_array()?.iter()
            .map(|value| i32::try_from(value.as_i64()?).ok()).collect::<Option<Vec<_>>>()?),
        Tag::LongArray(_) => Tag::LongArray(after.as_array()?.iter()
            .map(Value::as_i64).collect::<Option<Vec<_>>>()?),
        Tag::ByteArray(_) => Tag::ByteArray(after.as_array()?.iter()
            .map(|value| i8::try_from(value.as_i64()?).ok().map(|value| value as u8))
            .collect::<Option<Vec<_>>>()?),
        Tag::List(values) => {
            let before = before.as_array()?;
            let after = after.as_array()?;
            if before.len() != values.len() { return None; }
            let mut unused: Vec<_> = before.iter().zip(values).collect();
            let retained = after.iter().map(|item| {
                let index = unused.iter().position(|(value, _)| *value == item)?;
                Some(unused.remove(index).1.clone())
            }).collect::<Option<Vec<_>>>();
            if let Some(retained) = retained {
                Tag::List(retained)
            } else if key == "asyncRequests" {
                return None;
            } else if after.len() == values.len() {
                Tag::List(values.iter().zip(before).zip(after)
                    .map(|((tag, before), after)| merge_tag("", tag, before, after))
                    .collect::<Option<Vec<_>>>()?)
            } else if matches!(key, "children" | "siblings" | "avquests" | "partquests" | "finavquests" | "finpartquests" | "lastfoods") {
                new_field(key, &Value::Array(after.clone()))?
            } else {
                // Never invent an opaque item or token wrapper.
                return None;
            }
        }
        Tag::Compound(values) => {
            let before = before.as_object()?;
            let after = after.as_object()?;
            let mut updated = values.clone();
            for (name, value) in after {
                let old = before.get(name);
                if old == Some(value) { continue; }
                let tag = match (updated.get(&name.as_str().into()), old) {
                    (Some(tag), Some(before)) => merge_tag(name, tag, before, value)?,
                    (None, _) => new_field(name, value)?,
                    _ => return None,
                };
                updated.insert(name.as_str().into(), tag);
            }
            for name in before.keys() {
                if !after.contains_key(name) { updated.remove(&name.as_str().into()); }
            }
            Tag::Compound(updated)
        }
        Tag::End => return None,
    })
}

impl LoadedCitizen {
    /// Write with the colony's inventory research effect, as InventoryCitizen does.
    pub(crate) fn write_with_inventory_research(&self, effect: Option<f64>) -> Option<Compound> {
        let mut result = self.write()?;
        if let Some(effect) = effect {
            let mut inventory = self.inventory.clone();
            if inventory.apply_research(effect) {
                inventory.write(&mut result);
            }
        }
        Some(result)
    }

    /// Merge represented changes into the original NBT; refuse ambiguous edits.
    pub(crate) fn write(&self) -> Option<Compound> {
        let current = self.model.to_json();
        let before = self.baseline.as_object()?;
        let after = current.as_object()?;
        if before.get("id") != after.get("id") { return None; }
        // Changing the job requires the job lifecycle and datastore callbacks.
        if before.get("job").and_then(|v| v.get("type")) != after.get("job").and_then(|v| v.get("type")) {
            return None;
        }
        let mut result = self.original.clone();
        for (key, value) in after {
            if key == "newhappinesshandler" || key == "newSkills" { continue; }
            let old = before.get(key);
            if old == Some(value) { continue; }
            let tag = match (result.get(&key.as_str().into()), old) {
                (Some(tag), Some(before)) => merge_tag(key, tag, before, value)?,
                (None, _) => new_field(key, value)?,
                _ => return None,
            };
            result.insert(key.as_str().into(), tag);
        }
        for key in before.keys() {
            if !after.contains_key(key) { result.remove(&key.as_str().into()); }
        }
        if !super::happiness_nbt::handler_equal(&self.baseline_happiness, &self.model.happiness) {
            let mut happiness = super::happiness_nbt::HappinessNbt::read(&self.original, true)?;
            happiness.handler = self.model.happiness.clone();
            let saved = happiness.write()?;
            result.insert("newhappinesshandler".into(), saved.get(&"newhappinesshandler".into())?.clone());
        }
        if !super::skill_nbt::equal(&self.baseline_skills, &self.model.skills) {
            let saved = super::skill_nbt::write(&self.original, &self.baseline_skills, &self.model.skills)?;
            result.insert("newSkills".into(), saved.get(&"newSkills".into())?.clone());
        }
        if self.inventory != self.baseline_inventory { self.inventory.write(&mut result); }
        Some(result)
    }
}

fn value(tag: &Tag, key: &str) -> Option<Value> {
    Some(match tag {
        Tag::Byte(n) if matches!(key, "female" | "paused" | "child" | "asleep" | "justAte" | "active" | "activeNodeNode" | "idle" | "mourning") =>
            Value::Bool(*n != 0),
        Tag::Byte(n) => Value::from(*n),
        Tag::Short(n) => Value::from(*n),
        Tag::Int(n) => Value::from(*n),
        Tag::Long(n) => Value::from(*n),
        Tag::Float(n) => Value::Number(Number::from_f64(f32::from_bits(*n) as f64)?),
        Tag::Double(n) => Value::Number(Number::from_f64(f64::from_bits(*n))?),
        Tag::String(s) => Value::String(s.to_string_lossy()),
        Tag::List(values) => Value::Array(values.iter().map(|v| value(v, "")).collect::<Option<_>>()?),
        Tag::Compound(c) => Value::Object(object(c)?),
        Tag::ByteArray(a) => Value::Array(a.iter().map(|n| Value::from(*n as i8)).collect()),
        Tag::IntArray(a) => Value::Array(a.iter().map(|n| Value::from(*n)).collect()),
        Tag::LongArray(a) => Value::Array(a.iter().map(|n| Value::from(*n)).collect()),
        Tag::End => return None,
    })
}

fn object(compound: &Compound) -> Option<Map<String, Value>> {
    let mut out = Map::new();
    for (key, tag) in compound {
        let key = key.to_string_lossy();
        out.insert(key.clone(), value(tag, &key)?);
    }
    Some(out)
}

fn uuid(tag: &Tag) -> Option<String> {
    let Tag::IntArray(words) = tag else { return None };
    let [a, b, c, d] = words.as_slice() else { return None };
    let bits = ((*a as u32 as u128) << 96) | ((*b as u32 as u128) << 64)
        | ((*c as u32 as u128) << 32) | (*d as u32 as u128);
    Some(crate::colony_manager::uuid_string(bits))
}

/// Load an old record only after its Java citizen-happiness value is known.
/// The returned `original` contains the migrated `newSkills` and must be
/// persisted atomically by the caller.
pub(crate) fn read_with_happiness(
    original: &Compound,
    diseases: &Diseases,
    rand: &mut dyn Rand,
    make_name: &mut dyn FnMut(&mut dyn Rand, bool) -> String,
    happiness: i32,
) -> Option<LoadedCitizen> {
    let mut migrated = original.clone();
    super::legacy_skills::migrate(&mut migrated, happiness, rand)?;
    read(&migrated, diseases, rand, make_name)
}

pub(crate) fn read(
    original: &Compound,
    diseases: &Diseases,
    rand: &mut dyn Rand,
    make_name: &mut dyn FnMut(&mut dyn Rand, bool) -> String,
) -> Option<LoadedCitizen> {
    // Legacy skills depend on the citizen's live happiness. Do not silently
    // turn them into level-one skills while that context is unavailable.
    if original.contains_key(&"levelMap".into()) && !original.contains_key(&"newSkills".into()) {
        return None;
    }
    let inventory = Inventory::read(original)?;
    // Only fields understood by the pure model are converted. Opaque NBT,
    // including item components and chat handlers, stays in `original`.
    // Converting the whole compound would make an unrelated NaN or End tag
    // prevent loading otherwise valid citizen fields.
    const MODEL_FIELDS: &[&str] = &[
        "id", "name", "suffix", "soundProfile", "female", "paused", "child", "texture",
        "pos", "nextrespawnpos", "saturation", "job",
        "mourning", "deceased", "lastfoods", "disease", "beds", "asleep", "justAte",
        "jobStatus", "idle", "parentA", "parentB", "siblings", "children", "partner", "active", "activeNodeNode",
        "leisureSites", "avquests", "partquests", "finavquests", "finpartquests", "height",
    ];
    let mut data = Map::new();
    for &key in MODEL_FIELDS {
        if let Some(tag) = original.get(&key.into()) {
            data.insert(key.to_owned(), value(tag, key)?);
        }
    }
    if let Some(raw) = original.get(&"textureUUID".into()) {
        data.insert("textureUUID".into(), Value::String(uuid(raw)?));
    }
    let mut model = CitizenData::from_json(&Value::Object(data), diseases, rand, make_name);
    model.happiness = super::happiness_nbt::HappinessNbt::read(original, true)?.handler;
    model.skills = super::skill_nbt::read(original)?;
    Some(LoadedCitizen {
        baseline: model.to_json(), baseline_inventory: inventory.clone(),
        baseline_happiness: model.happiness.clone(), baseline_skills: model.skills.clone(), model, inventory,
        original: original.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_colony::citizen::NewCitizen;
    use minecolonies_data::{names::NameStyle, rand::JavaRandom};

    #[test]
    fn reads_new_citizen_and_retains_unknown_nbt() {
        let names = NameStyle::parse(&serde_json::json!({
            "parts": 2, "order": "WESTERN", "male_firstname": ["Adam"],
            "female_firstname": ["Ada"], "surnames": ["Smith"]
        })).unwrap();
        let mut rng = JavaRandom::new(17);
        let original = CitizenData::new_civilian(&NewCitizen {
            id: 7, names: &names, name_taken: &|_| false, overall_happiness: 5.0,
            citizen_count: 0, initial_citizens: 4,
        }, &mut rng);
        let mut data = super::super::new_citizen_nbt(&original).unwrap();
        data.insert("unknown".into(), Tag::LongArray(vec![1, -9]));
        let loaded = read(&data, &Diseases::default(), &mut rng, &mut |_, _| unreachable!()).unwrap();
        assert_eq!(loaded.model.id, original.id);
        assert_eq!(loaded.model.name, original.name);
        assert_eq!(loaded.model.skills, original.skills);
        assert_eq!(loaded.model.saturation, original.saturation);
        assert_eq!(loaded.inventory, Inventory::default());
        assert_eq!(loaded.original, data);
    }

    #[test]
    fn converts_java_uuid_int_array_in_order() {
        assert_eq!(
            uuid(&Tag::IntArray(vec![0x00112233, 0x44556677, 0x8899aabbu32 as i32, 0xccddeeffu32 as i32])),
            Some("00112233-4455-6677-8899-aabbccddeeff".into())
        );
    }

    #[test]
    fn unknown_nbt_does_not_prevent_decoding_and_is_preserved() {
        let mut data: Compound = [
            ("id".into(), Tag::Int(7)),
            ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())),
            ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())),
            ("future".into(), Tag::Double(f64::NAN.to_bits())),
        ].into();
        Inventory::default().write(&mut data);
        let mut rng = JavaRandom::new(2);
        let loaded = read(&data, &Diseases::default(), &mut rng, &mut |_, _| unreachable!()).unwrap();
        assert_eq!(loaded.model.name, "Ada");
        assert_eq!(loaded.original, data);
    }

    #[test]
    fn citizen_save_applies_inventory_research_without_losing_extensions() {
        let mut data: Compound = [
            ("id".into(), Tag::Int(7)), ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())), ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())), ("foreign".into(), Tag::Int(99)),
        ].into();
        Inventory::default().write(&mut data);
        let mut rng = JavaRandom::new(2);
        let loaded = read(&data, &Diseases::default(), &mut rng, &mut |_, _| unreachable!()).unwrap();
        assert_eq!(loaded.write_with_inventory_research(None).unwrap(), data);
        let saved = loaded.write_with_inventory_research(Some(9.0)).unwrap();
        assert_eq!(saved.get(&"invsize".into()), Some(&Tag::Int(36)));
        assert_eq!(saved.get(&"foreign".into()), Some(&Tag::Int(99)));
    }

    #[test]
    fn writes_changed_citizen_through_colony_without_losing_opaque_nbt() {
        let mut data: Compound = [
            ("id".into(), Tag::Int(7)), ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())), ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())), ("paused".into(), Tag::Byte(0)),
            ("saturation".into(), Tag::Double(5.0_f64.to_bits())),
            ("pos".into(), Tag::Compound([
                ("x".into(), Tag::Int(1)), ("y".into(), Tag::Int(2)), ("z".into(), Tag::Int(3)),
                ("future".into(), Tag::Long(9)),
            ].into())),
            ("job".into(), Tag::Compound([
                ("type".into(), Tag::String("minecolonies:builder".into())),
                ("actionsDone".into(), Tag::Int(3)),
                ("asyncRequests".into(), Tag::List(vec![])),
                ("future".into(), Tag::LongArray(vec![1, 2])),
            ].into())),
            ("future".into(), Tag::Double(f64::NAN.to_bits())),
        ].into();
        Inventory::default().write(&mut data);
        let mut rng = JavaRandom::new(2);
        let mut loaded = read(&data, &Diseases::default(), &mut rng, &mut |_, _| unreachable!()).unwrap();
        assert_eq!(loaded.write(), Some(data.clone()));
        loaded.model.name = "Grace".into();
        loaded.model.paused = true;
        loaded.model.last_position = [-5, 6, 7];
        loaded.model.children.push(12);
        loaded.model.available_quests.insert("minecolonies:example".into());
        loaded.model.job.as_mut().unwrap().actions_done = 11;
        loaded.inventory.main_hand = 2;
        let mut colony = Compound::new();
        crate::colony_manager::ColonyManager::set_citizens(&mut colony, vec![data.clone()]);
        crate::colony_manager::ColonyManager::save_citizen(&mut colony, &loaded).unwrap();
        let saved = crate::colony_manager::ColonyManager::citizens(&colony).unwrap().remove(0);
        assert_eq!(saved.get(&"name".into()), Some(&Tag::String("Grace".into())));
        assert_eq!(saved.get(&"paused".into()), Some(&Tag::Byte(1)));
        assert_eq!(saved.get(&"HeldItemSlot".into()), Some(&Tag::Int(2)));
        assert_eq!(saved.get(&"children".into()), Some(&Tag::List(vec![Tag::Int(12)])));
        assert_eq!(saved.get(&"avquests".into()), Some(&Tag::List(vec![Tag::String("minecolonies:example".into())])));
        assert_eq!(saved.get(&"future".into()), data.get(&"future".into()));
        let Some(Tag::Compound(pos)) = saved.get(&"pos".into()) else { panic!() };
        assert_eq!(pos.get(&"x".into()), Some(&Tag::Int(-5)));
        assert_eq!(pos.get(&"future".into()), Some(&Tag::Long(9)));
        let Some(Tag::Compound(job)) = saved.get(&"job".into()) else { panic!() };
        assert_eq!(job.get(&"actionsDone".into()), Some(&Tag::Int(11)));
        assert_eq!(job.get(&"future".into()), Some(&Tag::LongArray(vec![1, 2])));
        let changed = colony.clone();
        assert!(crate::colony_manager::ColonyManager::save_citizen(&mut colony, &loaded).is_err());
        assert_eq!(colony, changed);
    }

    #[test]
    fn refuses_ambiguous_citizen_edits_without_mutating_colony() {
        let data: Compound = [
            ("id".into(), Tag::Int(7)), ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())), ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())),
            ("children".into(), Tag::List(vec![])),
            ("job".into(), Tag::Compound([
                ("type".into(), Tag::String("minecolonies:builder".into())),
                ("asyncRequests".into(), Tag::List(vec![])),
                ("actionsDone".into(), Tag::Int(0)),
            ].into())),
        ].into();
        let mut rng = JavaRandom::new(2);
        let mut loaded = read(&data, &Diseases::default(), &mut rng, &mut |_, _| unreachable!()).unwrap();
        loaded.model.job.as_mut().unwrap().async_requests.push(serde_json::json!({
            "NType": 0, "Data": { "Id_MSB": 1, "Id_LSB": 2 }
        }));
        let mut colony = Compound::new();
        crate::colony_manager::ColonyManager::set_citizens(&mut colony, vec![data]);
        let before = colony.clone();
        assert!(crate::colony_manager::ColonyManager::save_citizen(&mut colony, &loaded).is_err());
        assert_eq!(colony, before);
    }

    #[test]
    fn happiness_changes_survive_colony_save_and_keep_unknown_modifier() {
        use minecolonies_colony::citizen::Modifier;
        let unknown: Compound = [
            ("id".into(), Tag::String("other:future".into())),
            ("payload".into(), Tag::Double(f64::NAN.to_bits())),
        ].into();
        let input: Compound = [
            ("id".into(), Tag::Int(7)), ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())), ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())),
            ("newhappinesshandler".into(), Tag::List(vec![Tag::Compound(unknown.clone())])),
        ].into();
        let mut rng = JavaRandom::new(2);
        let mut citizen = read(&input, &Diseases::default(), &mut rng, &mut |_, _| unreachable!()).unwrap();
        assert_eq!(citizen.write(), Some(input.clone()));
        citizen.model.happiness.add(Modifier::expiring("quest", 1.5, 0.8, 4));
        let mut colony = Compound::new();
        crate::colony_manager::ColonyManager::set_citizens(&mut colony, vec![input]);
        crate::colony_manager::ColonyManager::save_citizen(&mut colony, &citizen).unwrap();
        let saved = crate::colony_manager::ColonyManager::citizens(&colony).unwrap().remove(0);
        let Some(Tag::List(entries)) = saved.get(&"newhappinesshandler".into()) else { panic!() };
        assert!(entries.contains(&Tag::Compound(unknown)));
        let restored = read(&saved, &Diseases::default(), &mut rng, &mut |_, _| unreachable!()).unwrap();
        assert_eq!(restored.model.happiness.get("quest"), citizen.model.happiness.get("quest"));
    }

    #[test]
    fn skill_changes_save_with_nonfinite_xp_and_unknown_nbt() {
        use minecolonies_colony::citizen::Skill;
        let input: Compound = [
            ("id".into(), Tag::Int(7)), ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())), ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())),
            ("newSkills".into(), Tag::Compound([
                ("levelMap".into(), Tag::List(vec![Tag::Compound([
                    ("skill".into(), Tag::Int(0)), ("level".into(), Tag::Int(2)),
                    ("experience".into(), Tag::Double(f64::NAN.to_bits())),
                    ("extension".into(), Tag::Int(123)),
                ].into())])),
            ].into())),
        ].into();
        let mut rng = JavaRandom::new(1);
        let mut citizen = read(&input, &Diseases::default(), &mut rng, &mut |_, _| unreachable!()).unwrap();
        assert_eq!(citizen.write(), Some(input.clone()));
        citizen.model.skills.increment_level(Skill::Mana, 1);
        let mut colony = Compound::new();
        crate::colony_manager::ColonyManager::set_citizens(&mut colony, vec![input]);
        crate::colony_manager::ColonyManager::save_citizen(&mut colony, &citizen).unwrap();
        let saved = crate::colony_manager::ColonyManager::citizens(&colony).unwrap().remove(0);
        let reread = read(&saved, &Diseases::default(), &mut rng, &mut |_, _| unreachable!()).unwrap();
        assert!(reread.model.skills.get(Skill::Athletics).experience.is_nan());
        assert_eq!(reread.model.skills.level(Skill::Mana), 2);
        let Some(Tag::Compound(skills)) = saved.get(&"newSkills".into()) else { panic!() };
        let Some(Tag::List(entries)) = skills.get(&"levelMap".into()) else { panic!() };
        let Tag::Compound(first) = &entries[0] else { panic!() };
        assert_eq!(first.get(&"extension".into()), Some(&Tag::Int(123)));
    }

    #[test]
    fn java_active_and_legacy_idle_roundtrip_without_losing_unknown_fields() {
        let mut data: Compound = [
            ("id".into(), Tag::Int(7)),
            ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())),
            ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())),
            ("activeNodeNode".into(), Tag::Byte(1)),
            ("idle".into(), Tag::Byte(1)),
            ("future".into(), Tag::LongArray(vec![3, 9])),
        ].into();
        Inventory::default().write(&mut data);
        let mut rng = JavaRandom::new(2);
        let loaded = read(&data, &Diseases::default(), &mut rng, &mut |_, _| unreachable!()).unwrap();
        assert!(loaded.model.working);
        assert_eq!(loaded.model.job_status, minecolonies_colony::citizen::JobStatus::Stuck);
        assert_eq!(loaded.original, data);
        assert_eq!(super::super::new_citizen_nbt(&loaded.model).unwrap().get(&"activeNodeNode".into()), Some(&Tag::Byte(1)));
    }

    #[test]
    fn legacy_skills_require_happiness_and_preserve_migrated_nbt() {
        let data: Compound = [
            ("id".into(), Tag::Int(2)),
            ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())),
            ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())),
            ("levelMap".into(), Tag::List(vec![Tag::Compound([
                ("name".into(), Tag::String("builder".into())), ("level".into(), Tag::Int(20)),
            ].into())])),
            ("future".into(), Tag::Long(11)),
        ].into();
        let mut rand = JavaRandom::new(8);
        assert!(read(&data, &Diseases::default(), &mut rand, &mut |_, _| unreachable!()).is_none());
        let migrated = read_with_happiness(&data, &Diseases::default(), &mut rand, &mut |_, _| unreachable!(), 5).unwrap();
        assert!(matches!(migrated.original.get(&"newSkills".into()), Some(Tag::Compound(_))));
        assert_eq!(migrated.original.get(&"future".into()), Some(&Tag::Long(11)));
    }
}
