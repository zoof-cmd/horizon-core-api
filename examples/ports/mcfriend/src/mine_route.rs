//! Incremental staircase search modelled on `Трасса`.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

type Pos = [i32; 3];
const SIDES: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const MAX_NODES: usize = 120_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
struct Key {
    pos: Pos,
    side: u8,
    flat: u8,
}

pub struct Search {
    start: Pos,
    goal: i32,
    open: BinaryHeap<Reverse<(i64, u64, i64, Key)>>,
    best: HashMap<Key, i64>,
    previous: HashMap<Key, Key>,
    columns: HashMap<(Pos, u8), Option<i32>>,
    serial: u64,
    nodes: usize,
    deepest: Option<Key>,
    result: Option<Option<Vec<Pos>>>,
}

pub fn side(from: Pos, to: Pos) -> Option<u8> {
    let dx = to[0].checked_sub(from[0])?;
    let dz = to[2].checked_sub(from[2])?;
    SIDES.iter().position(|v| *v == [dx, dz]).map(|n| n as u8)
}

impl Search {
    pub fn new(start: Pos, direction: Option<u8>, goal: i32) -> Self {
        let mut search = Self {
            start,
            goal,
            open: BinaryHeap::new(),
            best: HashMap::new(),
            previous: HashMap::new(),
            columns: HashMap::new(),
            serial: 0,
            nodes: 0,
            deepest: None,
            result: None,
        };
        for d in 0..4 {
            if direction.is_some_and(|old| d == (old + 2) % 4) {
                continue;
            }
            let cost = if direction.is_some_and(|old| old != d) {
                300
            } else {
                0
            };
            let key = Key {
                pos: start,
                side: d,
                flat: 0,
            };
            search.best.insert(key, cost);
            search.push(key, cost);
        }
        if start[1] <= goal {
            search.result = Some(Some(Vec::new()));
        }
        search
    }

    fn push(&mut self, key: Key, cost: i64) {
        let estimate = cost + i64::from(key.pos[1].saturating_sub(self.goal).max(0)) * 110;
        self.open.push(Reverse((estimate, self.serial, cost, key)));
        self.serial += 1;
    }

    fn finish(&mut self, mut key: Key) {
        let mut path = Vec::new();
        while let Some(&prev) = self.previous.get(&key) {
            path.push(key.pos);
            key = prev;
        }
        path.reverse();
        let mut columns: HashMap<(i32, i32), Vec<i32>> = HashMap::new();
        for p in &path {
            columns.entry((p[0], p[2])).or_default().push(p[1]);
        }
        let overlap = columns.values_mut().any(|ys| {
            ys.sort_unstable();
            ys.windows(2).any(|w| i64::from(w[1]) - i64::from(w[0]) < 5)
        });
        self.result = Some((!overlap).then_some(path));
    }

    /// `column` returns the original-style cost, or None for a forbidden column.
    /// `danger` is a separate non-negative penalty, or None for forbidden areas.
    pub fn advance(
        &mut self,
        budget: usize,
        mut column: impl FnMut(Pos, u8) -> Option<i32>,
        mut danger: impl FnMut(Pos) -> Option<i32>,
    ) {
        for _ in 0..budget {
            if self.result.is_some() {
                return;
            }
            let Some(Reverse((_, _, cost, key))) = self.open.pop() else {
                if let Some(deepest) = self
                    .deepest
                    .filter(|k| i64::from(k.pos[1]) <= i64::from(self.start[1]) - 4)
                {
                    self.finish(deepest);
                } else {
                    self.result = Some(None);
                }
                return;
            };
            self.nodes += 1;
            if self.nodes > MAX_NODES {
                if let Some(deepest) = self
                    .deepest
                    .filter(|k| i64::from(k.pos[1]) <= i64::from(self.start[1]) - 4)
                {
                    self.finish(deepest);
                } else {
                    self.result = Some(None);
                }
                return;
            }
            if self.best.get(&key).is_some_and(|best| cost > *best) {
                continue;
            }
            if key.pos[1] <= self.goal {
                self.finish(key);
                return;
            }
            if self.deepest.is_none_or(|deep| key.pos[1] < deep.pos[1]) {
                self.deepest = Some(key);
            }
            for turn in [0, 1, 3] {
                let next_side = (key.side + turn) % 4;
                let [dx, dz] = SIDES[next_side as usize];
                let Some(x) = key.pos[0].checked_add(dx) else {
                    continue;
                };
                let Some(z) = key.pos[2].checked_add(dz) else {
                    continue;
                };
                if (i64::from(x) - i64::from(self.start[0])).abs() > 40
                    || (i64::from(z) - i64::from(self.start[2])).abs() > 40
                {
                    continue;
                }
                for flat in [false, true] {
                    if flat && key.flat >= 3 {
                        continue;
                    }
                    let Some(y) = key.pos[1].checked_sub(i32::from(!flat)) else {
                        continue;
                    };
                    let pos = [x, y, z];
                    let height = if flat { 2 } else { 3 };
                    let Some(risk) = danger(pos).filter(|n| *n >= 0) else {
                        continue;
                    };
                    let price = *self
                        .columns
                        .entry((pos, height))
                        .or_insert_with(|| column(pos, height));
                    let Some(price) = price.filter(|n| *n >= 0) else {
                        continue;
                    };
                    let next = Key {
                        pos,
                        side: next_side,
                        flat: if flat { key.flat + 1 } else { 0 },
                    };
                    let next_cost = cost
                        + i64::from(price)
                        + i64::from(risk)
                        + if flat { 30 } else { 6 }
                        + if turn == 0 { 0 } else { 300 };
                    if self.best.get(&next).is_none_or(|best| next_cost < *best) {
                        self.best.insert(next, next_cost);
                        self.previous.insert(next, key);
                        self.push(next, next_cost);
                    }
                }
            }
        }
    }

    pub fn result(&self) -> Option<&Option<Vec<Pos>>> {
        self.result.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(mut s: Search, column: impl FnMut(Pos, u8) -> Option<i32>) -> Option<Vec<Pos>> {
        let mut column = column;
        while s.result().is_none() {
            s.advance(1000, &mut column, |_| Some(0));
        }
        s.result().unwrap().clone()
    }

    #[test]
    fn takes_turn_when_forward_is_blocked() {
        let path = run(Search::new([0, 4, 0], Some(0), 1), |p, _| {
            (p[0] != 1).then_some(0)
        })
        .unwrap();
        assert_eq!(path.last().unwrap()[1], 1);
        assert_ne!(side([0, 4, 0], path[0]), Some(0));
    }

    #[test]
    fn takes_flat_platform_when_descent_is_blocked() {
        let path = run(Search::new([0, 4, 0], Some(0), 3), |p, height| {
            (p == [1, 4, 0] && height == 2 || p == [2, 3, 0] && height == 3).then_some(0)
        })
        .unwrap();
        assert_eq!(path, vec![[1, 4, 0], [2, 3, 0]]);
    }

    #[test]
    fn rejects_sealed_route() {
        assert_eq!(run(Search::new([0, 4, 0], None, 0), |_, _| None), None);
    }

    #[test]
    fn search_respects_tick_budget() {
        let mut search = Search::new([0, 10, 0], Some(0), 0);
        search.advance(0, |_, _| Some(0), |_| Some(0));
        assert!(search.result().is_none());
        search.advance(1, |_, _| Some(0), |_| Some(0));
        assert!(search.result().is_none());
    }

    #[test]
    fn refuses_four_flat_steps_in_a_row() {
        let path = run(Search::new([0, 4, 0], Some(0), 3), |p, height| {
            ((p[2] == 0 && p[1] == 4 && (1..=4).contains(&p[0]) && height == 2)
                || (p == [5, 3, 0] && height == 3))
                .then_some(0)
        });
        assert_eq!(path, None);
    }
}
