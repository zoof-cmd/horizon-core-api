//! Data contracts from move/Move.java and move/Route.java.
//! TODO(Fork): Router/Snapshot need world collision snapshots, block shapes,
//! entity-size-aware climbing and writable navigation, not a straight-line path.

pub type BlockPos = [i32; 3];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Walk,
    Diagonal,
    Ascend,
    Descend,
    Jump,
    Drop,
    Dig,
    Door,
    Swim,
    Ladder,
    Bridge,
    Pillar,
    StepOut,
    DryShaft,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    pub from: BlockPos,
    pub to: BlockPos,
    pub cost: f64,
    pub kind: Kind,
    pub breaks: Vec<BlockPos>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Route {
    pub moves: Vec<Move>,
    pub reached: bool,
    pub visited: i32,
    pub exhausted: bool,
    pub clipped: i32,
}
impl Route {
    pub fn why(&self) -> String {
        if self.reached {
            "дошёл".into()
        } else if self.clipped > 0 {
            format!("уперся в предел разбега ({} клеток за краем)", self.clipped)
        } else if self.exhausted {
            "обшарил всё достижимое — дороги правда нет".into()
        } else {
            format!("кончился лимит работы ({} клеток)", self.visited)
        }
    }
    pub fn splice(&self, tail: &Self, from: usize) -> Self {
        let mut moves = self.moves.clone();
        if from < tail.moves.len() {
            moves.extend_from_slice(&tail.moves[from..]);
        }
        Self {
            moves,
            reached: tail.reached,
            visited: self.visited,
            exhausted: self.exhausted,
            clipped: self.clipped,
        }
    }
    pub fn positions(&self) -> Vec<BlockPos> {
        let mut positions = Vec::new();
        if let Some(first) = self.moves.first() {
            positions.push(first.from);
        }
        positions.extend(self.moves.iter().map(|step| step.to));
        positions
    }
    pub fn cost(&self) -> f64 {
        self.moves.iter().map(|step| step.cost).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_splice_keeps_first_search_statistics() {
        let step = Move {
            from: [0, 0, 0],
            to: [1, 0, 0],
            cost: 2.0,
            kind: Kind::Walk,
            breaks: vec![],
        };
        let first = Route {
            moves: vec![step.clone()],
            visited: 23,
            clipped: 2,
            ..Default::default()
        };
        let tail = Route {
            moves: vec![step.clone(), step],
            reached: true,
            visited: 80,
            ..Default::default()
        };
        let result = first.splice(&tail, 1);
        assert!(result.reached);
        assert_eq!(result.visited, 23);
        assert_eq!(result.clipped, 2);
        assert_eq!(result.moves.len(), 2);
        assert_eq!(result.positions().len(), 3);
        assert_eq!(result.cost(), 4.0);
    }
    #[test]
    fn route_reason_priority() {
        assert_eq!(
            Route {
                reached: true,
                clipped: 3,
                ..Default::default()
            }
            .why(),
            "дошёл"
        );
        assert!(
            Route {
                clipped: 3,
                exhausted: true,
                ..Default::default()
            }
            .why()
            .contains("3 клеток")
        );
    }
}
