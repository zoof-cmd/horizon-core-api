//! Loads and plays MineColonies' quests. Run with
//! `MINECOLONIES_QUESTS=<minecolonies>/src/main/resources` (the folder holding `data/`); skipped otherwise.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use minecolonies_quests::{
    Answer, CitizenId, Dialogue, Inventory, ObjectiveKind, QuestColony, QuestEvent, QuestManager,
    QuestRegistry, Reply, Reward, read_datapacks,
};
use serde_json::{Value, json};

fn registry() -> Option<QuestRegistry> {
    let root = PathBuf::from(std::env::var_os("MINECOLONIES_QUESTS")?);
    Some(QuestRegistry::from_json(&read_datapacks(&[&root]).unwrap()))
}

#[test]
fn loads_all_quests() {
    let Some(reg) = registry() else { return };
    assert!(reg.errors.is_empty(), "{:#?}", reg.errors);
    assert_eq!(reg.quests.len(), 37);
    for q in reg.quests.values() {
        assert!(
            !matches!(q.order, Some(None)),
            "{}: trigger order does not parse",
            q.id
        );
        for o in &q.objectives {
            if let Some(n) = o.next() {
                assert!(n >= -1, "{}", q.id);
            }
        }
    }
}

struct TestColony {
    day: i32,
    seed: u64,
    citizens: BTreeMap<CitizenId, Value>,
    buildings: Vec<(String, u32)>,
    research: BTreeSet<String>,
}

impl QuestColony for TestColony {
    fn day(&self) -> i32 {
        self.day
    }
    fn citizens(&self) -> Vec<CitizenId> {
        self.citizens.keys().copied().collect()
    }
    fn citizen_data(&self, id: CitizenId) -> Option<Value> {
        self.citizens.get(&id).cloned()
    }
    fn colony_data(&self) -> Value {
        let b: Vec<Value> = self
            .buildings
            .iter()
            .map(|(t, l)| json!({"type": t, "level": l}))
            .collect();
        json!({"buildingManager": {"buildings": b}})
    }
    fn buildings(&self) -> Vec<(String, u32)> {
        self.buildings.clone()
    }
    fn research_complete(&self, r: &str) -> bool {
        self.research.contains(r)
    }
    fn random(&mut self, bound: u32) -> u32 {
        // xorshift64
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed % u64::from(bound.max(1))) as u32
    }
}

/// A player with endless items.
struct Bottomless(u64);
impl Inventory for Bottomless {
    fn count(&self, _: &str, _: Option<&str>, _: bool) -> u32 {
        u32::MAX
    }
    fn take(&mut self, _: &str, _: Option<&str>, _: bool, qty: u32) -> bool {
        self.0 += u64::from(qty);
        true
    }
}

/// Option indices leading to the nearest objective after `current` (natural progression); failing that, to any that ends the quest.
fn plan(d: &Dialogue, current: usize) -> Option<Vec<usize>> {
    fn collect(
        d: &Dialogue,
        path: &mut Vec<usize>,
        out: &mut Vec<(i64, Vec<usize>)>,
        depth: usize,
    ) {
        if depth > 10 {
            return;
        }
        for (i, (_, a)) in d.options.iter().enumerate() {
            path.push(i);
            match a {
                Answer::GoTo(n) => out.push((*n, path.clone())),
                Answer::Dialogue(sub) => collect(sub, path, out, depth + 1),
                _ => {}
            }
            path.pop();
        }
    }
    let mut all = Vec::new();
    collect(d, &mut Vec::new(), &mut all, 0);
    let forward = all
        .iter()
        .filter(|(n, _)| *n > current as i64)
        .min_by_key(|(n, _)| *n);
    forward
        .or_else(|| all.iter().find(|(n, _)| *n < 0))
        .map(|(_, p)| p.clone())
}

#[test]
fn colony_plays_through_quests() {
    let Some(reg) = registry() else { return };
    // Every job and building the quests mention.
    let mut jobs = BTreeSet::new();
    let mut state_buildings = BTreeSet::new();
    for q in reg.quests.values() {
        for t in &q.triggers {
            match t {
                minecolonies_quests::Trigger::Citizen {
                    matcher: Some(m), ..
                } => {
                    if let Some(j) = m.pointer("/job/type").and_then(Value::as_str) {
                        jobs.insert(j.to_owned());
                    }
                }
                minecolonies_quests::Trigger::State { matcher, .. } => {
                    if let Some(b) = matcher.get("type").and_then(Value::as_str) {
                        state_buildings.insert(b.to_owned());
                    }
                }
                _ => {}
            }
        }
    }
    let mut citizens = BTreeMap::new();
    let mut id = 1;
    for j in &jobs {
        for female in [false, true] {
            citizens.insert(
                id,
                json!({"female": female, "child": false, "job": {"type": j}}),
            );
            id += 1;
        }
    }
    for _ in 0..6 {
        citizens.insert(id, json!({"female": false, "child": true}));
        id += 1;
        citizens.insert(id, json!({"female": true, "child": false}));
        id += 1;
    }
    let mut colony = TestColony {
        day: 0,
        seed: 0x2545_f491_4f6c_dd1d,
        citizens,
        buildings: state_buildings.iter().map(|b| (b.clone(), 3)).collect(),
        research: BTreeSet::new(),
    };
    let mut qm = QuestManager::new();
    let mut inv = Bottomless(0);
    let player = 7;
    let mut rewards = 0;
    for tick in 0..20_000u32 {
        colony.day = (tick / 48) as i32;
        qm.tick(&reg, &mut colony);
        let open: Vec<String> = qm
            .available
            .keys()
            .chain(qm.in_progress.keys())
            .cloned()
            .collect();
        for qid in open {
            let tpl = reg.get(&qid).unwrap();
            let Some(q) = qm.get(&qid).cloned() else {
                continue;
            };
            let obj = &tpl.objectives[q.objective];
            match &obj.kind {
                ObjectiveKind::Dialogue { .. } | ObjectiveKind::Delivery { .. } => {
                    let target = q.target(obj.target).unwrap();
                    let Some(mut conv) = qm.open(&reg, &qid, target, &inv) else {
                        continue;
                    };
                    let Some(path) = plan(&conv.current.clone(), q.objective) else {
                        panic!("{qid}: no way forward at objective {}", q.objective)
                    };
                    for i in path {
                        match qm.respond(&reg, &colony, &mut conv, i, player, &mut inv) {
                            Reply::Show(_) => {}
                            _ => break,
                        }
                    }
                }
                ObjectiveKind::BuildBuilding {
                    building, lvl, qty, ..
                } => {
                    for _ in 0..(*qty).max(*lvl) {
                        colony.buildings.push((building.clone(), *lvl));
                        qm.on_building_upgrade(&reg, &colony, building, *lvl);
                    }
                }
                ObjectiveKind::KillEntity { entity, qty, .. } => {
                    for _ in 0..*qty {
                        qm.on_entity_kill(&reg, &colony, player, entity);
                    }
                }
                ObjectiveKind::BreakBlock { block, qty, .. } => {
                    for _ in 0..*qty {
                        qm.on_block_break(&reg, &colony, player, block);
                    }
                }
                ObjectiveKind::PlaceBlock { block, qty, .. } => {
                    for _ in 0..*qty {
                        qm.on_block_place(&reg, &colony, player, block);
                    }
                }
                ObjectiveKind::Research { research, .. } => {
                    colony.research.insert(research.clone());
                    qm.on_research_complete(&reg, &colony, research);
                }
            }
        }
        for ev in qm.take_events() {
            if let QuestEvent::Reward { reward, .. } = ev {
                rewards += 1;
                if let Reward::ResearchComplete { research } = reward {
                    colony.research.insert(research);
                }
            }
        }
    }
    if std::env::var_os("QUEST_DEBUG").is_some() {
        eprintln!(
            "available {:#?}\nin progress {:#?}\nunlocked {:?}",
            qm.available, qm.in_progress, qm.unlocked
        );
    }
    let done: BTreeSet<&String> = qm.finished.keys().collect();
    let tutorial: Vec<&String> = reg
        .quests
        .keys()
        .filter(|k| k.contains(":tutorial/"))
        .collect();
    let missing: Vec<_> = tutorial.iter().filter(|k| !done.contains(**k)).collect();
    eprintln!(
        "finished {} of {} quests ({} completions, {} rewards, {} items delivered); not finished: {:?}",
        done.len(),
        reg.quests.len(),
        qm.finished.values().sum::<u32>(),
        rewards,
        inv.0,
        reg.quests
            .keys()
            .filter(|k| !done.contains(k))
            .collect::<Vec<_>>()
    );
    assert!(
        missing.is_empty(),
        "tutorial quests not finished: {missing:?}"
    );
    // The only quest left is the documentation template, which waits for an unlock nobody gives.
    let left: Vec<&String> = reg.quests.keys().filter(|k| !done.contains(k)).collect();
    assert_eq!(left, ["minecolonies:template/questtemplate"]);
}
