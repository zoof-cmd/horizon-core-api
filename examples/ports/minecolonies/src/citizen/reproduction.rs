//! Conditions from Java `ReproductionManager` and `CitizenManager`.
//! World integration, parent selection and home assignment are still pending.
use minecolonies_data::rand::Rand;

const MIN_TIME: i32 = 20 * 60 * 5;
const INTERVAL: u32 = 20 * 60 * 10;

/// Java `ReproductionManager.trySpawnChild` and `checkForBioParents`.
/// The sex flags include visitors as well as citizens.
pub(crate) fn can_try_birth(
    move_in: bool, current: i32, max: i32, initial: i32,
    has_male: bool, has_female: bool, has_spare_home: bool,
) -> bool {
    move_in && current < max && current >= 2.min(initial)
        && has_male && has_female && has_spare_home
}

/// Java `ReproductionManager.onColonyTick`, including its integer division:
/// when population is below `max(4, maxCitizens)`, the reset is zero.
pub(crate) fn child_attempt_due(
    timer: &mut i32, current: i32, max: i32, rand: &mut dyn Rand,
) -> bool {
    *timer = timer.wrapping_sub(500);
    if *timer > 0 { return false; }
    *timer = (MIN_TIME + rand.next_int(INTERVAL) as i32)
        .wrapping_mul(current / max.max(4));
    true
}

/// Java only sends a warning here; it does not prevent creation. Initial
/// citizens are forced and existing citizen data does not take this branch.
pub(crate) fn spawn_warning(
    is_new: bool, force: bool, max: i32, current_after_create: i32, research_max: f64,
) -> Option<&'static str> {
    if !is_new || force || max < current_after_create { return None; }
    if research_max <= f64::from(current_after_create) {
        Some("block.blockhuttownhall.messagemaxsize.research")
    } else {
        Some("block.blockhuttownhall.messagemaxsize.config")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;

    #[test]
    fn birth_requires_capacity_parents_home_and_move_in() {
        assert!(can_try_birth(true, 2, 3, 4, true, true, true));
        assert!(!can_try_birth(true, 3, 3, 4, true, true, true));
        assert!(!can_try_birth(false, 2, 3, 4, true, true, true));
        assert!(!can_try_birth(true, 2, 3, 4, false, true, true));
        assert!(!can_try_birth(true, 2, 3, 4, true, true, false));
        assert!(!can_try_birth(true, 1, 3, 4, true, true, true));
    }

    #[test]
    fn child_timer_uses_java_integer_division_and_zero_boundary() {
        let mut rand = JavaRandom::new(1);
        let mut timer = 500;
        assert!(child_attempt_due(&mut timer, 2, 5, &mut rand));
        assert_eq!(timer, 0);
        assert!(child_attempt_due(&mut timer, 2, 5, &mut rand));
        timer = 501;
        assert!(!child_attempt_due(&mut timer, 2, 5, &mut rand));
        assert_eq!(timer, 1);
    }

    #[test]
    fn warning_does_not_apply_to_forced_or_existing_citizens() {
        assert_eq!(spawn_warning(true, false, 4, 4, 4.0),
            Some("block.blockhuttownhall.messagemaxsize.research"));
        assert_eq!(spawn_warning(true, false, 4, 4, 25.0),
            Some("block.blockhuttownhall.messagemaxsize.config"));
        assert_eq!(spawn_warning(true, true, 4, 4, 4.0), None);
        assert_eq!(spawn_warning(false, false, 4, 4, 4.0), None);
        assert_eq!(spawn_warning(true, false, 4, 5, 4.0), None);
    }
}
