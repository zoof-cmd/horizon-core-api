//! Java quest manager NBT adapter. Unrepresented extension fields remain intact.
use minecolonies_quests::{QuestManager, QuestRegistry};
use mod_api::{Compound, Tag};
use serde_json::{Map, Value};

const LISTS: &[&str] = &["availquests", "inprogquests", "finishedquests", "unlockedquests"];

fn string(tag: Option<&Tag>) -> Result<String, String> {
    match tag {
        Some(Tag::String(s)) => Ok(s.to_string_lossy()),
        _ => Err("invalid quest string".into()),
    }
}
fn integer(tag: Option<&Tag>, default: i32) -> Result<i32, String> {
    match tag { None => Ok(default), Some(Tag::Int(n)) => Ok(*n), _ => Err("invalid quest integer".into()) }
}
fn list<'a>(data: &'a Compound, key: &str) -> Result<&'a [Tag], String> {
    match data.get(&key.into()) { None => Ok(&[]), Some(Tag::List(v)) => Ok(v), _ => Err(format!("invalid {key}")) }
}
fn entry(value: &Tag, instance: bool) -> Result<Value, String> {
    let Tag::Compound(data) = value else { return Err("invalid quest entry".into()) };
    let mut out = Map::new();
    out.insert("id".into(), Value::String(string(data.get(&"id".into()))?));
    if instance {
        for key in ["assignstartquest", "progress", "questgiver"] {
            let n = integer(data.get(&key.into()), 0)?;
            if key == "progress" && n < 0 { return Err("negative quest progress".into()); }
            out.insert(key.into(), Value::from(n));
        }
        let participants = list(data, "questparticps")?.iter().map(|v| match v {
            Tag::Int(n) => Ok(Value::from(*n)), _ => Err("invalid quest participant".to_owned())
        }).collect::<Result<Vec<_>, _>>()?;
        out.insert("questparticps".into(), Value::Array(participants));
        if let Some(value) = data.get(&"objective".into()) {
            let Tag::Compound(objective) = value else { return Err("invalid quest objective".into()) };
            let quantity = integer(objective.get(&"quantity".into()), 0)?;
            if quantity < 0 { return Err("negative objective quantity".into()); }
            out.insert("objective".into(), serde_json::json!({"quantity": quantity}));
        }
        if let Some(value) = data.get(&"player".into()) {
            let Tag::IntArray(uuid) = value else { return Err("invalid quest player".into()) };
            if uuid.len() != 4 { return Err("invalid quest uuid".into()); }
            out.insert("player".into(), serde_json::json!(uuid));
        }
    } else if data.contains_key(&"quantity".into()) {
        let n = integer(data.get(&"quantity".into()), 0)?;
        if n < 0 { return Err("negative finished count".into()); }
        out.insert("quantity".into(), Value::from(n));
    }
    Ok(Value::Object(out))
}

/// Java drops unknown available/in-progress quests, but retains finished and unlocked ids.
pub(crate) fn load(reg: &QuestRegistry, data: &Compound) -> Result<QuestManager, String> {
    let mut json = Map::new();
    for key in LISTS {
        let instance = *key == "availquests" || *key == "inprogquests";
        let mut values = Vec::new();
        for raw in list(data, key)? {
            if instance {
                let Tag::Compound(record) = raw else { return Err("invalid quest entry".into()) };
                let id = string(record.get(&"id".into()))?;
                if reg.get(&id).is_none() { continue; }
            }
            values.push(entry(raw, instance)?);
        }
        json.insert((*key).into(), Value::Array(values));
    }
    let reputation = match data.get(&"questreputation".into()) {
        None => 0.0, Some(Tag::Double(n)) => f64::from_bits(*n), _ => return Err("invalid quest reputation".into()),
    };
    if !reputation.is_finite() { return Err("invalid quest reputation".into()); }
    json.insert("questreputation".into(), serde_json::json!(reputation));
    let mut manager = QuestManager::new();
    manager.read_json(reg, &Value::Object(json));
    Ok(manager)
}

fn write_entry(value: &Value, old: Option<&Compound>, instance: bool) -> Result<Tag, String> {
    let mut out = old.cloned().unwrap_or_default();
    let id = value.get("id").and_then(Value::as_str).ok_or("missing quest id")?;
    out.insert("id".into(), Tag::String(id.into()));
    if instance {
        for key in ["assignstartquest", "progress", "questgiver"] {
            let n = value.get(key).and_then(Value::as_i64).ok_or("invalid quest integer")?;
            out.insert(key.into(), Tag::Int(i32::try_from(n).map_err(|_| "quest integer overflow")?));
        }
        let participants = value["questparticps"].as_array().ok_or("invalid participants")?.iter().map(|n|
            n.as_i64().and_then(|x| i32::try_from(x).ok()).map(Tag::Int).ok_or("invalid participant")
        ).collect::<Result<Vec<_>, _>>()?;
        out.insert("questparticps".into(), Tag::List(participants));
        if let Some(objective) = value.get("objective") {
            let n = objective["quantity"].as_u64().and_then(|n| i32::try_from(n).ok()).ok_or("invalid objective")?;
            let mut original = match out.get(&"objective".into()) { Some(Tag::Compound(c)) => c.clone(), _ => Compound::new() };
            original.insert("quantity".into(), Tag::Int(n));
            out.insert("objective".into(), Tag::Compound(original));
        } else { out.remove(&"objective".into()); }
        if let Some(player) = value.get("player") {
            let words = player.as_array().ok_or("invalid player")?.iter().map(|n|
                n.as_i64().and_then(|n| i32::try_from(n).ok()).ok_or("invalid player uuid")
            ).collect::<Result<Vec<_>, _>>()?;
            if words.len() != 4 { return Err("invalid player uuid".into()); }
            out.insert("player".into(), Tag::IntArray(words));
        } else { out.remove(&"player".into()); }
    } else if let Some(n) = value.get("quantity") {
        out.insert("quantity".into(), Tag::Int(n.as_u64().and_then(|n| i32::try_from(n).ok()).ok_or("invalid count")?));
    }
    Ok(Tag::Compound(out))
}

pub(crate) fn save(manager: &QuestManager, original: &Compound) -> Result<Compound, String> {
    let value = manager.to_json();
    let mut out = original.clone();
    for key in LISTS {
        let old = list(original, key)?;
        let mut entries = Vec::new();
        for item in value[*key].as_array().ok_or("invalid manager list")? {
            let id = item["id"].as_str().ok_or("invalid quest id")?;
            let previous = old.iter().find_map(|v| match v {
                Tag::Compound(c) if string(c.get(&"id".into())).ok().as_deref() == Some(id) => Some(c),
                _ => None,
            });
            entries.push(write_entry(item, previous, *key == "availquests" || *key == "inprogquests")?);
        }
        out.insert((*key).into(), Tag::List(entries));
    }
    if !manager.reputation.is_finite() { return Err("invalid quest reputation".into()); }
    out.insert("questreputation".into(), Tag::Double(manager.reputation.to_bits()));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_drops_unknown_active_but_keeps_finished_and_unlocked() {
        let unknown = Tag::Compound([("id".into(), Tag::String("test:unknown".into())),
            ("objective".into(), Tag::String("unknown objective data".into()))].into());
        let old: Compound = [
            ("availquests".into(), Tag::List(vec![unknown.clone()])),
            ("inprogquests".into(), Tag::List(vec![unknown.clone()])),
            ("finishedquests".into(), Tag::List(vec![Tag::Compound([
                ("id".into(), Tag::String("test:unknown".into())), ("quantity".into(), Tag::Int(2))
            ].into())])),
            ("unlockedquests".into(), Tag::List(vec![Tag::Compound([
                ("id".into(), Tag::String("test:unknown".into()))
            ].into())])),
            ("future".into(), Tag::LongArray(vec![1, 2])),
        ].into();
        let manager = load(&QuestRegistry::default(), &old).unwrap();
        let result = save(&manager, &old).unwrap();
        assert_eq!(result.get(&"availquests".into()), Some(&Tag::List(vec![])));
        assert_eq!(result.get(&"inprogquests".into()), Some(&Tag::List(vec![])));
        assert_eq!(result.get(&"finishedquests".into()), old.get(&"finishedquests".into()));
        assert_eq!(result.get(&"unlockedquests".into()), old.get(&"unlockedquests".into()));
        assert_eq!(result.get(&"future".into()), old.get(&"future".into()));
    }
    #[test]
    fn rejects_invalid_lists_instead_of_silently_discarding_them() {
        let old: Compound = [("availquests".into(), Tag::Int(1))].into();
        assert!(load(&QuestRegistry::default(), &old).is_err());
    }
}
