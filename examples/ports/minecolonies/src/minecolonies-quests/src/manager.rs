//! A colony's quests: which are available, running and finished, and how they advance.
//! Port of `QuestManager`, `QuestInstance`, the objective start/progress logic, the citizen quest
//! bookkeeping in `CitizenData`, and the dialogue interactions (`QuestDialogueInteraction`,
//! `QuestDeliveryInteraction`).

use std::collections::{BTreeMap, HashMap};

use serde_json::Value;

use crate::expr::match_nbt;
use crate::template::{
    Answer, Dialogue, ObjectiveKind, QuestRegistry, QuestTemplate, Reward, Trigger,
};

pub type CitizenId = i32;
pub type PlayerId = u128;

/// `TickRateConstants.MAX_TICKRATE`: a random trigger fires if `random(rarity) < 500`.
pub const RANDOM_TRIGGER_WINDOW: u32 = 500;

/// What quests need from the colony.
pub trait QuestColony {
    /// `colony.getDay()`.
    fn day(&self) -> i32;
    /// Ids of all citizens, in the colony's order.
    fn citizens(&self) -> Vec<CitizenId>;
    /// A JSON view of the citizen's save data, as `matchNbt` sees it: `job.type`, `female`,
    /// `child`, ... The manager adds `finavquests` and `finpartquests` itself.
    fn citizen_data(&self, id: CitizenId) -> Option<Value>;
    /// A JSON view of the colony save data (`buildingManager.buildings[].type/level`, ...).
    fn colony_data(&self) -> Value;
    /// `EASY`, `NORMAL`, ...
    fn difficulty(&self) -> String {
        "NORMAL".to_owned()
    }
    /// Every building as `(type, level)`.
    fn buildings(&self) -> Vec<(String, u32)>;
    fn research_complete(&self, research: &str) -> bool;
    /// A random number in `0..bound`.
    fn random(&mut self, bound: u32) -> u32;
}

/// The player's inventory, for deliveries.
pub trait Inventory {
    /// How many matching items the player has (`any_nbt`: ignore item NBT).
    fn count(&self, item: &str, nbt: Option<&str>, any_nbt: bool) -> u32;
    /// Takes `qty` matching items; false if there are not enough.
    fn take(&mut self, item: &str, nbt: Option<&str>, any_nbt: bool, qty: u32) -> bool;
}

/// Something the platform shows or applies.
#[derive(Debug, Clone, PartialEq)]
pub enum QuestEvent {
    /// A new quest is offered by `giver`.
    Available {
        quest: String,
        giver: CitizenId,
    },
    /// `openDialogue`: the citizen gets a quest interaction for this objective.
    OpenDialogue {
        quest: String,
        citizen: CitizenId,
        objective: usize,
    },
    /// The player accepted the quest (left objective 0).
    Accepted {
        quest: String,
        player: Option<PlayerId>,
    },
    /// A reward to apply. `citizens` are the resolved targets (giver for 0, participant n for n).
    /// Quest unlocks and reputation are applied by the manager and reported here too.
    Reward {
        quest: String,
        player: Option<PlayerId>,
        reward: Reward,
        citizens: Vec<CitizenId>,
    },
    Completed {
        quest: String,
        player: Option<PlayerId>,
    },
    Deleted {
        quest: String,
    },
}

/// `QuestInstance`.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestInstance {
    pub id: String,
    pub giver: Option<CitizenId>,
    pub participants: Vec<CitizenId>,
    /// Day the quest was offered, then the day it was accepted.
    pub assignment_start: i32,
    /// Current objective index.
    pub objective: usize,
    /// Counter of the current counting objective (kills, blocks, building levels).
    pub progress: Option<u32>,
    pub player: Option<PlayerId>,
}

impl QuestInstance {
    /// `getQuestTarget` for objective target `t`.
    pub fn target(&self, t: usize) -> Option<CitizenId> {
        if t == 0 {
            self.giver
        } else {
            self.participants.get(t - 1).copied().or(self.giver)
        }
    }
}

/// A UUID as NBT stores it (`putUUID`): four ints, most significant first.
fn uuid_to_ints(u: PlayerId) -> Value {
    Value::from(
        (0..4)
            .map(|i| ((u >> (96 - 32 * i)) as u32) as i32)
            .collect::<Vec<i32>>(),
    )
}

fn uuid_from_ints(v: &Value) -> Option<PlayerId> {
    let a = v.as_array()?;
    if a.len() != 4 {
        return None;
    }
    let mut u: PlayerId = 0;
    for x in a {
        u = (u << 32) | PlayerId::from(x.as_i64()? as i32 as u32);
    }
    Some(u)
}

impl QuestInstance {
    /// `QuestInstance.serializeNBT`. The counting objectives keep their count under `objective`.
    pub fn to_json(&self) -> Value {
        let mut o = serde_json::json!({
            "id": self.id,
            "assignstartquest": self.assignment_start,
            "progress": self.objective,
            "questgiver": self.giver.unwrap_or(0),
            "questparticps": self.participants,
        });
        if let Some(p) = self.progress {
            o["objective"] = serde_json::json!({"quantity": p});
        }
        if let Some(p) = self.player {
            o["player"] = uuid_to_ints(p);
        }
        o
    }

    /// `QuestInstance.deserializeNBT`.
    pub fn from_json(v: &Value) -> Option<Self> {
        let i = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0);
        let giver = i("questgiver") as i32;
        Some(Self {
            id: v.get("id")?.as_str()?.to_owned(),
            giver: (giver != 0).then_some(giver),
            participants: v
                .get("questparticps")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_i64)
                .map(|x| x as i32)
                .collect(),
            assignment_start: i("assignstartquest") as i32,
            objective: i("progress") as usize,
            progress: v
                .pointer("/objective/quantity")
                .and_then(Value::as_u64)
                .map(|x| x as u32),
            player: v.get("player").and_then(uuid_from_ints),
        })
    }
}

/// Quest bookkeeping of one citizen (`CitizenData` fields).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CitizenQuests {
    /// Quests this citizen gives.
    pub available: Vec<String>,
    pub participating: Vec<String>,
    /// `finavquests`.
    pub finished: Vec<String>,
    /// `finpartquests`.
    pub finished_participation: Vec<String>,
}

impl CitizenQuests {
    pub fn has_assignment(&self) -> bool {
        !self.available.is_empty() || !self.participating.is_empty()
    }
    pub fn is_participant(&self, quest: &str) -> bool {
        self.available.iter().any(|q| q == quest) || self.participating.iter().any(|q| q == quest)
    }
}

/// Outcome of a trigger (`ITriggerReturnData`).
#[derive(Debug, Clone, Copy, PartialEq)]
enum TriggerResult {
    Bool(bool),
    Citizen(Option<CitizenId>),
}

impl TriggerResult {
    fn positive(self) -> bool {
        matches!(
            self,
            TriggerResult::Bool(true) | TriggerResult::Citizen(Some(_))
        )
    }
}

/// `QuestManager`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestManager {
    pub available: BTreeMap<String, QuestInstance>,
    pub in_progress: BTreeMap<String, QuestInstance>,
    /// Quest id → times finished.
    pub finished: BTreeMap<String, u32>,
    pub unlocked: Vec<String>,
    pub reputation: f64,
    pub citizens: HashMap<CitizenId, CitizenQuests>,
    events: Vec<QuestEvent>,
}

/// Where a dialogue reply left the conversation.
#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    /// Show this dialogue step next.
    Show(Dialogue),
    /// The window closes; the interaction stays for next time.
    Closed,
    /// The interaction is done (quest advanced, completed or cancelled).
    Done,
}

/// An open quest dialogue with a citizen.
#[derive(Debug, Clone, PartialEq)]
pub struct Conversation {
    pub quest: String,
    pub citizen: CitizenId,
    pub objective: usize,
    pub current: Dialogue,
    start: Dialogue,
}

impl QuestManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Events since the last call.
    /// `QuestManager.serializeNBT`. The citizens' own quest lists are saved with the citizens.
    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "availquests": self.available.values().map(QuestInstance::to_json).collect::<Vec<_>>(),
            "inprogquests": self.in_progress.values().map(QuestInstance::to_json).collect::<Vec<_>>(),
            "finishedquests": self.finished.iter().map(|(id, n)| serde_json::json!({"id": id, "quantity": n})).collect::<Vec<_>>(),
            "unlockedquests": self.unlocked.iter().map(|id| serde_json::json!({"id": id})).collect::<Vec<_>>(),
            "questreputation": self.reputation,
        })
    }

    /// `QuestManager.deserializeNBT`: quests the registry no longer has are dropped.
    pub fn read_json(&mut self, reg: &QuestRegistry, v: &Value) {
        let list = |k: &str| {
            v.get(k)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        let instances = |k: &str| -> BTreeMap<String, QuestInstance> {
            list(k)
                .iter()
                .filter_map(QuestInstance::from_json)
                .filter(|q| reg.get(&q.id).is_some())
                .map(|q| (q.id.clone(), q))
                .collect()
        };
        self.available = instances("availquests");
        self.in_progress = instances("inprogquests");
        self.finished = list("finishedquests")
            .iter()
            .filter_map(|e| {
                Some((
                    e.get("id")?.as_str()?.to_owned(),
                    e.get("quantity").and_then(Value::as_u64).unwrap_or(0) as u32,
                ))
            })
            .collect();
        self.unlocked = list("unlockedquests")
            .iter()
            .filter_map(|e| e.get("id")?.as_str().map(str::to_owned))
            .collect();
        self.reputation = v
            .get("questreputation")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
    }

    pub fn take_events(&mut self) -> Vec<QuestEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn get(&self, quest: &str) -> Option<&QuestInstance> {
        self.available
            .get(quest)
            .or_else(|| self.in_progress.get(quest))
    }

    fn get_mut(&mut self, quest: &str) -> Option<&mut QuestInstance> {
        match self.available.get_mut(quest) {
            Some(q) => Some(q),
            None => self.in_progress.get_mut(quest),
        }
    }

    pub fn is_unlocked(&self, quest: &str) -> bool {
        self.unlocked.iter().any(|q| q == quest)
    }

    /// The citizen JSON as triggers see it: the platform data plus quest history.
    fn citizen_view(&self, colony: &dyn QuestColony, id: CitizenId) -> Value {
        let mut v = colony
            .citizen_data(id)
            .unwrap_or(Value::Object(Default::default()));
        if let Value::Object(m) = &mut v {
            let q = self.citizens.get(&id).cloned().unwrap_or_default();
            m.insert(
                "finavquests".into(),
                Value::Array(q.finished.into_iter().map(Value::String).collect()),
            );
            m.insert(
                "finpartquests".into(),
                Value::Array(
                    q.finished_participation
                        .into_iter()
                        .map(Value::String)
                        .collect(),
                ),
            );
        }
        v
    }

    fn eval_trigger(
        &self,
        quest: &str,
        t: &Trigger,
        colony: &mut dyn QuestColony,
    ) -> TriggerResult {
        match t {
            Trigger::Random { rarity } => TriggerResult::Bool(
                *rarity > 0 && colony.random(*rarity as u32) < RANDOM_TRIGGER_WINDOW,
            ),
            Trigger::State {
                path,
                matcher,
                count,
            } => {
                let mut cur = colony.colony_data();
                for p in path {
                    match cur {
                        Value::Object(mut m) if m.contains_key(p) => cur = m.remove(p).unwrap(),
                        _ => return TriggerResult::Bool(false),
                    }
                }
                TriggerResult::Bool(match_nbt(&cur, matcher, *count))
            }
            Trigger::Citizen {
                matcher,
                not_matcher,
            } => {
                let mut list = colony.citizens();
                if matcher.is_none() && not_matcher.is_none() {
                    if list.is_empty() {
                        return TriggerResult::Citizen(None);
                    }
                    let i = colony.random(list.len() as u32) as usize;
                    return TriggerResult::Citizen(Some(list[i]));
                }
                // Collections.shuffle
                for i in (1..list.len()).rev() {
                    let j = colony.random(i as u32 + 1) as usize;
                    list.swap(i, j);
                }
                for id in list {
                    if self
                        .citizens
                        .get(&id)
                        .is_some_and(CitizenQuests::has_assignment)
                    {
                        continue;
                    }
                    let data = self.citizen_view(colony, id);
                    if matcher.as_ref().is_some_and(|m| !match_nbt(&data, m, 1)) {
                        continue;
                    }
                    if not_matcher.as_ref().is_some_and(|m| match_nbt(&data, m, 1)) {
                        continue;
                    }
                    return TriggerResult::Citizen(Some(id));
                }
                TriggerResult::Citizen(None)
            }
            Trigger::Unlock => TriggerResult::Bool(self.is_unlocked(quest)),
            Trigger::QuestReputation { min } => TriggerResult::Bool(self.reputation >= *min),
            Trigger::WorldDifficulty { difficulty } => {
                TriggerResult::Bool(colony.difficulty() == *difficulty)
            }
        }
    }

    /// `QuestTemplate.attemptStart`: the positive trigger results, or `None`.
    fn try_triggers(
        &self,
        tpl: &QuestTemplate,
        colony: &mut dyn QuestColony,
    ) -> Option<Vec<TriggerResult>> {
        let results = match &tpl.order {
            None => {
                let mut out = Vec::new();
                for t in &tpl.triggers {
                    let r = self.eval_trigger(&tpl.id, t, colony);
                    if !r.positive() {
                        return None;
                    }
                    out.push(r);
                }
                out
            }
            Some(None) => return None,
            Some(Some(expr)) => expr.evaluate(&mut |n| {
                let r = self.eval_trigger(&tpl.id, tpl.triggers.get(n - 1)?, colony);
                r.positive().then_some(r)
            })?,
        };
        (!results.is_empty()).then_some(results)
    }

    /// `QuestManager.onColonyTick` (every 500 game ticks): offers new quests and drops invalid ones.
    pub fn tick(&mut self, reg: &QuestRegistry, colony: &mut dyn QuestColony) {
        for (id, tpl) in &reg.quests {
            if self.available.contains_key(id)
                || self.in_progress.contains_key(id)
                || self.finished.get(id).copied().unwrap_or(0) >= tpl.max_occurrences
                || tpl.parents.iter().any(|p| !self.finished.contains_key(p))
            {
                continue;
            }
            let Some(results) = self.try_triggers(tpl, colony) else {
                continue;
            };
            self.create_instance(tpl, &*colony, results);
        }
        for id in self
            .available
            .keys()
            .chain(self.in_progress.keys())
            .cloned()
            .collect::<Vec<_>>()
        {
            let valid = reg.get(&id).is_some()
                && self
                    .get(&id)
                    .is_some_and(|q| self.is_valid(reg, &*colony, q));
            if !valid {
                self.delete(reg, &id);
            }
        }
    }

    /// `new QuestInstance(...)`: the first citizen result gives the quest, the others take part.
    fn create_instance(
        &mut self,
        tpl: &QuestTemplate,
        colony: &dyn QuestColony,
        results: Vec<TriggerResult>,
    ) {
        let mut q = QuestInstance {
            id: tpl.id.clone(),
            giver: None,
            participants: Vec::new(),
            assignment_start: colony.day(),
            objective: 0,
            progress: None,
            player: None,
        };
        for r in results {
            if let TriggerResult::Citizen(Some(c)) = r {
                if q.giver.is_none() {
                    q.giver = Some(c);
                    self.citizens
                        .entry(c)
                        .or_default()
                        .available
                        .push(tpl.id.clone());
                } else {
                    q.participants.push(c);
                    self.citizens
                        .entry(c)
                        .or_default()
                        .participating
                        .push(tpl.id.clone());
                }
            }
        }
        if let Some(g) = q.giver {
            self.events.push(QuestEvent::Available {
                quest: tpl.id.clone(),
                giver: g,
            });
        }
        self.available.insert(tpl.id.clone(), q);
        // Java ignores the objective instance returned here; keeping it is harmless and lets a
        // counting first objective work.
        self.start_objective(tpl, colony, 0);
    }

    /// `QuestInstance.isValid`.
    fn is_valid(&self, reg: &QuestRegistry, colony: &dyn QuestColony, q: &QuestInstance) -> bool {
        let citizens = colony.citizens();
        let Some(g) = q.giver else { return false };
        if !citizens.contains(&g) || q.participants.iter().any(|p| !citizens.contains(p)) {
            return false;
        }
        let timeout = reg.get(&q.id).map_or(10, |t| t.timeout);
        colony.day() - q.assignment_start < timeout
    }

    /// `startObjective`: opens the target's dialogue and sets up counting objectives. Objectives
    /// already satisfied (`count-existing` buildings, finished research) advance at once.
    fn start_objective(&mut self, tpl: &QuestTemplate, colony: &dyn QuestColony, idx: usize) {
        let Some(obj) = tpl.objectives.get(idx) else {
            return;
        };
        let Some(q) = self.get_mut(&tpl.id) else {
            return;
        };
        q.progress = None;
        if let Some(c) = q.target(obj.target) {
            let ev = QuestEvent::OpenDialogue {
                quest: tpl.id.clone(),
                citizen: c,
                objective: idx,
            };
            self.events.push(ev);
        }
        let q = self.get_mut(&tpl.id).unwrap();
        let player = q.player;
        match &obj.kind {
            ObjectiveKind::BuildBuilding {
                building,
                lvl,
                qty,
                count_existing,
                next,
            } => {
                let mut count = 0;
                if *count_existing {
                    for (b, l) in colony.buildings() {
                        if &b == building {
                            if *qty > 0 {
                                count += u32::from(l >= *lvl);
                            } else {
                                count += l;
                            }
                        }
                    }
                }
                q.progress = Some(count);
                let done = if *qty > 0 {
                    count >= *qty
                } else {
                    count >= *lvl
                };
                if *count_existing && done {
                    self.advance(tpl, colony, player, *next);
                }
            }
            ObjectiveKind::KillEntity { .. }
            | ObjectiveKind::BreakBlock { .. }
            | ObjectiveKind::PlaceBlock { .. } => {
                q.progress = Some(0);
            }
            ObjectiveKind::Research { research, next } => {
                if colony.research_complete(research) {
                    self.advance(tpl, colony, player, *next);
                }
            }
            ObjectiveKind::Dialogue { .. } | ObjectiveKind::Delivery { .. } => {}
        }
    }

    /// `QuestInstance.advanceObjective(player, next)`.
    pub fn advance(
        &mut self,
        tpl: &QuestTemplate,
        colony: &dyn QuestColony,
        player: Option<PlayerId>,
        next: i64,
    ) {
        let Some(q) = self.get(&tpl.id).cloned() else {
            return;
        };
        if let Some(obj) = tpl.objectives.get(q.objective) {
            for &i in &obj.unlocks_rewards {
                if let Some(r) = tpl.rewards.get(i) {
                    self.apply_reward(&q, player, r);
                }
            }
        }
        if next < 0 {
            self.complete(&tpl.id);
            return;
        }
        if q.objective == 0 {
            // onStart + attemptAcceptQuest
            let day = colony.day();
            if let Some(m) = self.get_mut(&tpl.id) {
                m.assignment_start = day;
                m.player = player;
            }
            if self.available.contains_key(&tpl.id) {
                let q2 = self.available[&tpl.id].clone();
                let citizens = colony.citizens();
                let valid = q2.giver.is_some_and(|g| citizens.contains(&g))
                    && q2.participants.iter().all(|p| citizens.contains(p));
                if valid {
                    let q2 = self.available.remove(&tpl.id).unwrap();
                    self.in_progress.insert(tpl.id.clone(), q2);
                    self.events.push(QuestEvent::Accepted {
                        quest: tpl.id.clone(),
                        player,
                    });
                }
            }
        }
        let next = next as usize;
        let Some(m) = self.get_mut(&tpl.id) else {
            return;
        };
        m.objective = next;
        if next >= tpl.objectives.len() {
            self.complete(&tpl.id);
            return;
        }
        self.start_objective(tpl, colony, next);
    }

    fn apply_reward(&mut self, q: &QuestInstance, player: Option<PlayerId>, r: &Reward) {
        let citizens = match r {
            Reward::Happiness { target, .. } | Reward::Skill { target, .. } => {
                q.target(*target).into_iter().collect()
            }
            Reward::Relationship {
                target1, target2, ..
            } => [q.target(*target1), q.target(*target2)]
                .into_iter()
                .flatten()
                .collect(),
            _ => Vec::new(),
        };
        match r {
            Reward::UnlockQuest { quest } => self.unlocked.push(quest.clone()),
            Reward::QuestReputation { qty } => self.reputation += qty,
            _ => {}
        }
        self.events.push(QuestEvent::Reward {
            quest: q.id.clone(),
            player,
            reward: r.clone(),
            citizens,
        });
    }

    /// `completeQuest` + `QuestInstance.onCompletion`.
    fn complete(&mut self, quest: &str) {
        let q = self
            .in_progress
            .remove(quest)
            .or_else(|| self.available.remove(quest));
        let Some(q) = q else { return };
        *self.finished.entry(quest.to_owned()).or_default() += 1;
        for c in q.giver.into_iter().chain(q.participants.iter().copied()) {
            let d = self.citizens.entry(c).or_default();
            if let Some(i) = d.available.iter().position(|x| x == quest) {
                d.available.remove(i);
                d.finished.push(quest.to_owned());
            } else if let Some(i) = d.participating.iter().position(|x| x == quest) {
                d.participating.remove(i);
                d.finished_participation.push(quest.to_owned());
            }
        }
        self.events.push(QuestEvent::Completed {
            quest: quest.to_owned(),
            player: q.player,
        });
    }

    /// `QuestInstance.onDeletion`: cancels the quest; it can be offered again later.
    pub fn delete(&mut self, _reg: &QuestRegistry, quest: &str) {
        let q = self
            .available
            .remove(quest)
            .or_else(|| self.in_progress.remove(quest));
        let Some(q) = q else { return };
        for c in q.giver.into_iter().chain(q.participants.iter().copied()) {
            if let Some(d) = self.citizens.get_mut(&c) {
                d.available.retain(|x| x != quest);
                d.participating.retain(|x| x != quest);
            }
        }
        self.events.push(QuestEvent::Deleted {
            quest: quest.to_owned(),
        });
    }

    /// A citizen left the colony or died: its quest data goes away (quests are dropped on the next tick).
    pub fn remove_citizen(&mut self, id: CitizenId) {
        self.citizens.remove(&id);
    }

    // --- dialogues -------------------------------------------------------------------------

    /// Opens the quest dialogue of `citizen` for the quest's current objective, if the citizen is
    /// its target (`QuestDialogueInteraction` / `QuestDeliveryInteraction`).
    pub fn open(
        &self,
        reg: &QuestRegistry,
        quest: &str,
        citizen: CitizenId,
        inv: &dyn Inventory,
    ) -> Option<Conversation> {
        let q = self.get(quest)?;
        let tpl = reg.get(quest)?;
        let obj = tpl.objectives.get(q.objective)?;
        if q.target(obj.target) != Some(citizen)
            || !self.citizens.get(&citizen)?.is_participant(quest)
        {
            return None;
        }
        let start = delivery_tree(obj, inv);
        Some(Conversation {
            quest: quest.to_owned(),
            citizen,
            objective: q.objective,
            current: start.clone(),
            start,
        })
    }

    /// The player picks option `option` (`onServerResponseTriggered`).
    pub fn respond(
        &mut self,
        reg: &QuestRegistry,
        colony: &dyn QuestColony,
        conv: &mut Conversation,
        option: usize,
        player: PlayerId,
        inv: &mut dyn Inventory,
    ) -> Reply {
        let Some(tpl) = reg.get(&conv.quest) else {
            return Reply::Done;
        };
        if self
            .get(&conv.quest)
            .is_none_or(|q| q.objective != conv.objective)
        {
            return Reply::Done;
        }
        let obj = &tpl.objectives[conv.objective];
        let delivery = matches!(obj.kind, ObjectiveKind::Delivery { .. });
        if delivery {
            conv.current = delivery_tree(obj, inv);
            conv.start = conv.current.clone();
        }
        let Some(answer) = conv.current.option(option).cloned() else {
            return Reply::Show(conv.current.clone());
        };
        match answer {
            Answer::Dialogue(d) => {
                conv.current = d.clone();
                Reply::Show(d)
            }
            Answer::Close => {
                conv.current = conv.start.clone();
                Reply::Closed
            }
            Answer::GoTo(next) => {
                if let ObjectiveKind::Delivery {
                    item,
                    nbt,
                    qty,
                    any_nbt,
                    ..
                } = &obj.kind
                {
                    let ok = inv.count(item, nbt.as_deref(), *any_nbt) >= *qty
                        && inv.take(item, nbt.as_deref(), *any_nbt, *qty);
                    if !ok {
                        conv.current = conv.start.clone();
                        return Reply::Closed;
                    }
                }
                self.advance(tpl, colony, Some(player), next);
                Reply::Done
            }
            // In a delivery Java only closes the interaction here and keeps the quest; the answer
            // says "cancel", so this cancels it in both cases.
            Answer::Cancel => {
                self.delete(reg, &conv.quest);
                Reply::Done
            }
        }
    }

    // --- objective events ------------------------------------------------------------------

    fn count_event(
        &mut self,
        reg: &QuestRegistry,
        colony: &dyn QuestColony,
        player: PlayerId,
        pick: &dyn Fn(&ObjectiveKind) -> Option<(u32, i64)>,
    ) {
        let ids: Vec<String> = self.in_progress.keys().cloned().collect();
        for id in ids {
            let Some(tpl) = reg.get(&id) else { continue };
            let q = &self.in_progress[&id];
            if q.player != Some(player) {
                continue;
            }
            let Some((qty, next)) = tpl.objectives.get(q.objective).and_then(|o| pick(&o.kind))
            else {
                continue;
            };
            let q = self.in_progress.get_mut(&id).unwrap();
            let n = q.progress.get_or_insert(0);
            if *n >= qty {
                continue;
            }
            *n += 1;
            if *n >= qty {
                self.advance(tpl, colony, Some(player), next);
            }
        }
    }

    /// The assigned player killed an entity.
    pub fn on_entity_kill(
        &mut self,
        reg: &QuestRegistry,
        colony: &dyn QuestColony,
        player: PlayerId,
        entity: &str,
    ) {
        self.count_event(reg, colony, player, &|k| match k {
            ObjectiveKind::KillEntity {
                entity: e,
                qty,
                next,
            } if e == entity => Some((*qty, *next)),
            _ => None,
        });
    }

    pub fn on_block_break(
        &mut self,
        reg: &QuestRegistry,
        colony: &dyn QuestColony,
        player: PlayerId,
        block: &str,
    ) {
        self.count_event(reg, colony, player, &|k| match k {
            ObjectiveKind::BreakBlock {
                block: b,
                qty,
                next,
            } if b == block => Some((*qty, *next)),
            _ => None,
        });
    }

    pub fn on_block_place(
        &mut self,
        reg: &QuestRegistry,
        colony: &dyn QuestColony,
        player: PlayerId,
        block: &str,
    ) {
        self.count_event(reg, colony, player, &|k| match k {
            ObjectiveKind::PlaceBlock {
                block: b,
                qty,
                next,
            } if b == block => Some((*qty, *next)),
            _ => None,
        });
    }

    /// A building of the colony reached `level` (`onBuildingUpgrade`).
    pub fn on_building_upgrade(
        &mut self,
        reg: &QuestRegistry,
        colony: &dyn QuestColony,
        building: &str,
        level: u32,
    ) {
        let ids: Vec<String> = self
            .available
            .keys()
            .chain(self.in_progress.keys())
            .cloned()
            .collect();
        for id in ids {
            let Some(tpl) = reg.get(&id) else { continue };
            let Some(q) = self.get(&id) else { continue };
            let Some(ObjectiveKind::BuildBuilding {
                building: b,
                lvl,
                qty,
                next,
                ..
            }) = tpl.objectives.get(q.objective).map(|o| &o.kind)
            else {
                continue;
            };
            if b != building {
                continue;
            }
            let player = q.player;
            let q = self.get_mut(&id).unwrap();
            let n = q.progress.get_or_insert(0);
            let goal = if *qty > 0 { *qty } else { *lvl };
            if *n >= goal {
                continue;
            }
            if *qty == 0 || level >= *lvl {
                *n += 1;
            }
            if *n >= goal {
                self.advance(tpl, colony, player, *next);
            }
        }
    }

    /// The colony finished a research.
    pub fn on_research_complete(
        &mut self,
        reg: &QuestRegistry,
        colony: &dyn QuestColony,
        research: &str,
    ) {
        let ids: Vec<String> = self
            .available
            .keys()
            .chain(self.in_progress.keys())
            .cloned()
            .collect();
        for id in ids {
            let Some(tpl) = reg.get(&id) else { continue };
            let Some(q) = self.get(&id) else { continue };
            if let Some(ObjectiveKind::Research { research: r, next }) =
                tpl.objectives.get(q.objective).map(|o| &o.kind)
                && r == research
            {
                let player = q.player;
                self.advance(tpl, colony, player, *next);
            }
        }
    }
}

fn delivery_tree(obj: &crate::template::Objective, inv: &dyn Inventory) -> Dialogue {
    if let ObjectiveKind::Delivery {
        item,
        nbt,
        qty,
        any_nbt,
        ..
    } = &obj.kind
        && inv.count(item, nbt.as_deref(), *any_nbt) >= *qty
    {
        return obj.ready_dialogue().unwrap();
    }
    obj.dialogue()
}

#[cfg(test)]
mod save_tests {
    use super::*;

    #[test]
    fn quest_instance_round_trip() {
        let q = QuestInstance {
            id: "minecolonies:tutorial/welcome".into(),
            giver: Some(3),
            participants: vec![4, 7],
            assignment_start: 12,
            objective: 2,
            progress: Some(5),
            player: Some(0x0123_4567_89ab_cdef_fedc_ba98_7654_3210),
        };
        let v = q.to_json();
        assert_eq!(v["questgiver"], 3);
        assert_eq!(v["objective"]["quantity"], 5);
        assert_eq!(v["player"][0], 0x0123_4567);
        assert_eq!(QuestInstance::from_json(&v), Some(q));
        // Without a player or counting objective those keys are absent.
        let mut plain = QuestInstance::from_json(&v).unwrap();
        plain.player = None;
        plain.progress = None;
        let v = plain.to_json();
        assert!(v.get("player").is_none() && v.get("objective").is_none());
        // Unknown quests are dropped on load.
        let mut m = QuestManager::default();
        m.read_json(
            &QuestRegistry::default(),
            &serde_json::json!({"availquests": [v], "questreputation": 1.5,
                "unlockedquests": [{"id": "a:b"}]}),
        );
        assert!(m.available.is_empty());
        assert_eq!(
            (m.reputation, m.unlocked.clone()),
            (1.5, vec!["a:b".to_owned()])
        );
        assert_eq!(m.to_json()["unlockedquests"][0]["id"], "a:b");
    }
}
