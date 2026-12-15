//! Task/Tasks 1.0.0 priority arbitration. Engine-specific tasks implement
//! this contract; rank order, hold and interruption are not vanilla GoalSelector.

pub trait Task<C> {
    fn name(&self) -> &str;
    fn rank(&self) -> i32;
    fn claims(&mut self, context: &mut C) -> Result<bool, String>;
    fn begin(&mut self, context: &mut C) -> Result<(), String>;
    fn tick(&mut self, context: &mut C) -> Result<(), String>;
    fn end(&mut self, context: &mut C) -> Result<(), String>;
    fn done(&mut self, context: &mut C) -> Result<bool, String>;
    fn holds(&mut self, _context: &mut C) -> bool {
        false
    }
}

#[derive(Default)]
pub struct Scheduler {
    current: Option<usize>,
    broken: u16,
}
impl Scheduler {
    pub fn current(&self) -> Option<usize> {
        self.current
    }
    pub fn cooldown(&self) -> u16 {
        self.broken
    }

    /// Caller supplies the same task instances in registration order every tick.
    /// `blocked` is ordered/fleeing/escaping. Ties preserve registration order.
    pub fn tick<C>(
        &mut self,
        tasks: &mut [&mut dyn Task<C>],
        context: &mut C,
        blocked: bool,
    ) -> Result<(), String> {
        if self.broken > 0 {
            self.broken -= 1;
            return Ok(());
        }
        let result = self.step(tasks, context, blocked);
        if let Err(error) = result {
            let old = self.current.take();
            self.broken = 600;
            if let Some(old) = old {
                if let Some(task) = tasks.get_mut(old) {
                    let _ = task.end(context);
                }
            }
            return Err(error);
        }
        Ok(())
    }

    pub fn interrupt<C>(
        &mut self,
        tasks: &mut [&mut dyn Task<C>],
        context: &mut C,
    ) -> Result<(), String> {
        if let Some(old) = self.current.take() {
            tasks
                .get_mut(old)
                .ok_or("task list changed")?
                .end(context)?;
        }
        Ok(())
    }

    fn step<C>(
        &mut self,
        tasks: &mut [&mut dyn Task<C>],
        context: &mut C,
        blocked: bool,
    ) -> Result<(), String> {
        if blocked {
            return self.interrupt(tasks, context);
        }
        let mut ended = None;
        if let Some(index) = self.current {
            if tasks
                .get_mut(index)
                .ok_or("task list changed")?
                .done(context)?
            {
                ended = Some(index);
                self.interrupt(tasks, context)?;
                // TODO(group talk): who.освободился() and bubble interruption callbacks.
            }
        }
        let mut order: Vec<usize> = (0..tasks.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(tasks[i].rank()));
        for index in order {
            if let Some(current) = self.current {
                if tasks[index].rank() <= tasks[current].rank() {
                    break;
                }
            }
            if Some(index) == ended || !tasks[index].claims(context)? {
                continue;
            }
            if let Some(current) = self.current {
                if tasks[current].holds(context) && tasks[index].rank() < 60 {
                    break;
                }
            }
            self.interrupt(tasks, context)?;
            self.current = Some(index);
            tasks[index].begin(context)?;
            break;
        }
        if let Some(index) = self.current {
            tasks[index].tick(context)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Example {
        name: &'static str,
        rank: i32,
        claim: bool,
        done: bool,
        hold: bool,
        fail: bool,
    }
    impl Task<Vec<String>> for Example {
        fn name(&self) -> &str {
            self.name
        }
        fn rank(&self) -> i32 {
            self.rank
        }
        fn claims(&mut self, _: &mut Vec<String>) -> Result<bool, String> {
            Ok(self.claim)
        }
        fn begin(&mut self, c: &mut Vec<String>) -> Result<(), String> {
            c.push(format!("begin:{}", self.name));
            Ok(())
        }
        fn tick(&mut self, c: &mut Vec<String>) -> Result<(), String> {
            c.push(format!("tick:{}", self.name));
            if self.fail {
                Err("fault".into())
            } else {
                Ok(())
            }
        }
        fn end(&mut self, c: &mut Vec<String>) -> Result<(), String> {
            c.push(format!("end:{}", self.name));
            Ok(())
        }
        fn done(&mut self, _: &mut Vec<String>) -> Result<bool, String> {
            Ok(self.done)
        }
        fn holds(&mut self, _: &mut Vec<String>) -> bool {
            self.hold
        }
    }
    #[test]
    fn priority_hold_and_completion_match_original() {
        let mut low = Example {
            name: "low",
            rank: 10,
            claim: true,
            hold: true,
            ..Default::default()
        };
        let mut high = Example {
            name: "high",
            rank: 40,
            ..Default::default()
        };
        let mut urgent = Example {
            name: "urgent",
            rank: 60,
            ..Default::default()
        };
        let mut s = Scheduler::default();
        let mut log = Vec::new();
        s.tick(&mut [&mut low, &mut high, &mut urgent], &mut log, false)
            .unwrap();
        high.claim = true;
        s.tick(&mut [&mut low, &mut high, &mut urgent], &mut log, false)
            .unwrap();
        assert_eq!(s.current(), Some(0));
        urgent.claim = true;
        s.tick(&mut [&mut low, &mut high, &mut urgent], &mut log, false)
            .unwrap();
        assert_eq!(s.current(), Some(2));
        assert_eq!(&log[3..], ["end:low", "begin:urgent", "tick:urgent"]);
        urgent.done = true;
        s.tick(&mut [&mut low, &mut high, &mut urgent], &mut log, false)
            .unwrap();
        assert_eq!(s.current(), Some(1));
    }
    #[test]
    fn faults_stop_and_pause_for_600_ticks() {
        let mut task = Example {
            name: "bad",
            rank: 1,
            claim: true,
            fail: true,
            ..Default::default()
        };
        let mut scheduler = Scheduler::default();
        let mut log = Vec::new();
        assert!(scheduler.tick(&mut [&mut task], &mut log, false).is_err());
        assert_eq!(log, ["begin:bad", "tick:bad", "end:bad"]);
        for _ in 0..600 {
            scheduler.tick(&mut [&mut task], &mut log, false).unwrap();
        }
        assert_eq!(scheduler.cooldown(), 0);
        assert!(scheduler.tick(&mut [&mut task], &mut log, false).is_err());
    }
}
