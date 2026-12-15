//! Initial homeward portion of `EntityAISleep`.
use minecolonies_colony::citizen::needs::{SleepCheck, should_go_sleep};
use minecolonies_colony::state_machine::CitizenAIState;
use mod_api::{Compound, ServerHost};

fn wake_transition(day: i64, state: CitizenAIState) -> Option<CitizenAIState> {
    (day % 24_000 <= 10_600 && state == CitizenAIState::Sleep).then_some(CitizenAIState::Idle)
}

pub(crate) fn decide(
    host: &mut dyn ServerHost, entity: mod_api::EntityRef, colony: &Compound,
    citizen: &Compound, colony_id: i32, citizen_id: i32, state: CitizenAIState,
) -> Option<CitizenAIState> {
    let level = entity.level(host)?;
    let day = level.day_time(host)?;
    if day % 24_000 <= 10_600 {
        return wake_transition(day, state);
    }
    if state == CitizenAIState::Sleep { return None; }
    if !super::wander::eligible(citizen) { return None; }
    let home = super::view::home(colony, citizen_id)?;
    let pos = entity.position(host)?;
    if pos.iter().any(|v| !v.is_finite()) { return None; }
    let citizen_pos = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
    let invisible = entity.is_invisible(host)?;
    let longer = crate::research_effects::strength(host, colony_id, "minecolonies:effects/workingdayhaddition").ok()??;
    should_go_sleep(&SleepCheck { home: Some(home), citizen: citizen_pos, invisible,
        deep_miner_work: None, day_time: day, work_longer: longer }).then_some(CitizenAIState::Sleep)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waking_transition_occurs_only_in_morning_from_sleep() {
        assert_eq!(wake_transition(24_000, CitizenAIState::Sleep), Some(CitizenAIState::Idle));
        assert_eq!(wake_transition(10_600, CitizenAIState::Sleep), Some(CitizenAIState::Idle));
        assert_eq!(wake_transition(10_601, CitizenAIState::Sleep), None);
        assert_eq!(wake_transition(24_000, CitizenAIState::Idle), None);
    }
}

pub(crate) fn walk_home(host: &mut dyn ServerHost, entity: mod_api::EntityRef, colony: &Compound, citizen_id: i32) {
    let Some(home) = super::view::home(colony, citizen_id) else { return };
    let Some(level) = entity.level(host) else { return };
    if !level.is_loaded(host, home) { return; }
    let Some(mob) = host.mob(entity) else { return };
    if mob.is_done(host) == Some(true) {
        // TODO(Library) EntityAISleep.java::findBedAndTryToSleep: resolve
        // assigned bed module and occupancy before actually sleeping.
        // TODO(Library) EntityNavigationUtils.java::walkToPos: building-aware
        // pathing and arrival differ from the native point target.
        mob.move_to(host, [f64::from(home[0]) + 0.5, f64::from(home[1]), f64::from(home[2]) + 0.5], 0.6);
    }
}
