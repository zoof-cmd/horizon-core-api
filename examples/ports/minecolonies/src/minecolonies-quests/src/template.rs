//! Quest templates as loaded from `data/<namespace>/colony/quests/**.json`.
//! Port of `QuestJsonListener`, `QuestTemplate`, the trigger, objective, dialogue and reward templates.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value};

use crate::expr::{self, Expr};

/// A translatable text: key plus arguments (item, entity or building ids, numbers).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub key: String,
    pub args: Vec<String>,
}

impl Text {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            args: Vec::new(),
        }
    }
    fn with(key: &str, args: &[&dyn ToString]) -> Self {
        Self {
            key: key.to_owned(),
            args: args.iter().map(|a| a.to_string()).collect(),
        }
    }
}

/// `IQuestTriggerTemplate`.
#[derive(Debug, Clone, PartialEq)]
pub enum Trigger {
    /// `minecolonies:random`: true with chance `500 / rarity` per colony check.
    Random { rarity: i64 },
    /// `minecolonies:state`: matches a path in the colony save data.
    State {
        path: Vec<String>,
        matcher: Value,
        count: i64,
    },
    /// `minecolonies:citizen`: picks a citizen matching `match` and not `notmatch`.
    Citizen {
        matcher: Option<Value>,
        not_matcher: Option<Value>,
    },
    /// `minecolonies:unlock`: the quest was unlocked by a reward.
    Unlock,
    /// `minecolonies:questreputation`.
    QuestReputation { min: f64 },
    /// `minecolonies:worlddifficulty`.
    WorldDifficulty { difficulty: String },
}

/// What a dialogue answer leads to (`IQuestDialogueAnswer`).
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// `minecolonies:dialogue`: another dialogue step.
    Dialogue(Dialogue),
    /// `minecolonies:return`: closes the window (`CloseUIDialogueAnswer`).
    Close,
    /// `minecolonies:cancel`: deletes the quest.
    Cancel,
    /// `minecolonies:advanceobjective`: go to objective `go-to` (-1 completes the quest).
    GoTo(i64),
}

/// `DialogueElement`.
#[derive(Debug, Clone, PartialEq)]
pub struct Dialogue {
    pub text: Text,
    pub options: Vec<(Text, Answer)>,
}

impl Dialogue {
    fn parse(json: &Map<String, Value>) -> Result<Self, String> {
        let text = Text::new(str_field(json, "text")?);
        let mut options = Vec::new();
        for o in arr_field(json, "options")? {
            let o = o.as_object().ok_or("option is not an object")?;
            let answer = Text::new(str_field(o, "answer")?);
            let r = o
                .get("result")
                .and_then(Value::as_object)
                .ok_or("missing 'result'")?;
            let result = match rl(str_field(r, "type")?).as_str() {
                "minecolonies:dialogue" => Answer::Dialogue(Dialogue::parse(r)?),
                "minecolonies:return" => Answer::Close,
                "minecolonies:cancel" => Answer::Cancel,
                "minecolonies:advanceobjective" => Answer::GoTo(int_field(r, "go-to")?),
                t => return Err(format!("unknown answer type '{t}'")),
            };
            options.push((answer, result));
        }
        Ok(Self { text, options })
    }

    /// `getOptionResult`.
    pub fn option(&self, i: usize) -> Option<&Answer> {
        self.options.get(i).map(|o| &o.1)
    }
}

/// Counting objectives share this: what counts and where to go after.
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectiveKind {
    /// `minecolonies:dialogue`.
    Dialogue { dialogue: Dialogue },
    /// `minecolonies:delivery`: bring `qty` of `item` to the target.
    Delivery {
        item: String,
        nbt: Option<String>,
        qty: u32,
        next: i64,
        any_nbt: bool,
    },
    /// `minecolonies:buildbuilding`: `qty` buildings of level `lvl` (or, with qty 0, `lvl` levels in total).
    BuildBuilding {
        building: String,
        lvl: u32,
        qty: u32,
        count_existing: bool,
        next: i64,
    },
    /// `minecolonies:killentity`.
    KillEntity { entity: String, qty: u32, next: i64 },
    /// `minecolonies:breakblock`.
    BreakBlock { block: String, qty: u32, next: i64 },
    /// `minecolonies:placeblock`.
    PlaceBlock { block: String, qty: u32, next: i64 },
    /// `minecolonies:research`: the colony finishes a research.
    Research { research: String, next: i64 },
}

/// `IQuestObjectiveTemplate`.
#[derive(Debug, Clone, PartialEq)]
pub struct Objective {
    /// 0 = the quest giver, n = participant n.
    pub target: usize,
    /// Reward indices given when this objective is left (`unlocks-rewards`).
    pub unlocks_rewards: Vec<usize>,
    pub kind: ObjectiveKind,
}

const LATER: &str = "com.minecolonies.coremod.questobjectives.answer.later";
const CANCEL: &str = "com.minecolonies.coremod.questobjectives.answer.cancel";

impl Objective {
    /// The dialogue shown for this objective (`getDialogueTree`). For deliveries this is the
    /// "waiting" tree; see [`Self::ready_dialogue`].
    pub fn dialogue(&self) -> Dialogue {
        let simple = |text: Text| Dialogue {
            text,
            options: vec![
                (Text::new(LATER), Answer::Close),
                (Text::new(CANCEL), Answer::Cancel),
            ],
        };
        let q = "com.minecolonies.coremod.questobjectives";
        match &self.kind {
            ObjectiveKind::Dialogue { dialogue } => dialogue.clone(),
            ObjectiveKind::Delivery { item, .. } => Dialogue {
                text: Text::with(&format!("{q}.delivery.waiting"), &[item]),
                options: vec![
                    (Text::new(LATER), Answer::Close),
                    (
                        Text::new(format!("{q}.delivery.waiting.cancel")),
                        Answer::Cancel,
                    ),
                ],
            },
            ObjectiveKind::BuildBuilding {
                building,
                lvl,
                qty,
                count_existing,
                ..
            } => {
                let text = match (count_existing, *qty > 0) {
                    (true, true) => Text::with(
                        &format!("{q}.buildbuilding.existing"),
                        &[lvl, qty, building],
                    ),
                    (true, false) => Text::with(
                        &format!("{q}.buildbuilding.cumulative.existing"),
                        &[lvl, building],
                    ),
                    (false, true) => {
                        Text::with(&format!("{q}.buildbuilding"), &[qty, lvl, building])
                    }
                    (false, false) => {
                        Text::with(&format!("{q}.buildbuilding.cumulative"), &[lvl, building])
                    }
                };
                simple(text)
            }
            ObjectiveKind::KillEntity { entity, .. } => {
                simple(Text::with(&format!("{q}.kill"), &[entity]))
            }
            ObjectiveKind::BreakBlock { block, .. } => {
                simple(Text::with(&format!("{q}.breakblock"), &[block]))
            }
            ObjectiveKind::PlaceBlock { block, .. } => {
                simple(Text::with(&format!("{q}.placeblock"), &[block]))
            }
            ObjectiveKind::Research { research, .. } => {
                simple(Text::with(&format!("{q}.research"), &[research]))
            }
        }
    }

    /// Delivery dialogue when the player has the items.
    pub fn ready_dialogue(&self) -> Option<Dialogue> {
        let ObjectiveKind::Delivery { item, next, .. } = &self.kind else {
            return None;
        };
        let q = "com.minecolonies.coremod.questobjectives.delivery.ready";
        Some(Dialogue {
            text: Text::with(q, &[item]),
            options: vec![
                (Text::new(format!("{q}.give")), Answer::GoTo(*next)),
                (Text::new(format!("{q}.later")), Answer::Close),
            ],
        })
    }

    /// Where a counting objective goes when done.
    pub fn next(&self) -> Option<i64> {
        match &self.kind {
            ObjectiveKind::Dialogue { .. } => None,
            ObjectiveKind::Delivery { next, .. }
            | ObjectiveKind::BuildBuilding { next, .. }
            | ObjectiveKind::KillEntity { next, .. }
            | ObjectiveKind::BreakBlock { next, .. }
            | ObjectiveKind::PlaceBlock { next, .. }
            | ObjectiveKind::Research { next, .. } => Some(*next),
        }
    }

    fn parse(json: &Map<String, Value>) -> Result<Self, String> {
        let kind = rl(str_field(json, "type")?);
        let unlocks_rewards = match json.get("unlocks-rewards") {
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(Value::as_u64)
                .map(|i| i as usize)
                .collect(),
            _ => Vec::new(),
        };
        if kind == "minecolonies:dialogue" {
            return Ok(Self {
                target: int_field(json, "target")? as usize,
                unlocks_rewards,
                kind: ObjectiveKind::Dialogue {
                    dialogue: Dialogue::parse(json)?,
                },
            });
        }
        let d = json
            .get("details")
            .and_then(Value::as_object)
            .ok_or("missing 'details'")?;
        let target = int_field(d, "target")? as usize;
        let next = d
            .get("next-objective")
            .and_then(Value::as_i64)
            .unwrap_or(-1);
        let qty = || int_field(d, "qty").map(|q| q as u32);
        let kind = match kind.as_str() {
            "minecolonies:delivery" => ObjectiveKind::Delivery {
                item: rl(str_field(d, "item")?),
                nbt: d.get("nbt").and_then(Value::as_str).map(str::to_owned),
                qty: qty()?,
                next,
                any_nbt: d.get("nbt-mode").and_then(Value::as_str) == Some("any"),
            },
            "minecolonies:buildbuilding" => ObjectiveKind::BuildBuilding {
                building: rl(str_field(d, "type")?),
                lvl: int_field(d, "lvl")? as u32,
                qty: qty()?,
                count_existing: d
                    .get("count-existing")
                    .and_then(Value::as_bool)
                    .ok_or("missing 'count-existing'")?,
                next,
            },
            "minecolonies:killentity" => ObjectiveKind::KillEntity {
                entity: rl(str_field(d, "entity-type")?),
                qty: qty()?,
                next,
            },
            "minecolonies:breakblock" => ObjectiveKind::BreakBlock {
                block: rl(str_field(d, "block")?),
                qty: qty()?,
                next,
            },
            "minecolonies:placeblock" => ObjectiveKind::PlaceBlock {
                block: rl(str_field(d, "block")?),
                qty: qty()?,
                next,
            },
            // The research id is read from "type" (`BUILDING_KEY`) in Java.
            "minecolonies:research" => ObjectiveKind::Research {
                research: rl(str_field(d, "type")?),
                next,
            },
            t => return Err(format!("unknown objective type '{t}'")),
        };
        Ok(Self {
            target,
            unlocks_rewards,
            kind,
        })
    }
}

/// `IQuestRewardTemplate`. Targets: 0 = quest giver, n = participant n.
#[derive(Debug, Clone, PartialEq)]
pub enum Reward {
    /// Given to the player.
    Item {
        item: String,
        qty: u32,
        nbt: Option<String>,
    },
    /// Happiness modifier (weight 2.0) for `days`.
    Happiness {
        target: usize,
        qty: i64,
        days: i64,
    },
    Skill {
        target: usize,
        skill: String,
        qty: i64,
    },
    /// `couple` makes two single citizens partners, anything else separates them.
    Relationship {
        target1: usize,
        target2: usize,
        kind: String,
    },
    /// Adds to the nights since the last raid.
    Raid {
        change: i64,
    },
    QuestReputation {
        qty: f64,
    },
    UnlockQuest {
        quest: String,
    },
    ResearchComplete {
        research: String,
    },
}

impl Reward {
    fn parse(json: &Map<String, Value>) -> Result<Self, String> {
        let kind = rl(str_field(json, "type")?);
        let d = json
            .get("details")
            .and_then(Value::as_object)
            .ok_or("missing 'details'")?;
        Ok(match kind.as_str() {
            "minecolonies:item" => Reward::Item {
                item: rl(str_field(d, "item")?),
                qty: int_field(d, "qty")? as u32,
                nbt: d.get("nbt").and_then(Value::as_str).map(str::to_owned),
            },
            "minecolonies:happiness" => Reward::Happiness {
                target: int_field(d, "target")? as usize,
                qty: int_field(d, "qty")?,
                days: int_field(d, "days")?,
            },
            "minecolonies:skill" => Reward::Skill {
                target: int_field(d, "target")? as usize,
                skill: str_field(d, "skill")?.to_owned(),
                qty: int_field(d, "qty")?,
            },
            // Java reads the reward's own "type" ("minecolonies:relationship") instead of
            // details.type, so it can never make a couple; this reads details.type as intended.
            "minecolonies:relationship" => Reward::Relationship {
                target1: int_field(d, "target1")? as usize,
                target2: int_field(d, "target2")? as usize,
                kind: d
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            },
            "minecolonies:raid" => Reward::Raid {
                change: int_field(d, "change")?,
            },
            "minecolonies:questreputation" => Reward::QuestReputation {
                qty: d
                    .get("qty")
                    .and_then(Value::as_f64)
                    .ok_or("missing 'qty'")?,
            },
            "minecolonies:unlockquest" => Reward::UnlockQuest {
                quest: rl(str_field(d, "id")?),
            },
            "minecolonies:research" => Reward::ResearchComplete {
                research: rl(str_field(d, "id")?),
            },
            t => return Err(format!("unknown reward type '{t}'")),
        })
    }
}

/// `QuestTemplate`.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestTemplate {
    pub id: String,
    /// Translation key (or literal name).
    pub name: String,
    pub parents: Vec<String>,
    pub max_occurrences: u32,
    /// Days an unaccepted or running quest lives (`timeout`, default 10).
    pub timeout: i32,
    pub triggers: Vec<Trigger>,
    /// `triggerOrder`; `None` = all triggers in order. `Some(None)` = the order did not parse:
    /// Java then has no trigger function and the quest can never start.
    pub order: Option<Option<Expr>>,
    pub objectives: Vec<Objective>,
    pub rewards: Vec<Reward>,
}

impl QuestTemplate {
    /// `QuestJsonListener.loadDataFromJson`.
    pub fn parse(id: &str, json: &Value) -> Result<Self, String> {
        let json = json.as_object().ok_or("quest is not an object")?;
        let mut triggers = Vec::new();
        for t in arr_field(json, "triggers")? {
            let t = t.as_object().ok_or("trigger is not an object")?;
            let kind = rl(str_field(t, "type")?);
            let trig = match kind.as_str() {
                "minecolonies:random" => Trigger::Random {
                    rarity: int_field(t, "rarity")?,
                },
                "minecolonies:state" => {
                    let s = t
                        .get("state")
                        .and_then(Value::as_object)
                        .ok_or("missing 'state'")?;
                    Trigger::State {
                        path: str_field(s, "path")?
                            .split('/')
                            .map(str::to_owned)
                            .collect(),
                        matcher: s.get("match").cloned().ok_or("missing 'match'")?,
                        count: s.get("count").and_then(Value::as_i64).unwrap_or(1),
                    }
                }
                "minecolonies:citizen" => {
                    let s = t
                        .get("state")
                        .and_then(Value::as_object)
                        .ok_or("missing 'state'")?;
                    Trigger::Citizen {
                        matcher: s.get("match").cloned(),
                        not_matcher: s.get("notmatch").cloned(),
                    }
                }
                "minecolonies:unlock" => Trigger::Unlock,
                "minecolonies:questreputation" => Trigger::QuestReputation {
                    min: t
                        .get("qty")
                        .and_then(Value::as_f64)
                        .ok_or("missing 'qty'")?,
                },
                "minecolonies:worlddifficulty" => Trigger::WorldDifficulty {
                    difficulty: str_field(t, "difficulty")?.to_owned(),
                },
                k => return Err(format!("Failed loading triggers for type: {k}")),
            };
            triggers.push(trig);
        }
        let mut objectives = Vec::new();
        for o in arr_field(json, "objectives")? {
            let o = o.as_object().ok_or("objective is not an object")?;
            objectives
                .push(Objective::parse(o).map_err(|e| format!("Failed loading objectives: {e}"))?);
        }
        let mut rewards = Vec::new();
        for r in arr_field(json, "rewards")? {
            let r = r.as_object().ok_or("reward is not an object")?;
            rewards.push(Reward::parse(r).map_err(|e| format!("Failed loading rewards: {e}"))?);
        }
        let parents = arr_field(json, "parents")?
            .iter()
            .map(|p| {
                p.as_str()
                    .map(rl)
                    .ok_or_else(|| "Failed loading parents".to_owned())
            })
            .collect::<Result<_, _>>()?;
        let order = match json.get("triggerOrder").and_then(Value::as_str) {
            Some(o) if !o.is_empty() => Some(expr::parse(o, triggers.len()).ok()),
            _ => None,
        };
        Ok(Self {
            id: id.to_owned(),
            name: str_field(json, "name")?.to_owned(),
            parents,
            max_occurrences: json
                .get("max-occurrences")
                .and_then(Value::as_i64)
                .unwrap_or(1) as u32,
            timeout: json.get("timeout").and_then(Value::as_i64).unwrap_or(10) as i32,
            triggers,
            order,
            objectives,
            rewards,
        })
    }
}

/// All loaded quests (`GLOBAL_SERVER_QUESTS`) plus the files that failed to parse.
#[derive(Debug, Clone, Default)]
pub struct QuestRegistry {
    pub quests: BTreeMap<String, QuestTemplate>,
    pub errors: Vec<(String, String)>,
}

impl QuestRegistry {
    /// Parses every entry; broken quests are skipped (as Java logs and skips them).
    pub fn from_json(files: &BTreeMap<String, Value>) -> Self {
        let mut r = Self::default();
        for (id, v) in files {
            match QuestTemplate::parse(id, v) {
                Ok(q) => {
                    r.quests.insert(id.clone(), q);
                }
                Err(e) => r.errors.push((id.clone(), e)),
            }
        }
        r
    }

    pub fn get(&self, id: &str) -> Option<&QuestTemplate> {
        self.quests.get(id)
    }
}

/// Reads `data/<namespace>/colony/quests/**.json` from each datapack root (later roots override).
pub fn read_datapacks(roots: &[&Path]) -> std::io::Result<BTreeMap<String, Value>> {
    let mut out = BTreeMap::new();
    for root in roots {
        let data = root.join("data");
        let data = if data.is_dir() {
            data
        } else {
            root.to_path_buf()
        };
        for ns in std::fs::read_dir(&data)? {
            let ns = ns?;
            let folder = ns.path().join("colony").join("quests");
            if folder.is_dir() {
                read_folder(
                    &ns.file_name().to_string_lossy(),
                    &folder,
                    &folder,
                    &mut out,
                )?;
            }
        }
    }
    Ok(out)
}

fn read_folder(
    ns: &str,
    base: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, Value>,
) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            read_folder(ns, base, &p, out)?;
        } else if p.extension().is_some_and(|x| x == "json") {
            let rel = p
                .strip_prefix(base)
                .unwrap()
                .with_extension("")
                .to_string_lossy()
                .replace('\\', "/");
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&p)?).map_err(|e| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("{}: {e}", p.display()),
                )
            })?;
            out.insert(format!("{ns}:{rel}"), v);
        }
    }
    Ok(())
}

/// `ResourceLocation`: no namespace means `minecraft`.
pub fn rl(s: &str) -> String {
    if s.contains(':') {
        s.to_owned()
    } else {
        format!("minecraft:{s}")
    }
}

fn str_field<'a>(o: &'a Map<String, Value>, k: &str) -> Result<&'a str, String> {
    o.get(k)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing '{k}'"))
}

fn int_field(o: &Map<String, Value>, k: &str) -> Result<i64, String> {
    o.get(k)
        .and_then(Value::as_i64)
        .ok_or_else(|| format!("missing '{k}'"))
}

fn arr_field<'a>(o: &'a Map<String, Value>, k: &str) -> Result<&'a Vec<Value>, String> {
    o.get(k)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing '{k}'"))
}
