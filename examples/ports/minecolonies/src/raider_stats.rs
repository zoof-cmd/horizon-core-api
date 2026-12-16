//! Java `RaiderMobUtils::setMobAttributes` and `initStatsFor` calculations.
//! This does not spawn entities or apply the values to a Horizon mob.

#[derive(Debug, PartialEq)]
pub(crate) struct RaiderStats {
    pub health: f64,
    pub armor: f64,
    pub damage: f64,
    pub movement_speed: f64,
    pub follow_range: f64,
}

/// Returns the raid-specific values for a raid entity ID, not a camp mob.
pub(crate) fn raid_stats(id: &str, raid_level: i32, difficulty: f64) -> Option<RaiderStats> {
    let name = id.strip_prefix("minecolonies:").unwrap_or(id);
    if !matches!(name, "barbarian" | "archerbarbarian" | "chiefbarbarian" |
        "pirate" | "archerpirate" | "chiefpirate" | "mummy" | "archermummy" |
        "pharao" | "amazon" | "amazonspearman" | "amazonchief" | "shieldmaiden" |
        "norsemenarcher" | "norsemenchief" | "drownedpirate" |
        "drownedarcherpirate" | "drownedchiefpirate") {
        return None;
    }
    let health = (10.0_f64 + f64::from(raid_level) * 0.025).max(10.0) * difficulty;
    let damage = 2.0 + difficulty * f64::from((raid_level / 400).min(3));
    let mut stats = RaiderStats {
        health,
        armor: difficulty,
        damage,
        movement_speed: if difficulty < 2.4 { 0.25 } else { 0.3 },
        follow_range: 70.0,
    };
    match name {
        "chiefbarbarian" | "amazonchief" | "pharao" => {
            stats.health *= if name == "pharao" { 4.5 } else { 1.5 };
            stats.armor = difficulty * 2.0;
            stats.damage += 1.0;
        }
        "norsemenchief" => {
            stats.armor = difficulty * 2.0 + 15.0;
            stats.damage += 1.0;
        }
        "shieldmaiden" => {
            stats.health /= 1.25;
            stats.armor = 15.0;
        }
        "norsemenarcher" => stats.health /= 1.25,
        "chiefpirate" => {
            stats.health *= 1.3;
            // Vanilla's armor attribute clamps Java's requested -1 to zero.
            stats.armor = 0.0;
            stats.damage += 2.0;
        }
        "drownedpirate" | "drownedarcherpirate" => {
            stats.health *= 1.5;
            stats.armor = 0.25;
        }
        "drownedchiefpirate" => {
            stats.health *= 2.0;
            stats.armor = 0.0;
        }
        _ => {}
    }
    Some(stats)
}

/// Camp constructors use world difficulty, not the colony's raid level.
pub(crate) fn camp_stats(id: &str, world_difficulty: i32) -> Option<RaiderStats> {
    let name = id.strip_prefix("minecolonies:camp")?;
    let difficulty = f64::from(world_difficulty) + 0.1;
    let mut stats = raid_stats(name, 0, difficulty)?;
    stats.damage += f64::from(world_difficulty * 2) - 2.0;
    stats.damage = stats.damage.clamp(1.0, 20.0);
    stats.movement_speed = 0.25;
    match name {
        "norsemenchief" => {
            stats.health = 15.0 * difficulty;
            stats.armor = 2.0 * difficulty;
        }
        "norsemenarcher" | "shieldmaiden" => {
            stats.health = 10.0 * difficulty;
            stats.armor = difficulty;
        }
        _ => {}
    }
    Some(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raid_scaling_and_specializations_match_java() {
        let base = raid_stats("barbarian", 800, 2.0).unwrap();
        assert_eq!(base, RaiderStats { health: 60.0, armor: 2.0, damage: 6.0, movement_speed: 0.25, follow_range: 70.0 });
        assert_eq!(raid_stats("pharao", 800, 2.0).unwrap().health, 270.0);
        assert_eq!(raid_stats("norsemenchief", 800, 2.0).unwrap().armor, 19.0);
        assert_eq!(raid_stats("shieldmaiden", 800, 2.0).unwrap().health, 48.0);
        assert_eq!(raid_stats("chiefpirate", 800, 2.0).unwrap().damage, 8.0);
        assert_eq!(raid_stats("drownedpirate", 800, 2.0).unwrap().armor, 0.25);
        assert_eq!(raid_stats("barbarian", 0, 2.4).unwrap().movement_speed, 0.3);
        assert_eq!(raid_stats("campbarbarian", 0, 1.0), None);
    }

    #[test]
    fn camp_norsemen_and_drowned_use_camp_constructor_rules() {
        let chief = camp_stats("minecolonies:campnorsemenchief", 2).unwrap();
        assert!((chief.health - 31.5).abs() < 1e-9);
        assert!((chief.armor - 4.2).abs() < 1e-9);
        assert_eq!(chief.damage, 5.0);
        let shield = camp_stats("minecolonies:campshieldmaiden", 2).unwrap();
        assert_eq!(shield.armor, 2.1);
        assert_eq!(shield.health, 21.0);
        assert_eq!(camp_stats("minecolonies:campdrownedpirate", 2).unwrap().armor, 0.25);
        assert!(camp_stats("minecolonies:pirate", 2).is_none());
    }
}
