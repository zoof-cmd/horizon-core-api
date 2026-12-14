//! Initial settler interval from `CitizenManager.onColonyTick`.
use mod_api::{Compound, Tag};

pub(crate) fn townhall_level(colony: &Compound) -> Option<i32> {
    let Tag::Compound(manager) = colony.get(&"buildingManager".into())? else { return None };
    let Tag::List(buildings) = manager.get(&"buildings".into())? else { return None };
    for entry in buildings {
        let Tag::Compound(building) = entry else { return None };
        if matches!(building.get(&"type".into()), Some(Tag::String(kind)) if kind.to_string_lossy() == "minecolonies:townhall") {
            // Java's AbstractSchematicProvider writes `level`. The port's
            // creative-placement adapter currently writes `schematicLevel`.
            return match building.get(&"level".into()).or_else(|| building.get(&"schematicLevel".into())) {
                Some(Tag::Int(level)) => Some(*level),
                None => Some(0),
                _ => None,
            };
        }
    }
    None
}

/// Called once per 500-tick colony pass, after checking MOVE_IN and the
/// configured initial population. Java resets the interval before spawning.
pub(crate) fn initial_settler_due(interval: &mut i32, level: i32) -> bool {
    *interval = interval.saturating_sub(500_i32.saturating_add(60_i32.saturating_mul(level)));
    if *interval <= 0 {
        *interval = 1200;
        true
    } else {
        false
    }
}

/// Java checks existing citizen entities when the timer becomes negative, not
/// when it merely reaches zero. Called only while the town hall exists.
pub(crate) fn entity_check_due(timer: &mut i32) -> bool {
    *timer = timer.saturating_sub(500);
    if *timer < 0 {
        *timer = 5 * 60 * 20;
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_down_with_townhall_level_and_resets_before_spawn() {
        let mut interval = 600;
        assert!(!initial_settler_due(&mut interval, 0));
        assert_eq!(interval, 100);
        assert!(initial_settler_due(&mut interval, 0));
        assert_eq!(interval, 1200);
        assert!(!initial_settler_due(&mut interval, 5));
        assert_eq!(interval, 400);
        assert!(initial_settler_due(&mut interval, 5));
        assert_eq!(interval, 1200);
    }

    #[test]
    fn reads_townhall_building_level_from_colony_nbt() {
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound([
                ("type".into(), Tag::String("minecolonies:townhall".into())),
                ("level".into(), Tag::Int(3)),
            ].into())])),
        ].into()))].into();
        assert_eq!(townhall_level(&colony), Some(3));
        assert_eq!(townhall_level(&Compound::default()), None);
    }

    #[test]
    fn reads_port_creative_placement_level_until_building_nbt_is_unified() {
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound([
                ("type".into(), Tag::String("minecolonies:townhall".into())),
                ("schematicLevel".into(), Tag::Int(4)),
            ].into())])),
        ].into()))].into();
        assert_eq!(townhall_level(&colony), Some(4));
    }

    #[test]
    fn entity_check_waits_until_timer_is_negative() {
        let mut timer = 5 * 60 * 20;
        for _ in 0..12 {
            assert!(!entity_check_due(&mut timer));
        }
        assert_eq!(timer, 0);
        assert!(entity_check_due(&mut timer));
        assert_eq!(timer, 6000);
    }
}
