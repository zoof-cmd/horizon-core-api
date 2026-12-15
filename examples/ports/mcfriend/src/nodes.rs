//! TreeTask entry/walk engine. Concrete game Actions remain separate.
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Task,
    Take,
    Ask,
    Act,
    End,
    Answer(String),
    Call(String),
}
#[derive(Clone, Debug)]
pub struct Node {
    pub kind: Kind,
    pub arrows: BTreeMap<String, i32>,
}
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub start: Option<i32>,
    pub nodes: BTreeMap<i32, Node>,
}
#[derive(Clone, Debug, Default)]
pub struct Tree {
    pub main: String,
    pub sheets: HashMap<String, Sheet>,
}
impl Tree {
    pub fn validate(&self) -> Result<(), String> {
        let main = self.sheets.get(&self.main).ok_or("missing main sheet")?;
        let start = main
            .start
            .and_then(|id| main.nodes.get(&id))
            .ok_or("missing main start")?;
        if start.kind != Kind::Task {
            return Err("main sheet must begin with TASK".into());
        }
        for (name, sheet) in &self.sheets {
            for (id, node) in &sheet.nodes {
                let ends = matches!(node.kind, Kind::End | Kind::Answer(_));
                if ends != node.arrows.is_empty() {
                    return Err(format!("{name}:{id}: invalid outgoing arrows"));
                }
                for target in node.arrows.values() {
                    if !sheet.nodes.contains_key(target) {
                        return Err(format!("{name}:{id}: missing target {target}"));
                    }
                }
                if let Kind::Call(target) = &node.kind {
                    if !self.sheets.contains_key(target) {
                        return Err(format!("{name}:{id}: missing sheet {target}"));
                    }
                }
            }
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Running,
    Done(String),
}
impl Step {
    pub fn done() -> Self {
        Self::Done(String::new())
    }
}

type Address = (String, i32);
pub trait Actions {
    fn ask(&mut self, sheet: &str, node: i32) -> Result<String, String>;
    fn start(&mut self, sheet: &str, node: i32) -> Result<Step, String>;
    fn tick(&mut self, sheet: &str, node: i32) -> Result<Step, String>;
    fn stop(&mut self, sheet: &str, node: i32) -> Result<(), String>;
}

impl Tree {
    fn node(&self, at: &Address) -> Result<&Node, String> {
        self.sheets
            .get(&at.0)
            .and_then(|s| s.nodes.get(&at.1))
            .ok_or_else(|| format!("missing node {}:{}", at.0, at.1))
    }
    fn start_at(&self, sheet: &str) -> Result<Address, String> {
        let id = self
            .sheets
            .get(sheet)
            .and_then(|s| s.start)
            .ok_or("missing sheet start")?;
        Ok((sheet.to_owned(), id))
    }
    fn next(&self, at: &Address, answer: &str) -> Result<Address, String> {
        let id = self
            .node(at)?
            .arrows
            .get(answer)
            .copied()
            .ok_or_else(|| format!("{}:{}: no arrow for {answer:?}", at.0, at.1))?;
        Ok((at.0.clone(), id))
    }
    /// Entry only evaluates conditions; no action is started in `claims`.
    fn entry(&self, driver: &mut impl Actions) -> Result<Option<(Address, Vec<Address>)>, String> {
        let mut at = self.start_at(&self.main)?;
        let mut calls = Vec::new();
        for _ in 0..=256 {
            match &self.node(&at)?.kind {
                Kind::Task | Kind::Take => at = self.next(&at, "")?,
                Kind::Ask => {
                    let answer = driver.ask(&at.0, at.1)?;
                    at = self.next(&at, &answer)?;
                }
                Kind::Call(sheet) => {
                    calls.push(at.clone());
                    at = self.start_at(sheet)?;
                }
                Kind::Answer(answer) => {
                    at = self.next(&calls.pop().ok_or("answer without call")?, answer)?;
                }
                Kind::Act => return Ok(Some((at, calls))),
                Kind::End => return Ok(None),
            }
        }
        Err("more than 256 nodes before first action".into())
    }
    pub fn claims(&self, driver: &mut impl Actions) -> Result<bool, String> {
        Ok(self.entry(driver)?.is_some())
    }
}

#[derive(Default)]
pub struct TreeTask {
    at: Option<Address>,
    calls: Vec<Address>,
    started: bool,
    finished: bool,
}
impl TreeTask {
    pub fn begin(&mut self, tree: &Tree, driver: &mut impl Actions) -> Result<(), String> {
        *self = Self::default();
        if let Some((at, calls)) = tree.entry(driver)? {
            self.at = Some(at);
            self.calls = calls;
        } else {
            self.finished = true;
        }
        Ok(())
    }
    pub fn done(&self) -> bool {
        self.finished || self.at.is_none()
    }
    pub fn tick(&mut self, tree: &Tree, driver: &mut impl Actions) -> Result<(), String> {
        if self.done() {
            return Ok(());
        }
        let mut started_now = HashSet::new();
        for _ in 0..=256 {
            let at = self.at.clone().ok_or("missing current node")?;
            match &tree.node(&at)?.kind {
                Kind::Task | Kind::Take => self.at = Some(tree.next(&at, "")?),
                Kind::Ask => {
                    let answer = driver.ask(&at.0, at.1)?;
                    self.at = Some(tree.next(&at, &answer)?);
                }
                Kind::Call(sheet) => {
                    self.calls.push(at);
                    self.at = Some(tree.start_at(sheet)?);
                }
                Kind::Answer(answer) => {
                    self.at =
                        Some(tree.next(&self.calls.pop().ok_or("answer without call")?, answer)?);
                }
                Kind::Act => {
                    let step = if self.started {
                        driver.tick(&at.0, at.1)?
                    } else {
                        if !started_now.insert(at.clone()) {
                            return Ok(());
                        }
                        self.started = true;
                        driver.start(&at.0, at.1)?
                    };
                    match step {
                        Step::Running => return Ok(()),
                        Step::Done(answer) => {
                            self.started = false;
                            self.at = Some(tree.next(&at, &answer)?);
                        }
                    }
                }
                Kind::End => {
                    self.finished = true;
                    return Ok(());
                }
            }
        }
        Err("more than 256 nodes in a tick".into())
    }
    pub fn end(&mut self, tree: &Tree, driver: &mut impl Actions) -> Result<(), String> {
        if self.started {
            if let Some(at) = &self.at {
                if matches!(tree.node(at)?.kind, Kind::Act) {
                    driver.stop(&at.0, at.1)?;
                }
            }
        }
        *self = Self::default();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Driver {
        calls: Vec<&'static str>,
    }
    impl Actions for Driver {
        fn ask(&mut self, _: &str, _: i32) -> Result<String, String> {
            Ok("yes".into())
        }
        fn start(&mut self, _: &str, _: i32) -> Result<Step, String> {
            self.calls.push("start");
            Ok(Step::Running)
        }
        fn tick(&mut self, _: &str, _: i32) -> Result<Step, String> {
            self.calls.push("tick");
            Ok(Step::done())
        }
        fn stop(&mut self, _: &str, _: i32) -> Result<(), String> {
            self.calls.push("stop");
            Ok(())
        }
    }
    #[test]
    fn entry_does_not_start_actions_and_walks_until_wait() {
        let sheet = Sheet {
            start: Some(1),
            nodes: BTreeMap::from([
                (
                    1,
                    Node {
                        kind: Kind::Task,
                        arrows: BTreeMap::from([("".into(), 2)]),
                    },
                ),
                (
                    2,
                    Node {
                        kind: Kind::Ask,
                        arrows: BTreeMap::from([("yes".into(), 3)]),
                    },
                ),
                (
                    3,
                    Node {
                        kind: Kind::Act,
                        arrows: BTreeMap::from([("".into(), 4)]),
                    },
                ),
                (
                    4,
                    Node {
                        kind: Kind::End,
                        arrows: BTreeMap::new(),
                    },
                ),
            ]),
        };
        let tree = Tree {
            main: "main".into(),
            sheets: HashMap::from([("main".into(), sheet)]),
        };
        let mut driver = Driver::default();
        assert!(tree.claims(&mut driver).unwrap());
        assert!(driver.calls.is_empty());
        let mut task = TreeTask::default();
        task.begin(&tree, &mut driver).unwrap();
        task.tick(&tree, &mut driver).unwrap();
        assert!(!task.done());
        task.tick(&tree, &mut driver).unwrap();
        assert!(task.done());
        assert_eq!(driver.calls, ["start", "tick"]);
    }
    #[test]
    fn rejects_condition_only_cycle() {
        let sheet = Sheet {
            start: Some(1),
            nodes: BTreeMap::from([(
                1,
                Node {
                    kind: Kind::Task,
                    arrows: BTreeMap::from([("".into(), 1)]),
                },
            )]),
        };
        let tree = Tree {
            main: "main".into(),
            sheets: HashMap::from([("main".into(), sheet)]),
        };
        assert!(tree.claims(&mut Driver::default()).is_err());
    }
    #[test]
    fn validates_edges_and_end_nodes() {
        let mut sheet = Sheet {
            start: Some(1),
            ..Default::default()
        };
        sheet.nodes.insert(
            1,
            Node {
                kind: Kind::Task,
                arrows: BTreeMap::from([("".into(), 2)]),
            },
        );
        sheet.nodes.insert(
            2,
            Node {
                kind: Kind::End,
                arrows: BTreeMap::new(),
            },
        );
        let mut tree = Tree {
            main: "main".into(),
            sheets: HashMap::from([("main".into(), sheet)]),
        };
        assert!(tree.validate().is_ok());
        tree.sheets
            .get_mut("main")
            .unwrap()
            .nodes
            .get_mut(&1)
            .unwrap()
            .arrows
            .insert("".into(), 99);
        assert!(tree.validate().is_err());
    }
}
