//! `EntityCitizen.checkHeal` and research-dependent saturation thresholds.
use mod_api::{Compound, EntityRef, ServerHost, Tag};

fn amount(saturation: f64, limit: f64, regeneration: f64) -> f32 {
    if saturation >= 60.0 + limit {
        (2.0 * (1.0 + regeneration)) as f32
    } else if saturation < 6.0 {
        (saturation / 60.0 / 2.0) as f32
    } else {
        (1.0 + regeneration) as f32
    }
}

fn eligible(health: f32, max: f32, sick: bool, attacked: bool) -> bool {
    !attacked && health < if sick { max / 3.0 } else { max }
}

pub(crate) fn tick(host: &mut dyn ServerHost, entity: EntityRef, colony: &Compound, citizen: &Compound) -> Option<()> {
    let living = host.living(entity)?;
    if !living.alive(host)? { return Some(()); }
    let health = living.health(host)?;
    let max = living.max_health(host)?;
    let attacked = living.last_attacker(host).is_some();
    let sick = match citizen.get(&"disease".into()) {
        None => false,
        Some(Tag::Compound(data)) => data.contains_key(&"disease_id".into()),
        _ => return None,
    };
    if !eligible(health, max, sick, attacked) { return Some(()); }
    let saturation = match citizen.get(&"saturation".into()) {
        Some(Tag::Double(bits)) => f64::from_bits(*bits),
        _ => return None,
    };
    let effects = crate::research_effects::for_colony(colony).ok()?;
    let limit = *effects.get("minecolonies:effects/healingsaturationlimitaddition").unwrap_or(&0.0);
    let regeneration = *effects.get("minecolonies:effects/regenerationmultiplier").unwrap_or(&0.0);
    if !saturation.is_finite() || !limit.is_finite() || !regeneration.is_finite() { return None; }
    let _ = living.heal(host, amount(saturation, limit, regeneration));
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn healing_uses_java_saturation_boundaries_and_research() {
        assert_eq!(amount(60.0, 0.0, 0.5), 3.0);
        assert_eq!(amount(59.0, -1.0, 0.5), 3.0);
        assert_eq!(amount(6.0, 0.0, 0.5), 1.5);
        assert_eq!(amount(3.0, 0.0, 100.0), 0.025);
    }

    #[test]
    fn healing_stops_in_combat_and_sickness_caps_health() {
        assert!(eligible(6.0, 21.0, true, false));
        assert!(!eligible(7.0, 21.0, true, false));
        assert!(!eligible(1.0, 21.0, false, true));
        assert!(!eligible(f32::NAN, 21.0, false, false));
    }
}
