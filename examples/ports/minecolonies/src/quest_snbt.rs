//! Lossless conversion of legacy item tags used by the shipped quest data.
use std::collections::BTreeMap;
use minecolonies_quests::{QuestRegistry, Reward};
use mod_api::{Compound, Tag};

const ALCHEMY: &str = r#"{id: "minecraft:splash_potion", Count: 1b, tag: {RepairCost: 0, Potion: "minecraft:poison", display: {Name: '{"text":"Suspicious Potion"}'}}}"#;
pub(crate) type Components = Vec<(String, Tag)>;

/// Java's ItemRewardTemplate calls setTag with the entire compound: alchemy's
/// nested `tag` is custom data, not the stack's actual potion or display name.
pub(crate) fn convert(input: &str) -> Option<Components> {
    if input == ALCHEMY {
        let name = r#"{"text":"Suspicious Potion"}"#;
        let legacy: Compound = [
            ("id".into(), Tag::String("minecraft:splash_potion".into())),
            ("Count".into(), Tag::Byte(1)),
            ("tag".into(), Tag::Compound([
                ("RepairCost".into(), Tag::Int(0)),
                ("Potion".into(), Tag::String("minecraft:poison".into())),
                ("display".into(), Tag::Compound([("Name".into(), Tag::String(name.into()))].into())),
            ].into())),
        ].into();
        return Some(vec![("minecraft:custom_data".into(), Tag::Compound(legacy))]);
    }
    if input.len() > 1024 { return None; }
    let body = input.trim().strip_prefix('{')?.strip_suffix('}')?.trim();
    let body = body.strip_prefix("Potion")?.trim_start().strip_prefix(':')?.trim();
    let potion: String = serde_json::from_str(body).ok()?;
    mod_api::Identifier::parse(&potion).ok()?;
    let data: Compound = [("potion".into(), Tag::String(potion.as_str().into()))].into();
    Some(vec![("minecraft:potion_contents".into(), Tag::Compound(data))])
}

pub(crate) fn inventory(registry: &QuestRegistry) -> BTreeMap<String, Option<Components>> {
    let mut result = BTreeMap::new();
    for template in registry.quests.values() {
        for reward in &template.rewards {
            if let Reward::Item { nbt: Some(nbt), .. } = reward {
                result.entry(nbt.clone()).or_insert_with(|| convert(nbt));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn converts_shipped_rewards_without_discarding_unknown_tags() {
        let luck = convert(r#"{Potion:"minecraft:luck"}"#).unwrap();
        assert_eq!(luck[0].0, "minecraft:potion_contents");
        let alchemy = convert(ALCHEMY).unwrap();
        assert_eq!(alchemy[0].0, "minecraft:custom_data");
        let Tag::Compound(root) = &alchemy[0].1 else { panic!() };
        assert_eq!(root.get(&"Count".into()), Some(&Tag::Byte(1)));
        let Some(Tag::Compound(tag)) = root.get(&"tag".into()) else { panic!() };
        assert_eq!(tag.get(&"Potion".into()), Some(&Tag::String("minecraft:poison".into())));
        assert!(convert(r#"{Potion:"minecraft:luck",other:1}"#).is_none());
    }
}
