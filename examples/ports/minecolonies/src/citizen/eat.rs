//! Java `CitizenAI.shouldEat` predicate.

#[derive(Debug, Clone, Copy)]
pub(crate) struct EatCheck {
    pub just_ate: bool,
    pub saturation: f64,
    pub job_interruptible: bool,
    pub already_eating: bool,
    pub cook: bool,
    /// Java draws this only for a cook after the preceding checks.
    pub cook_roll: i32,
    pub sick: bool,
    pub asleep: bool,
    pub health: f64,
}

pub(crate) fn should_eat(check: EatCheck) -> bool {
    if check.just_ate || check.saturation >= 60.0 { return false; }
    if !check.job_interruptible { return false; }
    if check.already_eating { return true; }
    if check.cook && check.cook_roll > 0 { return false; }
    if check.sick && check.asleep { return false; }
    check.saturation <= 10.0
        && (check.saturation <= 2.5 || (check.saturation < 6.0 && check.health < 6.0))
}

// TODO(Library) ItemStackUtils.java::consumeFood: finishUsingItem effects,
// returned containers and item components must be applied atomically with
// citizen inventory/saturation before connecting the predicate to live AI.

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> EatCheck {
        EatCheck { just_ate: false, saturation: 2.5, job_interruptible: true,
            already_eating: false, cook: false, cook_roll: 0, sick: false, asleep: false, health: 20.0 }
    }
    #[test]
    fn hunger_boundaries_and_health_match_java() {
        assert!(should_eat(input()));
        assert!(!should_eat(EatCheck { saturation: 2.51, ..input() }));
        assert!(should_eat(EatCheck { saturation: 5.99, health: 5.99, ..input() }));
        assert!(!should_eat(EatCheck { saturation: 6.0, health: 5.99, ..input() }));
        assert!(!should_eat(EatCheck { saturation: 5.0, health: 6.0, ..input() }));
    }
    #[test]
    fn early_conditions_keep_java_order() {
        assert!(!should_eat(EatCheck { just_ate: true, already_eating: true, ..input() }));
        assert!(!should_eat(EatCheck { job_interruptible: false, already_eating: true, ..input() }));
        assert!(should_eat(EatCheck { already_eating: true, sick: true, asleep: true, ..input() }));
        assert!(!should_eat(EatCheck { cook: true, cook_roll: 1, ..input() }));
        assert!(!should_eat(EatCheck { sick: true, asleep: true, ..input() }));
    }
}
