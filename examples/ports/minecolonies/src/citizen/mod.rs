//! NBT adapter for a newly created civilian.
//!
//! Existing citizen compounds must be kept as NBT rather than converted through
//! JSON: item components and unknown tags cannot be faithfully represented there.
use minecolonies_colony::citizen::CitizenData;
use mod_api::{Compound, Tag};
use serde_json::Value;
mod inventory;
pub(crate) mod identity;
pub(crate) mod decode;
pub(crate) mod schedule;
pub(crate) mod names;
pub(crate) mod capacity;
pub(crate) mod uuid;
pub(crate) mod reproduction;
pub(crate) mod housing;
mod view_nbt;
pub(crate) mod view;
pub(crate) mod job_registry;
pub(crate) mod happiness_nbt;
pub(crate) mod happiness_runtime;
pub(crate) mod healing;
pub(crate) mod research_attributes;
pub(crate) mod skill_nbt;
pub(crate) mod job_handler;
pub(crate) mod ai_runtime;
pub(crate) mod wander;
pub(crate) mod sleep;
pub(crate) mod eat;
pub(crate) mod work;
pub(crate) mod worker_runtime;
mod incremental_scan;
pub(crate) mod work_messages;
pub(crate) mod legacy_skills;

fn tag(value: &Value) -> Option<Tag> {
    match value {
        Value::Null => None,
        Value::Bool(b) => Some(Tag::Byte(i8::from(*b))),
        Value::String(s) => Some(Tag::String(s.as_str().into())),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Some(Tag::Int(i.try_into().ok()?))
            } else {
                Some(Tag::Double(n.as_f64()?.to_bits()))
            }
        }
        Value::Array(values) => Some(Tag::List(values.iter().map(tag).collect::<Option<_>>()?)),
        Value::Object(values) => {
            let mut result = Compound::default();
            for (key, value) in values {
                result.insert(key.as_str().into(), tag(value)?);
            }
            Some(Tag::Compound(result))
        }
    }
}

/// Encode only a freshly generated, unemployed citizen with an empty inventory.
/// The model's JSON is an intermediate representation and is never persisted.
pub(crate) fn new_citizen_nbt(citizen: &CitizenData) -> Option<Compound> {
    if citizen.job.is_some() || citizen.inventory.is_some() || citizen.texture_uuid.is_some() {
        return None;
    }
    let Tag::Compound(mut data) = tag(&citizen.to_json())? else { return None };
    inventory::Inventory::default().write(&mut data);
    data.insert("chatoptions".into(), Tag::List(Vec::new()));
    Some(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_colony::citizen::NewCitizen;
    use minecolonies_data::{names::NameStyle, rand::JavaRandom};

    #[test]
    fn new_citizen_uses_java_tag_types_and_empty_inventory() {
        let names = NameStyle::parse(&serde_json::json!({
            "parts": 2, "order": "WESTERN",
            "male_firstname": ["Adam"], "female_firstname": ["Ada"], "surnames": ["Smith"]
        })).unwrap();
        let mut rng = JavaRandom::new(11);
        let citizen = CitizenData::new_civilian(&NewCitizen {
            id: 7, names: &names, name_taken: &|_| false,
            overall_happiness: 5.0, citizen_count: 0, initial_citizens: 4,
        }, &mut rng);
        let data = new_citizen_nbt(&citizen).unwrap();
        assert_eq!(data.get(&"id".into()), Some(&Tag::Int(7)));
        assert!(matches!(data.get(&"female".into()), Some(Tag::Byte(_))));
        assert!(matches!(data.get(&"saturation".into()), Some(Tag::Double(_))));
        assert!(matches!(data.get(&"newSkills".into()), Some(Tag::Compound(_))));
        assert_eq!(data.get(&"invsize".into()), Some(&Tag::Int(27)));
        assert_eq!(data.get(&"HeldItemSlot".into()), Some(&Tag::Int(-1)));
        assert_eq!(data.get(&"inventory".into()), Some(&Tag::List(vec![])));

        let mut colony = Compound::default();
        crate::colony_manager::ColonyManager::set_citizens(&mut colony, vec![data.clone()]);
        assert_eq!(
            crate::colony_manager::ColonyManager::citizens(&colony).unwrap(),
            vec![data]
        );
    }
}
