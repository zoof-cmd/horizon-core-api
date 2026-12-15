//! Conservative idle-wander adapter; unavailable higher-priority AI blocks it.
use mod_api::{Compound, RandomSource, ServerHost, Tag};

#[derive(Debug, PartialEq, Eq)]
enum Decision { Stay, Leisure, Random }

fn decide(done: bool, child: bool, guard: bool, roll: i32) -> Decision {
    if !done || child || guard { return Decision::Stay; }
    if roll < 5 { Decision::Leisure } else { Decision::Random }
}

/// One idle action for a validated linked citizen.
pub(super) fn eligible(citizen: &Compound) -> bool {
    // Until the higher-priority CitizenAI branches are implemented, restrict
    // movement to an adult, unemployed, awake and fully-fed citizen.
    if matches!(citizen.get(&"child".into()), Some(Tag::Byte(v)) if *v != 0)
        || citizen.contains_key(&"job".into())
        || matches!(citizen.get(&"asleep".into()), Some(Tag::Byte(v)) if *v != 0) { return false; }
    let saturation = match citizen.get(&"saturation".into()) {
        Some(Tag::Double(bits)) => f64::from_bits(*bits),
        _ => return false,
    };
    if !saturation.is_finite() || saturation < 60.0 { return false; }
    // TODO(Port) group 5: disease, mourning, raiding and weather priorities.
    // Do not wander when these NBT sources are present but not interpreted.
    match citizen.get(&"disease".into()) {
        None => {}
        Some(Tag::Compound(disease)) if !disease.contains_key(&"disease_id".into()) => {}
        _ => return false,
    }
    match citizen.get(&"mourning".into()) {
        None | Some(Tag::Byte(0)) => {}
        _ => return false,
    }
    match citizen.get(&"deceased".into()) {
        None => {}
        Some(Tag::List(entries)) if entries.is_empty() => {}
        _ => return false,
    }
    true
}

pub(crate) fn tick(host: &mut dyn ServerHost, entity: mod_api::EntityRef, citizen: &Compound) {
    if !eligible(citizen) { return; }
    let Some(level) = entity.level(host) else { return };
    let Some(day_time) = level.day_time(host) else { return };
    if day_time.rem_euclid(24_000) > 10_000 { return; }
    let Some(mob) = host.mob(entity) else { return };
    if mob.is_done(host) != Some(true) { return; }
    let Some(position) = entity.position(host) else { return };
    let Some((roll, dx, dz)) = level.with_random(host, |rng| Some((
        rng.next_int_bound(100).ok()?,
        rng.next_int_bound(21).ok()? - 10,
        rng.next_int_bound(21).ok()? - 10,
    ))).flatten() else { return };
    match decide(true, false, false, roll) {
        Decision::Stay => {}
        Decision::Leisure => {
            // TODO(Port) group 5: choose leisure site and run leisure states.
        }
        Decision::Random => {
            // TODO(Library) EntityNavigationUtils.java::walkToRandomPos: expose
            // MineColonies PathJobRandomPos; this flat candidate is approximate.
            let target = [position[0] + f64::from(dx), position[1], position[2] + f64::from(dz)];
            let block = [target[0].floor() as i32, target[1].floor() as i32, target[2].floor() as i32];
            if level.is_loaded(host, block) { mob.move_to(host, target, 0.6); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_wander_conditions_and_leisure_probability() {
        assert_eq!(decide(false, false, false, 99), Decision::Stay);
        assert_eq!(decide(true, true, false, 99), Decision::Stay);
        assert_eq!(decide(true, false, true, 99), Decision::Stay);
        assert_eq!(decide(true, false, false, 4), Decision::Leisure);
        assert_eq!(decide(true, false, false, 5), Decision::Random);
    }
}
