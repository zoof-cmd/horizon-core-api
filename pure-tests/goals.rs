use horizon_core_api_pure::goal::{Goal, GoalFlags as F, GoalSelector};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

struct Probe { name: &'static str, flags: F, allowed: Arc<AtomicBool>, every: bool, interrupt: bool }
impl Goal<Vec<String>> for Probe {
    fn flags(&self) -> F { self.flags }
    fn can_use(&mut self, _: &mut Vec<String>) -> bool { self.allowed.load(Ordering::SeqCst) }
    fn is_interruptable(&self) -> bool { self.interrupt }
    fn requires_update_every_tick(&self) -> bool { self.every }
    fn start(&mut self, c: &mut Vec<String>) { c.push(format!("start {}", self.name)); }
    fn stop(&mut self, c: &mut Vec<String>) { c.push(format!("stop {}", self.name)); }
    fn tick(&mut self, c: &mut Vec<String>) { c.push(format!("tick {}", self.name)); }
}
fn goal(name: &'static str, flags: F, allowed: Arc<AtomicBool>, every: bool, interrupt: bool) -> Probe { Probe { name, flags, allowed, every, interrupt } }
#[test]
fn higher_priority_interrupts_and_equal_priority_does_not() {
    let high = Arc::new(AtomicBool::new(false)); let yes = Arc::new(AtomicBool::new(true));
    let mut s = GoalSelector::new(); let mut out = vec![];
    s.add_goal(5, goal("low",F::MOVE,yes.clone(),false,true));
    s.add_goal(5, goal("equal",F::MOVE,yes.clone(),false,true));
    s.add_goal(1, goal("high",F::MOVE,high.clone(),false,true));
    s.tick(&mut out); assert_eq!(s.is_running(0),Some(true)); assert_eq!(s.is_running(1),Some(false));
    out.clear(); high.store(true,Ordering::SeqCst); s.tick(&mut out);
    assert_eq!(out,["stop low","start high","tick high"]);
}
#[test]
fn disjoint_flags_locked_noninterruptible_disabled_and_tick_cadence() {
    let yes = Arc::new(AtomicBool::new(true)); let mut s = GoalSelector::new(); let mut out = vec![];
    s.add_goal(9,goal("move",F::MOVE,yes.clone(),false,false));
    s.add_goal(1,goal("blocked",F::MOVE,yes.clone(),false,true));
    s.add_goal(3,goal("look",F::LOOK,yes.clone(),true,true));
    s.tick(&mut out); assert_eq!(s.is_running(1),Some(false)); assert_eq!(s.is_running(2),Some(true));
    out.clear(); s.tick_running(&mut out,false); assert_eq!(out,["tick look"]);
    out.clear(); s.set_disabled_flags(F::MOVE); s.tick(&mut out);
    assert_eq!(out,["stop move","tick look"]);
}
#[test]
fn multiflag_admission_stops_both_conflicts_once_and_empty_flags_coexist() {
    let yes = Arc::new(AtomicBool::new(true));
    let high = Arc::new(AtomicBool::new(false));
    let mut s = GoalSelector::new();
    let mut out = vec![];
    s.add_goal(5, goal("move", F::MOVE, yes.clone(), false, true));
    s.add_goal(5, goal("look", F::LOOK, yes.clone(), false, true));
    s.add_goal(1, goal("both", F::MOVE.union(F::LOOK), high.clone(), false, true));
    s.add_goal(9, goal("free", F::NONE, yes.clone(), false, true));
    s.tick(&mut out);
    assert_eq!(s.is_running(3), Some(true));
    out.clear();
    high.store(true, Ordering::SeqCst);
    s.tick(&mut out);
    assert_eq!(out, ["stop move", "stop look", "start both", "tick both", "tick free"]);
    out.clear();
    s.stop_all(&mut out);
    assert_eq!(out, ["stop both", "stop free"]);
    s.stop_all(&mut out);
    assert_eq!(out, ["stop both", "stop free"]);
}
