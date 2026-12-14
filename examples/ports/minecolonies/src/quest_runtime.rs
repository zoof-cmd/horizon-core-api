//! Server colony tick for the quest manager and datapack triggers.
use minecolonies_quests::{QuestColony, QuestEvent, QuestManager, QuestRegistry};
use minecolonies_quests::manager::CitizenQuests;
use mod_api::{Compound, HostTransaction, LevelRef, RandomSource, ServerHost, Tag};
use serde_json::Value;

fn json(tag: &Tag, key: &str) -> Value {
    match tag {
        Tag::Byte(n) if matches!(key, "female" | "child" | "paused" | "asleep" | "active" | "idle") => Value::Bool(*n != 0),
        Tag::Byte(n) => Value::from(*n),
        Tag::Short(n) => Value::from(*n),
        Tag::Int(n) => Value::from(*n),
        Tag::Long(n) => Value::from(*n),
        Tag::Float(n) => serde_json::json!(f32::from_bits(*n)),
        Tag::Double(n) => serde_json::json!(f64::from_bits(*n)),
        Tag::String(s) => Value::String(s.to_string_lossy()),
        Tag::List(v) => Value::Array(v.iter().map(|v| json(v, "")).collect()),
        Tag::Compound(c) => Value::Object(c.iter().map(|(k,v)| { let key = k.to_string_lossy(); (key.clone(), json(v, &key)) }).collect()),
        Tag::IntArray(v) => serde_json::json!(v),
        Tag::LongArray(v) => serde_json::json!(v),
        Tag::ByteArray(v) => serde_json::json!(v),
        Tag::End => Value::Null,
    }
}
fn strings(c: &Compound, key: &str) -> Result<Vec<String>, String> {
    match c.get(&key.into()) {
        None => Ok(Vec::new()),
        Some(Tag::List(v)) => v.iter().map(|x| match x {
            Tag::String(s) => Ok(s.to_string_lossy()), _ => Err(format!("invalid {key}"))
        }).collect(),
        _ => Err(format!("invalid {key}")),
    }
}
fn citizen_quests(c: &Compound) -> Result<CitizenQuests, String> {
    Ok(CitizenQuests {
        available: strings(c, "avquests")?,
        participating: strings(c, "partquests")?,
        finished: strings(c, "finavquests")?,
        finished_participation: strings(c, "finpartquests")?,
    })
}
fn put_strings(c: &mut Compound, key: &str, values: &[String]) {
    c.insert(key.into(), Tag::List(values.iter().map(|v| Tag::String(v.as_str().into())).collect()));
}

struct Context<'a> {
    colony: &'a Compound,
    citizens: &'a [Compound],
    global: &'a minecolonies_research::GlobalResearchTree,
    difficulty: String,
    random: &'a mut mod_api::LegacyRandom,
}
impl QuestColony for Context<'_> {
    fn day(&self) -> i32 {
        match self.colony.get(&"colonyday".into()) { Some(Tag::Int(n)) => *n, _ => 0 }
    }
    fn citizens(&self) -> Vec<i32> {
        self.citizens.iter().filter_map(|c| match c.get(&"id".into()) { Some(Tag::Int(n)) => Some(*n), _ => None }).collect()
    }
    fn citizen_data(&self, id: i32) -> Option<Value> {
        self.citizens.iter().find(|c| c.get(&"id".into()) == Some(&Tag::Int(id))).map(|c| json(&Tag::Compound(c.clone()), ""))
    }
    fn colony_data(&self) -> Value { json(&Tag::Compound(self.colony.clone()), "") }
    fn difficulty(&self) -> String { self.difficulty.clone() }
    fn buildings(&self) -> Vec<(String,u32)> {
        let Some(Tag::Compound(manager)) = self.colony.get(&"buildingManager".into()) else { return Vec::new() };
        let Some(Tag::List(buildings)) = manager.get(&"buildings".into()) else { return Vec::new() };
        buildings.iter().filter_map(|v| {
            let Tag::Compound(c) = v else { return None };
            let Some(Tag::String(id)) = c.get(&"type".into()) else { return None };
            let Some(Tag::Int(level)) = c.get(&"buildingLevel".into()).or_else(|| c.get(&"schematicLevel".into())) else { return None };
            Some((id.to_string_lossy(), u32::try_from(*level).ok()?))
        }).collect()
    }
    fn research_complete(&self, id: &str) -> bool {
        let Some(Tag::Compound(data)) = self.colony.get(&"research".into()) else { return false };
        crate::research_nbt::load_tree(self.global, data).is_ok_and(|m| m.is_complete(id))
    }
    fn random(&mut self, bound: u32) -> u32 {
        i32::try_from(bound).ok().and_then(|n| self.random.next_int_bound(n).ok()).unwrap_or(0) as u32
    }
}

enum Action<'a> { Tick, Break(u128, &'a str), Kill(u128, &'a str), Place(u128, &'a str), Research(&'a str), Building(&'a str, u32) }

fn advance(colony: &mut Compound, reg: &QuestRegistry, global: &minecolonies_research::GlobalResearchTree,
           difficulty: &str, random: &mut mod_api::LegacyRandom, action: &Action<'_>) -> Result<bool, String> {
    let mut citizens = crate::colony_manager::ColonyManager::citizens(colony).map_err(|e| format!("{e:?}"))?;
    let old = match colony.get(&"quest_manager".into()) {
        None => Compound::new(), Some(Tag::Compound(c)) => c.clone(), _ => return Err("invalid quest manager".into()),
    };
    let mut manager: QuestManager = crate::quest_nbt::load(reg, &old)?;
    for c in &citizens {
        let Some(Tag::Int(id)) = c.get(&"id".into()) else { return Err("invalid citizen id".into()) };
        if manager.citizens.insert(*id, citizen_quests(c)?).is_some() { return Err("duplicate citizen id".into()); }
    }
    let before = manager.clone();
    let mut context = Context { colony, citizens: &citizens, global, difficulty: difficulty.into(), random };
    match action {
        Action::Tick => manager.tick(reg, &mut context),
        Action::Break(player, block) => manager.on_block_break(reg, &context, *player, block),
        Action::Kill(player, entity) => manager.on_entity_kill(reg, &context, *player, entity),
        Action::Place(player, block) => manager.on_block_place(reg, &context, *player, block),
        Action::Research(id) => manager.on_research_complete(reg, &context, id),
        Action::Building(id, level) => manager.on_building_upgrade(reg, &context, id, *level),
    }
    let events = manager.take_events();
    if manager == before && events.is_empty() { return Ok(false); }
    let mut staged = colony.clone();
    crate::quest_rewards::enqueue(&mut staged, &events)?;
    let mut pending = match staged.get(&"horizon:pending_quest_interactions".into()) {
        None => Vec::new(), Some(Tag::List(v)) => v.clone(), _ => return Err("invalid pending interactions".into()),
    };
    for event in &events {
        if let QuestEvent::OpenDialogue { quest, citizen, objective } = event {
            pending.push(Tag::Compound([
                ("quest".into(), Tag::String(quest.as_str().into())),
                ("citizen".into(), Tag::Int(*citizen)),
                ("objective".into(), Tag::Int(i32::try_from(*objective).map_err(|_| "objective overflow")?)),
            ].into()));
        }
    }
    if !pending.is_empty() { staged.insert("horizon:pending_quest_interactions".into(), Tag::List(pending)); }
    for c in &mut citizens {
        let Some(Tag::Int(id)) = c.get(&"id".into()) else { return Err("invalid citizen".into()) };
        if let Some(q) = manager.citizens.get(id) {
            put_strings(c, "avquests", &q.available);
            put_strings(c, "partquests", &q.participating);
            put_strings(c, "finavquests", &q.finished);
            put_strings(c, "finpartquests", &q.finished_participation);
        }
    }
    crate::colony_manager::ColonyManager::set_citizens(&mut staged, citizens);
    staged.insert("quest_manager".into(), Tag::Compound(crate::quest_nbt::save(&manager, &old)?));
    *colony = staged;
    Ok(true)
}

pub(crate) fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    if level.dimension().id(host).as_deref() != Some(host.dimension())
        || !level.game_time(host).is_some_and(|t| t % 500 == 0) { return; }
    let (Some(reg), Some(global)) = (crate::research_data::quests(), crate::research_data::research()) else { return };
    let Some(difficulty) = level.difficulty(host).map(str::to_ascii_uppercase) else { return };
    let Ok(mut state) = crate::colony_manager::read_level(host) else { return };
    let changed = level.with_random(host, |random| {
        let mut changed = false;
        for colony in &mut state.colonies {
            match advance(colony, &reg, &global, &difficulty, random, &Action::Tick) {
                Ok(result) => changed |= result,
                Err(error) => eprintln!("minecolonies: quest tick skipped: {error}"),
            }
        }
        changed
    }).unwrap_or(false);
    if changed {
        if let Err(error) = crate::colony_manager::write_level(host, state) {
            eprintln!("minecolonies: quest state not saved: {error:?}");
        }
    }
}

fn event(host: &mut dyn ServerHost, level: LevelRef, action: Action<'_>) {
    if level.dimension().id(host).as_deref() != Some(host.dimension()) { return; }
    let (Some(reg), Some(global)) = (crate::research_data::quests(), crate::research_data::research()) else { return };
    let Some(difficulty) = level.difficulty(host).map(str::to_ascii_uppercase) else { return };
    let Ok(mut state) = crate::colony_manager::read_level(host) else { return };
    let changed = level.with_random(host, |random| {
        let mut changed = false;
        for colony in &mut state.colonies {
            match advance(colony, &reg, &global, &difficulty, random, &action) {
                Ok(value) => changed |= value,
                Err(error) => eprintln!("minecolonies: quest event skipped: {error}"),
            }
        }
        changed
    }).unwrap_or(false);
    if changed {
        if let Err(error) = crate::colony_manager::write_level(host, state) {
            eprintln!("minecolonies: quest event save failed: {error:?}");
        }
    }
}

/// Notify the quest manager after a building reaches `new_level`.
/// Call within the same transaction as the building update so both roll back
/// together if persisting the objective or rewards fails.
// TODO(Port) group 4: invoke after completing a construction or upgrade.
pub(crate) fn on_building_level_changed(
    host: &mut dyn ServerHost,
    level: LevelRef,
    colony_id: i32,
    building: &str,
    new_level: u32,
) -> Result<(), String> {
    if colony_id <= 0 || new_level == 0 || level.dimension().id(host).as_deref() != Some(host.dimension()) {
        return Err("invalid building event".into());
    }
    mod_api::Identifier::parse(building).map_err(|e| e.to_string())?;
    let reg = crate::research_data::quests().ok_or("quests unavailable")?;
    let global = crate::research_data::research().ok_or("research unavailable")?;
    let difficulty = level.difficulty(host).ok_or("difficulty unavailable")?.to_ascii_uppercase();
    let mut state = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let mut matches = state.colonies.iter().enumerate().filter(|(_, colony)|
        matches!(colony.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id));
    let index = matches.next().ok_or("colony unavailable")?.0;
    if matches.next().is_some() { return Err("duplicate colony id".into()); }
    let changed = level.with_random(host, |random|
        advance(&mut state.colonies[index], &reg, &global, &difficulty, random, &Action::Building(building, new_level))
    ).ok_or("level random unavailable")??;
    if changed {
        crate::colony_manager::write_level(host, state).map_err(|e| format!("{e:?}"))?;
    }
    Ok(())
}

pub(crate) fn block_destroyed(host: &mut dyn ServerHost, e: &mod_api::PlayerDestroyedBlockEvent) {
    let Some(player) = host.players().acting_player() else { return };
    let Some(level) = player.entity().level(host) else { return };
    let Some(state) = host.block_state_string(e.state) else { return };
    event(host, level, Action::Break(player.uuid(), state.split('[').next().unwrap_or("")));
}

pub(crate) fn mob_died(host: &mut dyn ServerHost, e: &mod_api::MobDiedEvent<'_>) {
    let Some(killer) = host.entity(e.killer) else { return };
    let Some(player) = killer.known_uuid(host).and_then(|id| host.player(id)) else { return };
    let Some(level) = player.entity().level(host) else { return };
    event(host, level, Action::Kill(player.uuid(), e.kind));
}

enum DialogueInventory { Delivery(crate::quest_delivery::Delivery), Empty }
impl minecolonies_quests::Inventory for DialogueInventory {
    fn count(&self, item: &str, nbt: Option<&str>, any: bool) -> u32 {
        match self { Self::Delivery(inv) => inv.count(item, nbt, any), Self::Empty => 0 }
    }
    fn take(&mut self, item: &str, nbt: Option<&str>, any: bool, qty: u32) -> bool {
        match self { Self::Delivery(inv) => inv.take(item, nbt, any, qty), Self::Empty => false }
    }
}

fn dialogue_manager(colony: &Compound, registry: &QuestRegistry) -> Result<QuestManager, String> {
    let saved = match colony.get(&"quest_manager".into()) {
        Some(Tag::Compound(saved)) => saved, _ => return Err("quest manager unavailable".into()),
    };
    let mut manager = crate::quest_nbt::load(registry, saved)?;
    for citizen in crate::colony_manager::ColonyManager::citizens(colony).map_err(|e| format!("{e:?}"))? {
        let Some(Tag::Int(id)) = citizen.get(&"id".into()) else { return Err("invalid citizen".into()) };
        if manager.citizens.insert(*id, citizen_quests(&citizen)?).is_some() { return Err("duplicate citizen".into()); }
    }
    Ok(manager)
}

/// Build the first interaction using the actual inventory, without changing it.
pub(crate) fn open_dialogue(host: &mut dyn ServerHost, player: mod_api::PlayerRef, colony_id: i32, citizen_id: i32)
    -> Result<minecolonies_quests::Conversation, String> {
    let registry = crate::research_data::quests().ok_or("quests unavailable")?;
    let state = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let mut colonies = state.colonies.iter().filter(|c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id));
    let colony = colonies.next().ok_or("colony unavailable")?;
    if colonies.next().is_some() { return Err("duplicate colony".into()); }
    let manager = dialogue_manager(colony, &registry)?;
    let quests = manager.citizens.get(&citizen_id).ok_or("citizen unavailable")?;
    for id in quests.available.iter().chain(&quests.participating) {
        let Some(current) = manager.get(id) else { continue };
        if current.player.is_some_and(|uuid| uuid != player.uuid()) { continue; }
        let Some(objective) = registry.get(id).and_then(|t| t.objectives.get(current.objective)) else { continue };
        let inv = match &objective.kind {
            minecolonies_quests::ObjectiveKind::Delivery { item, nbt, any_nbt, .. } => {
                let inventory = player.entity().capability(host, &mod_api::ENTITY_ITEMS, ()).ok_or("inventory unavailable")?;
                DialogueInventory::Delivery(crate::quest_delivery::Delivery::snapshot(host, &*inventory, item, nbt.as_deref(), *any_nbt)?)
            }
            _ => DialogueInventory::Empty,
        };
        if let Some(conversation) = manager.open(&registry, id, citizen_id, &inv) { return Ok(conversation); }
    }
    Err("no quest interaction".into())
}

/// Caller must authorize the player's interaction with the target citizen.
pub(crate) fn respond_dialogue(
    host: &mut dyn ServerHost, level: LevelRef, player: mod_api::PlayerRef,
    colony_id: i32, conversation: &mut minecolonies_quests::Conversation, option: usize,
) -> Result<minecolonies_quests::Reply, String> {
    if level.dimension().id(host).as_deref() != Some(host.dimension()) { return Err("wrong level".into()); }
    let registry = crate::research_data::quests().ok_or("quests unavailable")?;
    let global = crate::research_data::research().ok_or("research unavailable")?;
    let difficulty = level.difficulty(host).ok_or("difficulty unavailable")?.to_ascii_uppercase();
    let mut state = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
    let mut found = state.colonies.iter().enumerate().filter(|(_, c)|
        matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == colony_id));
    let index = found.next().ok_or("colony unavailable")?.0;
    if found.next().is_some() { return Err("duplicate colony id".into()); }
    let colony = &state.colonies[index];
    let mut citizens = crate::colony_manager::ColonyManager::citizens(colony).map_err(|e| format!("{e:?}"))?;
    let old = match colony.get(&"quest_manager".into()) {
        Some(Tag::Compound(value)) => value.clone(), _ => return Err("quest manager unavailable".into()),
    };
    let mut manager = crate::quest_nbt::load(&registry, &old)?;
    for citizen in &citizens {
        let Some(Tag::Int(id)) = citizen.get(&"id".into()) else { return Err("invalid citizen".into()) };
        if manager.citizens.insert(*id, citizen_quests(citizen)?).is_some() {
            return Err("duplicate citizen id".into());
        }
    }
    let current = manager.get(&conversation.quest).ok_or("quest unavailable")?;
    if current.player.is_some_and(|id| id != player.uuid()) { return Err("quest assigned to another player".into()); }
    if current.objective != conversation.objective { return Err("stale dialogue".into()); }
    let objective = registry.get(&conversation.quest).and_then(|t| t.objectives.get(current.objective)).ok_or("objective unavailable")?;
    let inventory = player.entity().capability(host, &mod_api::ENTITY_ITEMS, ()).ok_or("player inventory unavailable")?;
    let mut delivery = match &objective.kind {
        minecolonies_quests::ObjectiveKind::Delivery { item, nbt, any_nbt, .. } =>
            DialogueInventory::Delivery(crate::quest_delivery::Delivery::snapshot(host, &*inventory, item, nbt.as_deref(), *any_nbt)?),
        _ => DialogueInventory::Empty,
    };
    manager.open(&registry, &conversation.quest, conversation.citizen, &delivery).ok_or("dialogue unavailable")?;
    let result = level.with_random(host, |random| {
        let context = Context { colony, citizens: &citizens, global: &global, difficulty, random };
        manager.respond(&registry, &context, conversation, option, player.uuid(), &mut delivery)
    }).ok_or("level random unavailable")?;
    let events = manager.take_events();
    let mut staged = colony.clone();
    crate::quest_rewards::enqueue(&mut staged, &events)?;
    let mut pending = match staged.get(&"horizon:pending_quest_interactions".into()) {
        None => Vec::new(), Some(Tag::List(values)) => values.clone(), _ => return Err("invalid quest interactions".into()),
    };
    for event in events {
        if let QuestEvent::OpenDialogue { quest, citizen, objective } = event {
            pending.push(Tag::Compound([
                ("quest".into(), Tag::String(quest.as_str().into())),
                ("citizen".into(), Tag::Int(citizen)),
                ("objective".into(), Tag::Int(i32::try_from(objective).map_err(|_| "objective overflow")?)),
            ].into()));
        }
    }
    if !pending.is_empty() { staged.insert("horizon:pending_quest_interactions".into(), Tag::List(pending)); }
    for citizen in &mut citizens {
        let Some(Tag::Int(id)) = citizen.get(&"id".into()) else { return Err("invalid citizen".into()) };
        if let Some(q) = manager.citizens.get(id) {
            put_strings(citizen, "avquests", &q.available);
            put_strings(citizen, "partquests", &q.participating);
            put_strings(citizen, "finavquests", &q.finished);
            put_strings(citizen, "finpartquests", &q.finished_participation);
        }
    }
    crate::colony_manager::ColonyManager::set_citizens(&mut staged, citizens);
    staged.insert("quest_manager".into(), Tag::Compound(crate::quest_nbt::save(&manager, &old)?));
    state.colonies[index] = staged;
    host.transaction(|host, tx| -> Result<(), String> {
        if let DialogueInventory::Delivery(delivery) = &delivery { delivery.extract(host, tx, &*inventory)?; }
        crate::colony_manager::write_level(host, state).map_err(|e| format!("{e:?}"))
    })?;
    Ok(result)
}

struct QuestPlacement;

#[mod_api::horizon_part]
impl mod_api::ItemPart for QuestPlacement {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, placed: &mut mod_api::OnBlockPlacedByEvent<'_>) {
        let Some(player) = placed.placer else { return };
        let Some(level) = player.entity().level(host) else { return };
        let Some(state) = host.block_state_string(placed.state) else { return };
        event(host, level, Action::Place(player.uuid(), state.split('[').next().unwrap_or("")));
    }
}

/// Shipped place-block objectives. Item parts are fixed at registration time,
/// so third-party datapack additions need their own registered placement part.
pub(crate) fn register(r: &mut dyn mod_api::Registrar) {
    for id in ["minecraft:dirt", "minecraft:torch", "minecolonies:blockhutfield", "minecolonies:blockhutbuilder"] {
        let key = r.item_key(id);
        r.item_part(key, QuestPlacement);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trigger_creates_and_persists_citizen_quest() {
        let data = serde_json::json!({
            "name":"Test", "parents":[], "rewards":[], "objectives":[],
            "triggers":[{"type":"minecolonies:citizen", "state":{}}]
        });
        let reg = QuestRegistry::from_json(&[("test:quest".to_owned(), data)].into());
        assert!(reg.errors.is_empty());
        let mut colony: Compound = [
            ("colonyday".into(), Tag::Int(7)),
            ("citizens".into(), Tag::List(vec![Tag::Compound([("id".into(), Tag::Int(3))].into())])),
        ].into();
        let mut random = mod_api::LegacyRandom::new(1);
        assert_eq!(advance(&mut colony, &reg, &Default::default(), "NORMAL", &mut random, &Action::Tick), Ok(true));
        let Some(Tag::Compound(saved)) = colony.get(&"quest_manager".into()) else { panic!() };
        let manager = crate::quest_nbt::load(&reg, saved).unwrap();
        assert_eq!(manager.available["test:quest"].giver, Some(3));
        assert_eq!(manager.available["test:quest"].assignment_start, 7);
        let Some(Tag::List(citizens)) = colony.get(&"citizens".into()) else { panic!() };
        let Tag::Compound(citizen) = &citizens[0] else { panic!() };
        assert_eq!(strings(citizen, "avquests").unwrap(), vec!["test:quest"]);
        assert_eq!(advance(&mut colony, &reg, &Default::default(), "NORMAL", &mut random, &Action::Tick), Ok(false));
    }
    #[test]
    fn corrupt_pending_outbox_does_not_persist_new_quest() {
        let data = serde_json::json!({
            "name":"Test", "parents":[], "rewards":[], "objectives":[],
            "triggers":[{"type":"minecolonies:citizen", "state":{}}]
        });
        let reg = QuestRegistry::from_json(&[("test:quest".to_owned(), data)].into());
        let mut colony: Compound = [
            ("citizens".into(), Tag::List(vec![Tag::Compound([("id".into(), Tag::Int(3))].into())])),
            ("horizon:pending_quest_rewards".into(), Tag::Int(1)),
        ].into();
        let original = colony.clone();
        assert!(advance(&mut colony, &reg, &Default::default(), "NORMAL", &mut mod_api::LegacyRandom::new(1), &Action::Tick).is_err());
        assert_eq!(colony, original);
    }
    #[test]
    fn break_event_only_advances_assigned_player() {
        let data = serde_json::json!({
            "name":"Test", "parents":[], "rewards":[], "triggers":[],
            "objectives":[{"type":"minecolonies:breakblock","details":{
                "block":"minecraft:stone", "qty":1, "next-objective":1, "target":0
            }}]
        });
        let reg = QuestRegistry::from_json(&[("test:quest".to_owned(), data)].into());
        assert!(reg.errors.is_empty(), "{:?}", reg.errors);
        let mut manager = QuestManager::new();
        manager.in_progress.insert("test:quest".into(), minecolonies_quests::QuestInstance {
            id:"test:quest".into(), giver:Some(3), participants:vec![], assignment_start:0,
            objective:0, progress:Some(0), player:Some(42),
        });
        let mut colony: Compound = [
            ("citizens".into(), Tag::List(vec![Tag::Compound([("id".into(), Tag::Int(3))].into())])),
            ("quest_manager".into(), Tag::Compound(crate::quest_nbt::save(&manager, &Compound::new()).unwrap())),
        ].into();
        let mut random = mod_api::LegacyRandom::new(1);
        assert_eq!(advance(&mut colony, &reg, &Default::default(), "NORMAL", &mut random,
            &Action::Break(41, "minecraft:stone")), Ok(false));
        assert_eq!(advance(&mut colony, &reg, &Default::default(), "NORMAL", &mut random,
            &Action::Break(42, "minecraft:stone")), Ok(true));
        let Some(Tag::Compound(data)) = colony.get(&"quest_manager".into()) else { panic!() };
        assert_eq!(crate::quest_nbt::load(&reg, data).unwrap().finished.get("test:quest"), Some(&1));
    }
    #[test]
    fn placement_requires_the_assigned_player_and_exact_block() {
        let data = serde_json::json!({
            "name":"Test", "parents":[], "rewards":[], "triggers":[],
            "objectives":[{"type":"minecolonies:placeblock","details":{
                "block":"minecraft:torch", "qty":1, "next-objective":1, "target":0
            }}]
        });
        let reg = QuestRegistry::from_json(&[("test:quest".to_owned(), data)].into());
        assert!(reg.errors.is_empty());
        let mut manager = QuestManager::new();
        manager.in_progress.insert("test:quest".into(), minecolonies_quests::QuestInstance {
            id:"test:quest".into(), giver:Some(3), participants:vec![], assignment_start:0,
            objective:0, progress:Some(0), player:Some(42),
        });
        let mut colony: Compound = [
            ("citizens".into(), Tag::List(vec![Tag::Compound([("id".into(), Tag::Int(3))].into())])),
            ("quest_manager".into(), Tag::Compound(crate::quest_nbt::save(&manager, &Compound::new()).unwrap())),
        ].into();
        let mut random = mod_api::LegacyRandom::new(1);
        assert_eq!(advance(&mut colony, &reg, &Default::default(), "NORMAL", &mut random,
            &Action::Place(42, "minecraft:dirt")), Ok(false));
        assert_eq!(advance(&mut colony, &reg, &Default::default(), "NORMAL", &mut random,
            &Action::Place(41, "minecraft:torch")), Ok(false));
        assert_eq!(advance(&mut colony, &reg, &Default::default(), "NORMAL", &mut random,
            &Action::Place(42, "minecraft:torch")), Ok(true));
    }
    #[test]
    fn building_upgrade_advances_only_matching_objective() {
        let data = serde_json::json!({
            "name":"Test", "parents":[], "rewards":[], "triggers":[],
            "objectives":[{"type":"minecolonies:buildbuilding","details":{
                "type":"minecolonies:builder", "qty":1, "lvl":2,
                "count-existing":false, "next-objective":1, "target":0
            }}]
        });
        let reg = QuestRegistry::from_json(&[("test:quest".to_owned(), data)].into());
        assert!(reg.errors.is_empty(), "{:?}", reg.errors);
        let mut manager = QuestManager::new();
        manager.in_progress.insert("test:quest".into(), minecolonies_quests::QuestInstance {
            id:"test:quest".into(), giver:Some(3), participants:vec![], assignment_start:0,
            objective:0, progress:Some(0), player:Some(42),
        });
        let mut colony: Compound = [
            ("citizens".into(), Tag::List(vec![Tag::Compound([("id".into(), Tag::Int(3))].into())])),
            ("quest_manager".into(), Tag::Compound(crate::quest_nbt::save(&manager, &Compound::new()).unwrap())),
        ].into();
        let mut random = mod_api::LegacyRandom::new(1);
        assert_eq!(advance(&mut colony, &reg, &Default::default(), "NORMAL", &mut random,
            &Action::Building("minecolonies:builder", 1)), Ok(false));
        assert_eq!(advance(&mut colony, &reg, &Default::default(), "NORMAL", &mut random,
            &Action::Building("minecolonies:builder", 2)), Ok(true));
        let Some(Tag::Compound(saved)) = colony.get(&"quest_manager".into()) else { panic!() };
        assert_eq!(crate::quest_nbt::load(&reg, saved).unwrap().finished.get("test:quest"), Some(&1));
    }
}
