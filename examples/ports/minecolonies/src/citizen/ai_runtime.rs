//! Per-entity citizen AI scheduling. World actions are supplied by the caller.
use minecolonies_colony::state_machine::{
    CitizenAIState, EventType, TickRateStateMachine, TickingTransition,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Task { Decide, Idle }

pub(crate) struct CitizenAi {
    age: i32,
    machine: TickRateStateMachine<CitizenAIState>,
    decide: usize,
    idle: usize,
}

impl CitizenAi {
    pub(crate) fn new() -> Self {
        let mut machine = TickRateStateMachine::new(CitizenAIState::Idle);
        machine.set_tick_rate(5);
        // CitizenAI.decideAiTask and EntityAICitizenWander.decide.
        let decide = machine.add(TickingTransition::new(None, Some(EventType::Event), false, 10));
        let idle = machine.add(TickingTransition::new(Some(CitizenAIState::Idle), None, false, 100));
        Self { age: 0, machine, decide, idle }
    }

    pub(crate) fn tick(&mut self, mut run: impl FnMut(Task, &mut i32) -> Option<CitizenAIState>) {
        self.age = self.age.wrapping_add(1);
        if self.age % 5 != 0 { return; }
        let decide = self.decide;
        let idle = self.idle;
        let _ = self.machine.tick::<()>(|id, delay| {
            let task = if id == decide { Task::Decide } else if id == idle { Task::Idle } else { return Ok(None) };
            Ok(run(task, delay))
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
        for _ in 0..4 { ai.tick(|_, _| { called += 1; None }); }
        assert_eq!(called, 0);
        for _ in 0..110 { ai.tick(|_, _| { called += 1; None }); }
        assert!(called > 0);
    }
}
