//! Per-entity citizen AI scheduling. World actions are supplied by the caller.
use minecolonies_colony::state_machine::{
    CitizenAIState, EventType, TickRateStateMachine, TickingTransition,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Task { Decide, Idle, Sleep, Eat, Work, Working }

pub(crate) struct CitizenAi {
    age: i32,
    machine: TickRateStateMachine<CitizenAIState>,
    decide: usize,
    idle: usize,
    sleep: usize,
    eat: usize,
    work: usize,
    working: usize,
    eating_ticks: u8,
    worker: Option<super::worker_runtime::BuilderRuntime>,
}

impl CitizenAi {
    pub(crate) fn healing_due(&self) -> bool {
        self.age != 0 && self.age % 100 == 0
    }

    pub(crate) fn new() -> Self {
        let mut machine = TickRateStateMachine::new(CitizenAIState::Idle);
        machine.set_tick_rate(5);
        // CitizenAI.decideAiTask and EntityAICitizenWander.decide.
        let decide = machine.add(TickingTransition::new(None, Some(EventType::Event), false, 10));
        let idle = machine.add(TickingTransition::new(Some(CitizenAIState::Idle), None, false, 100));
        let sleep = machine.add(TickingTransition::new(Some(CitizenAIState::Sleep), None, false, 20));
        let eat = machine.add(TickingTransition::new(Some(CitizenAIState::Eating), None, false, 20));
        let work = machine.add(TickingTransition::new(Some(CitizenAIState::Work), None, false, 10));
        let working = machine.add(TickingTransition::new(Some(CitizenAIState::Working), None, false, 5));
        Self { age: 0, machine, decide, idle, sleep, eat, work, working, eating_ticks: 0, worker: None }
    }

    pub(crate) fn tick(&mut self, mut run: impl FnMut(Task, &mut i32, CitizenAIState, &mut u8,
        &mut Option<super::worker_runtime::BuilderRuntime>) -> Option<CitizenAIState>) {
        self.age = self.age.wrapping_add(1);
        if self.age % 5 != 0 { return; }
        let decide = self.decide;
        let idle = self.idle;
        let sleep = self.sleep;
        let eat = self.eat;
        let work = self.work;
        let working = self.working;
        let state = self.machine.state();
        if state != CitizenAIState::Eating { self.eating_ticks = 0; }
        let eating_ticks = &mut self.eating_ticks;
        let worker = &mut self.worker;
        let _ = self.machine.tick::<()>(|id, delay| {
            let task = if id == decide { Task::Decide } else if id == idle { Task::Idle }
                else if id == sleep { Task::Sleep } else if id == eat { Task::Eat }
                else if id == work { Task::Work } else if id == working { Task::Working }
                else { return Ok(None) };
            Ok(run(task, delay, state, eating_ticks, worker))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scheduler_ticks_only_every_fifth_entity_tick() {
        let mut ai = CitizenAi::new();
        let mut called = 0;
        for _ in 0..4 { ai.tick(|_, _, _, _, _| { called += 1; None }); }
        assert_eq!(called, 0);
        for _ in 0..110 { ai.tick(|_, _, _, _, _| { called += 1; None }); }
        assert!(called > 0);
    }

    #[test]
    fn work_and_working_transitions_are_scheduled_on_entity_ticks() {
        let mut ai = CitizenAi::new();
        let mut work = 0;
        let mut working = 0;
        for _ in 0..150 {
            ai.tick(|task, _, state, _, _| match task {
                Task::Decide if state == CitizenAIState::Idle => Some(CitizenAIState::Work),
                Task::Work => { work += 1; Some(CitizenAIState::Working) }
                Task::Working => { working += 1; Some(CitizenAIState::Working) }
                _ => None,
            });
        }
        assert_eq!(work, 1);
        assert!(working > 1);
    }
}
