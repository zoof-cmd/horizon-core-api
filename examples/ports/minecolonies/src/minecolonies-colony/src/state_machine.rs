//! Pure implementation of Java's tick-rate-limited AI state machine.
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::{AtomicI32, Ordering};

pub const MAX_AI_TICKRATE: i32 = 12_000;
pub const MAX_TICKRATE_VARIANT: i32 = 50;
static OFFSET: AtomicI32 = AtomicI32::new(0);

/// Java `IAIState`; worker-specific state enums can implement this trait.
pub trait IAIState {
    fn is_okay_to_eat(&self) -> bool;
}

/// Java `CitizenAIState` (implements `IState`, not `IAIState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CitizenAIState { Idle, Flee, Eating, Sick, Sleep, Mourn, Work, Working, Inactive }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventType { AiBlocking, Event, StateBlocking }

#[derive(Debug, Clone)]
pub struct TickingTransition<S> {
    pub state: Option<S>,
    pub event: Option<EventType>,
    pub one_time: bool,
    pub tick_rate: i32,
    pub ticks_to_update: i32,
}

impl<S> TickingTransition<S> {
    pub fn new(state: Option<S>, event: Option<EventType>, one_time: bool, rate: i32) -> Self {
        let offset = OFFSET.fetch_update(Ordering::Relaxed, Ordering::Relaxed,
            |v| Some((v + 1) % MAX_TICKRATE_VARIANT)).unwrap_or(0);
        Self::with_offset(state, event, one_time, rate, offset)
    }

    /// Explicit offset permits deterministic reproduction of Java construction order.
    pub fn with_offset(state: Option<S>, event: Option<EventType>, one_time: bool, rate: i32, offset: i32) -> Self {
        let tick_rate = rate.clamp(1, MAX_AI_TICKRATE);
        Self { state, event, one_time, tick_rate, ticks_to_update: offset % tick_rate }
    }

    /// Like Java's setter, this intentionally does not clamp.
    pub fn set_tick_rate(&mut self, rate: i32) { self.tick_rate = rate; }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineError<E, S> { Callback(E), MissingTransition(S) }

/// Transitions are identified by index; group references share their timer.
pub struct TickRateStateMachine<S> {
    initial: S,
    state: S,
    tick_rate: i32,
    pub slowness_factor: f64,
    transitions: Vec<TickingTransition<S>>,
    by_state: HashMap<S, Vec<usize>>,
    events: HashMap<EventType, Vec<usize>>,
}

impl<S: Copy + Eq + Hash> TickRateStateMachine<S> {
    pub fn new(initial: S) -> Self {
        let mut by_state = HashMap::new();
        by_state.insert(initial, Vec::new());
        Self { initial, state: initial, tick_rate: 1, slowness_factor: 1.0,
            transitions: Vec::new(), by_state, events: HashMap::new() }
    }
    pub fn state(&self) -> S { self.state }
    pub fn reset(&mut self) { self.state = self.initial; }
    pub fn tick_rate(&self) -> i32 { self.tick_rate }
    pub fn set_tick_rate(&mut self, rate: i32) { self.tick_rate = rate; }
    pub fn transition(&self, id: usize) -> Option<&TickingTransition<S>> { self.transitions.get(id) }
    pub fn transition_mut(&mut self, id: usize) -> Option<&mut TickingTransition<S>> { self.transitions.get_mut(id) }

    pub fn add(&mut self, transition: TickingTransition<S>) -> usize {
        let id = self.transitions.len();
        if let Some(state) = transition.state { self.by_state.entry(state).or_default().push(id); }
        if let Some(event) = transition.event { self.events.entry(event).or_default().push(id); }
        self.transitions.push(transition);
        id
    }

    /// Group transitions have no individual state and are prepended as in Java.
    pub fn add_group(&mut self, states: &[S], transition: TickingTransition<S>) -> Result<usize, &'static str> {
        if transition.state.is_some() { return Err("group transition has a state"); }
        let id = self.transitions.len();
        for &state in states { self.by_state.entry(state).or_default().insert(0, id); }
        if let Some(event) = transition.event { self.events.entry(event).or_default().insert(0, id); }
        self.transitions.push(transition);
        Ok(id)
    }

    pub fn remove(&mut self, id: usize) {
        let Some(transition) = self.transitions.get(id) else { return };
        // Java removes an event from its event list, or a regular transition
        // from its state list, rather than both.
        if let Some(event) = transition.event {
            if let Some(list) = self.events.get_mut(&event) { list.retain(|i| *i != id); }
        } else if let Some(state) = transition.state {
            if let Some(list) = self.by_state.get_mut(&state) { list.retain(|i| *i != id); }
        }
    }

    /// `run` checks the condition and, if true, executes the action. `None`
    /// means condition false or null next state. It may override the current
    /// transition's countdown via the mutable argument (`setCurrentDelay`).
    pub fn tick<E>(&mut self, mut run: impl FnMut(usize, &mut i32) -> Result<Option<S>, E>)
        -> Vec<MachineError<E, S>>
    {
        let mut errors = Vec::new();
        let mut lists = Vec::new();
        for event in [EventType::AiBlocking, EventType::Event, EventType::StateBlocking] {
            lists.push(self.events.get(&event).cloned().unwrap_or_default());
        }
        lists.push(self.by_state.get(&self.state).cloned().unwrap_or_default());
        for list in lists {
            for id in list {
                let t = &mut self.transitions[id];
                t.ticks_to_update = t.ticks_to_update.wrapping_sub(self.tick_rate);
                if t.ticks_to_update > 0 { continue; }
                t.ticks_to_update = (f64::from(t.tick_rate) / self.slowness_factor) as i32;
                let next = match run(id, &mut t.ticks_to_update) {
                    Ok(Some(next)) => next,
                    Ok(None) => continue,
                    Err(error) => { errors.push(MachineError::Callback(error)); continue; }
                };
                if t.one_time { self.remove(id); }
                if next != self.state && self.by_state.get(&next).is_none_or(Vec::is_empty) {
                    errors.push(MachineError::MissingTransition(next));
                    self.reset();
                    return errors;
                }
                self.state = next;
                return errors;
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_and_null_transition_continue_in_order() {
        let mut m = TickRateStateMachine::new(0);
        let state = m.add(TickingTransition::with_offset(Some(0), None, false, 1, 0));
        let blocked = m.add(TickingTransition::with_offset(None, Some(EventType::AiBlocking), false, 1, 0));
        let event = m.add(TickingTransition::with_offset(None, Some(EventType::Event), false, 1, 0));
        let mut called = Vec::new();
        let errors = m.tick::<()>(|id, _| { called.push(id); Ok((id == event).then_some(0)) });
        assert!(errors.is_empty());
        assert_eq!(called, vec![blocked, event]);
        assert!(!called.contains(&state));
    }

    #[test]
    fn timing_delay_override_and_shared_group() {
        let mut m = TickRateStateMachine::new(0);
        let id = m.add_group(&[0, 1], TickingTransition::with_offset(None, None, false, 4, 3)).unwrap();
        let mut count = 0;
        for _ in 0..2 { m.tick::<()>(|_, _| { count += 1; Ok(None) }); }
        assert_eq!(count, 0);
        m.tick::<()>(|got, delay| { assert_eq!(got, id); *delay = 2; count += 1; Ok(Some(1)) });
        assert_eq!(m.state(), 1);
        m.tick::<()>(|_, _| { count += 1; Ok(None) });
        assert_eq!(count, 1);
        m.tick::<()>(|_, _| { count += 1; Ok(None) });
        assert_eq!(count, 2);
    }

    #[test]
    fn errors_continue_one_time_removes_and_missing_state_resets() {
        let mut m = TickRateStateMachine::new(0);
        let bad = m.add(TickingTransition::with_offset(None, Some(EventType::AiBlocking), false, 1, 0));
        let once = m.add(TickingTransition::with_offset(None, Some(EventType::Event), true, 1, 0));
        m.add(TickingTransition::with_offset(Some(0), None, false, 1, 0));
        let errors = m.tick(|id, _| if id == bad { Err("error") } else { Ok(Some(7)) });
        assert_eq!(errors, vec![MachineError::Callback("error"), MachineError::MissingTransition(7)]);
        assert_eq!(m.state(), 0);
        let mut called = Vec::new();
        m.tick::<()>(|id, _| { called.push(id); Ok(None) });
        assert!(!called.contains(&once));
    }

    #[test]
    fn rate_limits_and_slowness_match_java() {
        let mut m = TickRateStateMachine::new(0);
        let id = m.add(TickingTransition::with_offset(Some(0), None, false, 30_000, 49));
        assert_eq!(m.transition(id).unwrap().tick_rate, MAX_AI_TICKRATE);
        m.set_tick_rate(100);
        m.slowness_factor = 2.0;
        m.tick::<()>(|_, _| Ok(None));
        assert_eq!(m.transition(id).unwrap().ticks_to_update, 6000);
    }
}
