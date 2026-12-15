//! Platform-independent subset of `AbstractEntityAIBasic` scheduling.
use crate::buildings::BlockPos;
use crate::requests::{RequestManager, RequestWorld, Requestable, Requester, Token};
use crate::state_machine::{EventType, IAIState, TickRateStateMachine, TickingTransition};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorkerState { Init, Idle, StartWorking, InventoryFull, NeedsItem }
impl IAIState for WorkerState {
    fn is_okay_to_eat(&self) -> bool { !matches!(self, Self::InventoryFull) }
}

/// The game adapter supplies real building/inventory operations; it must not
/// report successful transfers or requests that were not committed.
pub trait WorkerWorld {
    fn ready(&self) -> bool;
    fn job_and_building_match(&self) -> bool;
    fn clear_invalid_job(&mut self);
    fn update_visuals(&mut self);
    fn inventory_full(&self) -> bool;
    fn actions_done(&self) -> i32;
    fn actions_until_dump(&self) -> i32 { 32 }
    fn wants_dump(&self) -> bool { false }
    fn deliveryman(&self) -> bool { false }
    fn open_sync_requests(&self) -> bool;
    fn completed_requests_to_pickup(&self) -> bool;
    fn any_completed_requests(&self) -> bool;
    /// `dumpInventory`, including navigation, inventory transfer and pickup request.
    fn dump_step(&mut self) -> WorkerState;
    /// `lookForRequests`; None means the required world adapter is unavailable.
    fn collect_requests(&mut self) -> Option<WorkerState>;
    /// Subclass-specific idle/start targets.
    fn work_step(&mut self, state: WorkerState) -> Option<WorkerState>;
}

pub struct WorkerAi {
    machine: TickRateStateMachine<WorkerState>,
    delay: i32,
    safety: usize,
    init: usize,
    visual: usize,
    waiting: usize,
    dump_check: usize,
    dump: usize,
    needs_check: usize,
    needs: usize,
    idle: usize,
    start: usize,
}

impl WorkerAi {
    /// Subclasses provide their actual idle/start target rates.
    pub fn new(idle_rate: i32, start_rate: i32) -> Self {
        use WorkerState::*;
        let mut machine = TickRateStateMachine::new(Init);
        machine.set_tick_rate(5);
        let safety = machine.add(TickingTransition::new(None, Some(EventType::AiBlocking), false, 1));
        let init = machine.add(TickingTransition::new(Some(Init), None, false, 1));
        let visual = machine.add(TickingTransition::new(None, Some(EventType::AiBlocking), false, 20));
        let waiting = machine.add(TickingTransition::new(None, Some(EventType::AiBlocking), false, 5));
        let dump_check = machine.add(TickingTransition::new(None, Some(EventType::StateBlocking), false, 100));
        let dump = machine.add(TickingTransition::new(Some(InventoryFull), None, false, 20));
        let needs_check = machine.add(TickingTransition::new(None, Some(EventType::AiBlocking), false, 20));
        let needs = machine.add(TickingTransition::new(Some(NeedsItem), None, false, 40));
        let idle = machine.add(TickingTransition::new(Some(Idle), None, false, idle_rate));
        let start = machine.add(TickingTransition::new(Some(StartWorking), None, false, start_rate));
        Self { machine, delay: 0, safety, init, visual, waiting, dump_check, dump, needs_check, needs, idle, start }
    }
    pub fn state(&self) -> WorkerState { self.machine.state() }
    pub fn set_delay(&mut self, ticks: i32) { self.delay = ticks; }
    pub fn delay(&self) -> i32 { self.delay }

    pub fn tick(&mut self, world: &mut dyn WorkerWorld) {
        use WorkerState::*;
        let state = self.machine.state();
        let delay = &mut self.delay;
        let (safety, init, visual, waiting, dump_check, dump, needs_check, needs, idle, start) =
            (self.safety, self.init, self.visual, self.waiting, self.dump_check, self.dump,
             self.needs_check, self.needs, self.idle, self.start);
        let _ = self.machine.tick::<()>(|id, _| Ok(if id == safety {
            if !world.ready() { Some(Init) }
            else if !world.job_and_building_match() { world.clear_invalid_job(); Some(Init) }
            else if state == Init { Some(Idle) } else { None }
        } else if id == init { Some(state) }
        else if id == visual { world.update_visuals(); None }
        else if id == waiting {
            if *delay > 0 { *delay = delay.wrapping_sub(5).max(0); Some(state) } else { None }
        } else if id == needs_check {
            (state != InventoryFull && (world.open_sync_requests() || world.completed_requests_to_pickup())).then_some(NeedsItem)
        } else if id == dump_check {
            (state != InventoryFull && state.is_okay_to_eat() && !world.deliveryman()
                && (world.inventory_full() || world.actions_done() >= world.actions_until_dump()
                    || world.wants_dump())).then_some(InventoryFull)
        } else if id == dump { Some(world.dump_step()) }
        else if id == needs {
            *delay = 10;
            if !world.open_sync_requests() && !world.any_completed_requests() { Some(Idle) }
            else { world.collect_requests().or(Some(NeedsItem)) }
        } else if id == idle || id == start { world.work_step(state) }
        else { None }));
    }

    /// Create and assign in the pure request model. The platform must also
    /// commit Java request indexes and the citizen's requester mapping.
    pub fn create_request(manager: &mut RequestManager, world: &dyn RequestWorld,
        workplace: BlockPos, request: Requestable) -> Token {
        manager.create_and_assign(world, Requester::Building(workplace), request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct World { ready: bool, full: bool, requests: bool, dumped: usize }
    impl WorkerWorld for World {
        fn ready(&self) -> bool { self.ready }
        fn job_and_building_match(&self) -> bool { true }
        fn clear_invalid_job(&mut self) {}
        fn update_visuals(&mut self) {}
        fn inventory_full(&self) -> bool { self.full }
        fn actions_done(&self) -> i32 { 0 }
        fn open_sync_requests(&self) -> bool { self.requests }
        fn completed_requests_to_pickup(&self) -> bool { false }
        fn any_completed_requests(&self) -> bool { false }
        fn dump_step(&mut self) -> WorkerState { self.dumped += 1; self.full = false; WorkerState::Idle }
        fn collect_requests(&mut self) -> Option<WorkerState> { None }
        fn work_step(&mut self, _: WorkerState) -> Option<WorkerState> { None }
    }
    impl crate::requests::ItemInfo for World {
        fn in_tag(&self, _: &crate::storage::ItemKey, _: &str) -> bool { false }
        fn is_fuel(&self, _: &crate::storage::ItemKey) -> bool { false }
        fn nutrition(&self, _: &crate::storage::ItemKey) -> Option<i32> { None }
        fn is_cookable(&self, _: &crate::storage::ItemKey) -> bool { false }
        fn tool_level(&self, _: &crate::storage::ItemKey, _: &str) -> Option<i32> { None }
    }
    impl RequestWorld for World {
        fn items(&self) -> &dyn crate::requests::ItemInfo { self }
        fn building_stacks(&self, _: BlockPos) -> Vec<(crate::storage::ItemKey, u32)> { vec![] }
        fn warehouse_stacks(&self, _: BlockPos) -> Vec<(crate::storage::ItemKey, u32, BlockPos)> { vec![] }
        fn is_warehouse(&self, _: BlockPos) -> bool { false }
        fn has_couriers(&self, _: BlockPos) -> bool { false }
    }
    #[test]
    fn creates_and_assigns_request_in_the_pure_request_model() {
        let world = World { ready: true, full: false, requests: false, dumped: 0 };
        let mut manager = RequestManager::new([0, 64, 0]);
        let id = WorkerAi::create_request(&mut manager, &world, [1, 64, 2], Requestable::Opaque);
        assert_eq!(manager.get(id).unwrap().requester, Requester::Building([1, 64, 2]));
    }
    #[test]
    fn starts_only_when_ready_and_wait_delay_blocks_work() {
        let mut ai = WorkerAi::new(1, 1);
        let mut world = World { ready: false, full: false, requests: false, dumped: 0 };
        ai.tick(&mut world);
        assert_eq!(ai.state(), WorkerState::Init);
        world.ready = true;
        ai.tick(&mut world);
        assert_eq!(ai.state(), WorkerState::Idle);
        ai.set_delay(10);
        ai.tick(&mut world);
        assert_eq!(ai.delay(), 5);
        ai.tick(&mut world);
        assert_eq!(ai.delay(), 0);
    }
    #[test]
    fn open_request_enters_needs_item_then_dump_runs_after_clear() {
        let mut ai = WorkerAi::new(1, 1);
        let mut world = World { ready: true, full: false, requests: true, dumped: 0 };
        ai.tick(&mut world);
        for _ in 0..30 { ai.tick(&mut world); }
        assert_eq!(ai.state(), WorkerState::NeedsItem);
        assert_eq!(world.dumped, 0);
        world.requests = false;
        world.full = true;
        for _ in 0..100 { ai.tick(&mut world); }
        assert!(world.dumped > 0);
    }
}
