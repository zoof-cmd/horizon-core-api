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
        "newSkills", "pos", "nextrespawnpos", "saturation", "job", "newhappinesshandler",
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
    Some(LoadedCitizen {
        model: CitizenData::from_json(&Value::Object(data), diseases, rand, make_name),
        inventory,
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
