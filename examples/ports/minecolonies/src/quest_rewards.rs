//! Durable quest reward outbox. Entries are removed only by a successful consumer.
use minecolonies_quests::{QuestEvent, Reward};
use mod_api::{Compound, HostTransaction, LevelRef, Tag};

const PENDING: &str = "horizon:pending_quest_rewards";

fn number(value: i64) -> Tag { Tag::Long(value) }
fn text(value: &str) -> Tag { Tag::String(value.into()) }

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

/// Deliver plain item rewards to online players. Inventory insertion and
/// removal from the durable outbox share one host transaction.
pub(crate) fn deliver_items(host: &mut dyn mod_api::ServerHost, level: LevelRef) -> Result<(), String> {
    let players = level.online_players(host).ok_or("players unavailable")?;
    let manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    for colony_index in 0..manager.colonies.len() {
        let mut index = 0;
        loop {
            let mut current = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
            let Some(colony) = current.colonies.get_mut(colony_index) else { break };
            let Some(Tag::List(pending)) = colony.get_mut(&PENDING.into()) else { break };
            let Some(Tag::Compound(entry)) = pending.get(index) else { break };
            let Some(Tag::String(kind)) = entry.get(&"type".into()) else { index += 1; continue };
            if kind.to_string_lossy() != "minecolonies:item" || entry.contains_key(&"nbt".into()) {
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
            let resource = mod_api::ItemResource::of(&stack);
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
}
