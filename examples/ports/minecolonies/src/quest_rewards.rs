//! Durable quest reward outbox. Entries are removed only by a successful consumer.
use minecolonies_quests::{QuestEvent, Reward};
use mod_api::{Compound, HostTransaction, LevelRef, Tag};

const PENDING: &str = "horizon:pending_quest_rewards";

fn number(value: i64) -> Tag { Tag::Long(value) }
fn text(value: &str) -> Tag { Tag::String(value.into()) }

/// Only the exact legacy Potion compound is migrated; never discard extra tags.
#[cfg(test)]
fn potion_snbt(input: &str) -> Option<String> {
    if input.len() > 1024 { return None; }
    let body = input.trim().strip_prefix('{')?.strip_suffix('}')?.trim();
    let body = body.strip_prefix("Potion")?.trim_start().strip_prefix(':')?.trim();
    let value: String = serde_json::from_str(body).ok()?;
    mod_api::Identifier::parse(&value).ok()?;
    Some(value)
}

/// Append external rewards to a staged colony save. Reputation and unlocks are
/// already applied by QuestManager and must not be applied twice.
pub(crate) fn enqueue(colony: &mut Compound, events: &[QuestEvent]) -> Result<(), String> {
    let mut pending = match colony.get(&PENDING.into()) {
        None => Vec::new(),
        Some(Tag::List(entries)) if entries.iter().all(|e| matches!(e, Tag::Compound(_))) => entries.clone(),
        _ => return Err("invalid pending quest rewards".into()),
    };
    for event in events {
        let QuestEvent::Reward { quest, player, reward, citizens } = event else { continue };
        if matches!(reward, Reward::QuestReputation { .. } | Reward::UnlockQuest { .. }) { continue; }
        let mut data = Compound::new();
        data.insert("quest".into(), text(quest));
        data.insert("citizens".into(), Tag::IntArray(citizens.clone()));
        if let Some(player) = player {
            data.insert("player".into(), Tag::IntArray((0..4).map(|i| (player >> (96 - i * 32)) as u32 as i32).collect()));
        }
        match reward {
            Reward::Item { item, qty, nbt } => {
                data.insert("type".into(), text("minecolonies:item"));
                data.insert("item".into(), text(item));
                data.insert("quantity".into(), Tag::Long(i64::from(*qty)));
                if let Some(nbt) = nbt { data.insert("nbt".into(), text(nbt)); }
            }
            Reward::Happiness { target, qty, days } => {
                data.insert("type".into(), text("minecolonies:happiness"));
                data.insert("target".into(), number(i64::try_from(*target).map_err(|_| "invalid reward target")?));
                data.insert("quantity".into(), number(*qty));
                data.insert("days".into(), number(*days));
            }
            Reward::Skill { target, skill, qty } => {
                data.insert("type".into(), text("minecolonies:skill"));
                data.insert("target".into(), number(i64::try_from(*target).map_err(|_| "invalid reward target")?));
                data.insert("skill".into(), text(skill));
                data.insert("quantity".into(), number(*qty));
            }
            Reward::Relationship { target1, target2, kind } => {
                data.insert("type".into(), text("minecolonies:relationship"));
                data.insert("target1".into(), number(i64::try_from(*target1).map_err(|_| "invalid reward target")?));
                data.insert("target2".into(), number(i64::try_from(*target2).map_err(|_| "invalid reward target")?));
                data.insert("kind".into(), text(kind));
            }
            Reward::Raid { change } => {
                data.insert("type".into(), text("minecolonies:raid"));
                data.insert("change".into(), number(*change));
            }
            Reward::ResearchComplete { research } => {
                data.insert("type".into(), text("minecolonies:research"));
                data.insert("research".into(), text(research));
            }
            Reward::QuestReputation { .. } | Reward::UnlockQuest { .. } => unreachable!(),
        }
        pending.push(Tag::Compound(data));
    }
    if !pending.is_empty() { colony.insert(PENDING.into(), Tag::List(pending)); }
    Ok(())
}

fn player_id(data: &Compound) -> Option<u128> {
    let Some(Tag::IntArray(words)) = data.get(&"player".into()) else { return None };
    if words.len() != 4 { return None; }
    Some(words.iter().fold(0_u128, |id, word| (id << 32) | u128::from(*word as u32)))
}

/// Apply skill rewards to saved citizens without replacing any unrelated NBT.
fn apply_skill(colony: &mut Compound, entry: &Compound) -> bool {
    let Some(Tag::String(name)) = entry.get(&"skill".into()) else { return false };
    let Some(skill) = minecolonies_colony::citizen::skills::Skill::ALL.into_iter()
        .find(|s| s.name().eq_ignore_ascii_case(&name.to_string_lossy())) else { return false };
    let Some(Tag::Long(qty)) = entry.get(&"quantity".into()) else { return false };
    let Ok(qty) = i32::try_from(*qty) else { return false };
    let Some(Tag::IntArray(targets)) = entry.get(&"citizens".into()) else { return false };
    let [target] = targets.as_slice() else { return false };
    let Some(Tag::List(citizens)) = colony.get_mut(&"citizens".into()) else { return false };
    let Some(Tag::Compound(citizen)) = citizens.iter_mut().find(|v|
        matches!(v, Tag::Compound(c) if c.get(&"id".into()) == Some(&Tag::Int(*target)))) else { return false };
    let Some(Tag::Compound(skills)) = citizen.get_mut(&"newSkills".into()) else { return false };
    let Some(Tag::List(levels)) = skills.get_mut(&"levelMap".into()) else { return false };
    let Some(Tag::Compound(data)) = levels.iter_mut().find(|v|
        matches!(v, Tag::Compound(c) if c.get(&"skill".into()) == Some(&Tag::Int(skill as i32)))) else { return false };
    let Some(Tag::Int(level)) = data.get_mut(&"level".into()) else { return false };
    *level = level.saturating_add(qty).clamp(1, 99);
    true
}

/// One staged pass; unknown or unavailable consumers stay in the outbox.
pub(crate) fn apply_colony_rewards(colony: &mut Compound) -> Result<bool, String> {
    let pending = match colony.get(&PENDING.into()) {
        None => return Ok(false),
        Some(Tag::List(entries)) => entries.clone(),
        _ => return Err("invalid pending quest rewards".into()),
    };
    let mut retained = Vec::new();
    let mut changed = false;
    for value in pending {
        let Tag::Compound(entry) = &value else { return Err("invalid pending reward".into()) };
        let applied = matches!(entry.get(&"type".into()), Some(Tag::String(kind)) if kind.to_string_lossy() == "minecolonies:skill")
            && apply_skill(colony, entry);
        if applied { changed = true; } else { retained.push(value); }
    }
    if changed { colony.insert(PENDING.into(), Tag::List(retained)); }
    Ok(changed)
}

/// Deliver supported item rewards to online players. Inventory insertion and
/// removal from the durable outbox share one host transaction.
pub(crate) fn deliver_items(host: &mut dyn mod_api::ServerHost, level: LevelRef) -> Result<(), String> {
    let players = level.online_players(host).ok_or("players unavailable")?;
    let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let mut updated = false;
    for colony in &mut manager.colonies { updated |= apply_colony_rewards(colony)?; }
    if updated {
        crate::colony_manager::write_level(host, manager.clone()).map_err(|e| format!("{e:?}"))?;
    }
    for colony_index in 0..manager.colonies.len() {
        let mut index = 0;
        loop {
            let mut current = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
            let Some(colony) = current.colonies.get_mut(colony_index) else { break };
            let Some(Tag::List(pending)) = colony.get_mut(&PENDING.into()) else { break };
            let Some(Tag::Compound(entry)) = pending.get(index) else { break };
            let Some(Tag::String(kind)) = entry.get(&"type".into()) else { index += 1; continue };
            if kind.to_string_lossy() != "minecolonies:item" {
                index += 1; continue;
            }
            let Some(player) = player_id(entry).and_then(|id| players.iter().find(|p| p.uuid() == id).copied()) else {
                index += 1; continue;
            };
            let Some(Tag::String(item)) = entry.get(&"item".into()) else { index += 1; continue };
            let Ok(id) = mod_api::Identifier::parse(&item.to_string_lossy()) else { index += 1; continue };
            let Some(key) = host.item_key(&id) else { index += 1; continue };
            let Some(Tag::Long(amount)) = entry.get(&"quantity".into()) else { index += 1; continue };
            let Ok(amount) = u32::try_from(*amount) else { index += 1; continue };
            let Some(stack) = mod_api::ItemStack::new(key, 1) else { index += 1; continue };
            let Some(inventory) = player.entity().capability(host, &mod_api::ENTITY_ITEMS, ()) else {
                index += 1; continue;
            };
            let mut resource = mod_api::ItemResource::of(&stack);
            if let Some(nbt) = entry.get(&"nbt".into()) {
                let Tag::String(nbt) = nbt else { index += 1; continue };
                let Some(components) = crate::research_data::quest_components(&nbt.to_string_lossy()) else { index += 1; continue };
                let mut supported = true;
                for (id, value) in components {
                    let Some(component) = mod_api::ComponentId::new(&id) else { supported = false; break };
                    match resource.with_component(host, &component, value) {
                        Ok(updated) => resource = updated,
                        Err(_) => { supported = false; break; }
                    }
                }
                if !supported { index += 1; continue; }
            }
            pending.remove(index);
            let result = host.transaction(|host, tx| -> Result<(), String> {
                if inventory.insert_any(host, tx, &resource, amount) != amount {
                    return Err("quest reward inventory full".into());
                }
                crate::colony_manager::write_level(host, current).map_err(|e| format!("{e:?}"))
            });
            if result.is_err() { index += 1; }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn converts_shipped_potion_snbt_without_dropping_unknown_fields() {
        assert_eq!(potion_snbt("{Potion:\"minecraft:luck\"}").as_deref(), Some("minecraft:luck"));
        assert_eq!(potion_snbt("{ Potion : \"minecraft:luck\" }").as_deref(), Some("minecraft:luck"));
        assert_eq!(potion_snbt("{Potion:\"minecraft:luck\",foo:1}"), None);
        assert_eq!(potion_snbt("{Potion:\"minecraft:luck\"} trailing"), None);
        assert_eq!(potion_snbt("{Potion:\"Bad ID\"}"), None);
    }
    #[test]
    fn rewards_retain_player_citizens_and_item_nbt() {
        let mut colony = Compound::new();
        let events = vec![QuestEvent::Reward {
            quest: "test:q".into(), player: Some(0x112233445566778899aabbccddeeff00),
            reward: Reward::Item { item: "test:item".into(), qty: 3, nbt: Some("{foo:1}".into()) },
            citizens: vec![4],
        }];
        enqueue(&mut colony, &events).unwrap();
        let Some(Tag::List(entries)) = colony.get(&PENDING.into()) else { panic!() };
        let Tag::Compound(record) = &entries[0] else { panic!() };
        assert_eq!(record.get(&"nbt".into()), Some(&text("{foo:1}")));
        assert_eq!(record.get(&"citizens".into()), Some(&Tag::IntArray(vec![4])));
        assert_eq!(record.get(&"player".into()), Some(&Tag::IntArray(vec![0x11223344, 0x55667788, 0x99aabbccu32 as i32, 0xddeeff00u32 as i32])));
    }
    #[test]
    fn invalid_outbox_is_never_overwritten() {
        let mut colony: Compound = [(PENDING.into(), Tag::Int(1))].into();
        assert!(enqueue(&mut colony, &[]).is_err());
        assert_eq!(colony.get(&PENDING.into()), Some(&Tag::Int(1)));
    }
    #[test]
    fn skill_reward_changes_only_target_level_and_keeps_other_rewards() {
        let mut colony: Compound = [("citizens".into(), Tag::List(vec![Tag::Compound([
            ("id".into(), Tag::Int(4)),
            ("newSkills".into(), Tag::Compound([("levelMap".into(), Tag::List(vec![
                Tag::Compound([("skill".into(), Tag::Int(0)), ("level".into(), Tag::Int(98)),
                    ("future".into(), Tag::Long(12))].into()),
            ]))].into())),
        ].into())]))].into();
        enqueue(&mut colony, &[QuestEvent::Reward { quest: "test:q".into(), player: None,
            reward: Reward::Skill { target: 0, skill: "ATHLETICS".into(), qty: 5 }, citizens: vec![4] }]).unwrap();
        assert_eq!(apply_colony_rewards(&mut colony), Ok(true));
        let Tag::List(citizens) = &colony[&"citizens".into()] else { panic!() };
        let Tag::Compound(citizen) = &citizens[0] else { panic!() };
        let Tag::Compound(skills) = &citizen[&"newSkills".into()] else { panic!() };
        let Tag::List(levels) = &skills[&"levelMap".into()] else { panic!() };
        let Tag::Compound(level) = &levels[0] else { panic!() };
        assert_eq!(level.get(&"level".into()), Some(&Tag::Int(99)));
        assert_eq!(level.get(&"future".into()), Some(&Tag::Long(12)));
        assert_eq!(apply_colony_rewards(&mut colony), Ok(false));
    }
}
