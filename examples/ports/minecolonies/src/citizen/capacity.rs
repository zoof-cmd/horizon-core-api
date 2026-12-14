//! Pure calculation from `CitizenManager.calculateMaxCitizens`.
//! The building-manager adapter still needs to supply the live modules.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Housing {
    /// A bed module and a work-at-home module on the same building.
    WorkAtHome { assigned: i32, module_max: i32 },
    Living { assigned: i32, module_max: i32, locked: bool },
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Building {
    pub level: i32,
    pub housing: Housing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Capacity {
    pub current: i32,
    pub potential: i32,
}

/// `research_effect` is None if the global research tree has no citizen cap
/// effect, not merely if the colony's effect strength is zero.
pub(crate) fn calculate(buildings: &[Building], config_cap: i32, research_effect: Option<f64>) -> Capacity {
    let mut current: i32 = 0;
    let mut potential: i32 = 0;
    for building in buildings.iter().filter(|b| b.level > 0) {
        match building.housing {
            Housing::WorkAtHome { assigned, module_max } => {
                current = current.wrapping_add(assigned);
                potential = potential.wrapping_add(module_max.wrapping_sub(assigned));
            }
            Housing::Living { assigned, module_max, locked } => {
                current = current.wrapping_add(if locked { assigned } else { module_max });
            }
            Housing::Other => {}
        }
    }
    potential = potential.wrapping_add(current);
    let research_cap = research_effect.map_or(config_cap, |effect|
        25_i32.max(effect as i32).min(config_cap));
    let cap = |value: i32| value.min(research_cap.min(config_cap)).max(1);
    Capacity { current: cap(current), potential: cap(potential) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_housing_and_work_at_home_count_like_java() {
        let buildings = [
            Building { level: 1, housing: Housing::Living { assigned: 1, module_max: 4, locked: false } },
            Building { level: 1, housing: Housing::Living { assigned: 2, module_max: 8, locked: true } },
            Building { level: 2, housing: Housing::WorkAtHome { assigned: 1, module_max: 3 } },
            Building { level: 0, housing: Housing::Living { assigned: 0, module_max: 30, locked: false } },
            Building { level: 1, housing: Housing::Other },
        ];
        assert_eq!(calculate(&buildings, 100, None), Capacity { current: 7, potential: 9 });
    }

    #[test]
    fn config_research_and_minimum_are_applied_in_java_order() {
        let buildings = [Building { level: 1,
            housing: Housing::Living { assigned: 0, module_max: 80, locked: false } }];
        assert_eq!(calculate(&buildings, 100, Some(0.0)), Capacity { current: 25, potential: 25 });
        assert_eq!(calculate(&buildings, 30, Some(60.0)), Capacity { current: 30, potential: 30 });
        assert_eq!(calculate(&[], 100, None), Capacity { current: 1, potential: 1 });
    }
}
