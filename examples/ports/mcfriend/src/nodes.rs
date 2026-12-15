//! Static tree validation from nodes/Tree.java.
//! TODO: implement TreeTask.entry/walk, the 256-step guard and Actions against
//! an actual Borya context before registering generated task trees.
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Task,
    Take,
    Ask,
    Act,
    End,
    Answer,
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
                let ends = matches!(node.kind, Kind::End | Kind::Answer);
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

#[cfg(test)]
mod tests {
    use super::*;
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
