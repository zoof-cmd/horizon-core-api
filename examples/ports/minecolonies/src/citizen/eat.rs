//! Java `CitizenAI.shouldEat` predicate.
use mod_api::{Compound, Tag};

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

/// The initial supported subset has no use effects or returned container.
fn safe_food(stack: &Compound) -> Option<(String, i32)> {
    let Some(Tag::String(id)) = stack.get(&"id".into()) else { return None };
    let id = id.to_string().ok()?;
    if !matches!(id.as_str(), "minecraft:apple" | "minecraft:bread" | "minecraft:baked_potato"
        | "minecraft:cooked_beef" | "minecraft:cooked_chicken" | "minecraft:cooked_porkchop"
        | "minecraft:cooked_mutton" | "minecraft:cooked_rabbit" | "minecraft:cooked_cod"
        | "minecraft:cooked_salmon" | "minecraft:carrot") { return None; }
    match stack.get(&"components".into()) {
        None => {}
        Some(Tag::Compound(c)) if c.is_empty() => {}
        _ => return None,
    }
    let count = match stack.get(&"count".into()) { Some(Tag::Int(n)) if *n > 0 => *n, _ => return None };
    Some((id, count))
}

/// Restrict this path to one stack, no restaurant and known residence level.
fn isolated_inventory(colony: &Compound, citizen: &Compound) -> Option<(String, i32, i32)> {
    if citizen.contains_key(&"job".into()) { return None; }
    let Some(Tag::Int(citizen_id)) = citizen.get(&"id".into()) else { return None };
    let Some(Tag::Compound(buildings)) = colony.get(&"buildingManager".into()) else { return None };
    let Some(Tag::List(entries)) = buildings.get(&"buildings".into()) else { return None };
    let registry = minecolonies_colony::buildings::BuildingRegistry::minecolonies();
    let mut home_level = None;
    for entry in entries {
        let Tag::Compound(building) = entry else { return None };
        let Some(Tag::String(kind)) = building.get(&"type".into()) else { return None };
        let kind = kind.to_string_lossy();
        registry.get(&kind)?;
        if kind == "minecolonies:cook" { return None; }
        let model = minecolonies_colony::buildings::Building::new(&kind, [0, 0, 0], "", "");
        if let Some(key) = minecolonies_colony::population::living_module(&registry, &model) {
            let living = super::housing::read(building, key)?;
            if living.residents.contains(citizen_id) {
                if home_level.is_some() || kind != "minecolonies:residence" { return None; }
                home_level = Some(match building.get(&"level".into()).or_else(|| building.get(&"schematicLevel".into())) {
                    None => 0, Some(Tag::Int(level)) => *level, _ => return None,
                });
            }
        }
    }
    let inventory = super::inventory::Inventory::read(citizen)?;
    let [stack] = inventory.main.as_slice() else { return None };
    let (item, count) = safe_food(stack)?;
    Some((item, count, home_level.unwrap_or(0)))
}

fn can_eat_at_home(nutrition: i32, home_level: i32) -> bool {
    home_level < 3 || nutrition >= home_level.saturating_add(1)
}

fn nutrition(host: &dyn mod_api::Host, item: &str) -> Option<i32> {
    let key = host.item_key(&mod_api::Identifier::parse(item).ok()?)?;
    let Tag::Compound(food) = host.item_default_component(key, "minecraft:food")? else { return None };
    match food.get(&"nutrition".into()) { Some(Tag::Int(value)) if *value > 0 => Some(*value), _ => None }
}

pub(crate) fn start(
    host: &mut dyn mod_api::ServerHost, entity: mod_api::EntityRef,
    colony: &Compound, citizen: &Compound, state: minecolonies_colony::state_machine::CitizenAIState,
) -> Option<minecolonies_colony::state_machine::CitizenAIState> {
    use minecolonies_colony::state_machine::CitizenAIState;
    if state != CitizenAIState::Idle { return None; }
    let (item, _, home_level) = isolated_inventory(colony, citizen)?;
    if !can_eat_at_home(nutrition(host, &item)?, home_level) { return None; }
    let Some(Tag::Int(citizen_id)) = citizen.get(&"id".into()) else { return None };
    if super::view::home(colony, *citizen_id).is_some()
        && entity.level(host)?.day_time(host)? % 24_000 > 10_600 {
        // Java checks sleep before hunger; the full sleep predicate still has
        // unported priorities, so do not start a meal in this interval.
        return None;
    }
    let saturation = match citizen.get(&"saturation".into()) {
        Some(Tag::Double(bits)) => f64::from_bits(*bits), _ => return None,
    };
    let just_ate = matches!(citizen.get(&"justAte".into()), Some(Tag::Byte(value)) if *value != 0);
    let asleep = matches!(citizen.get(&"asleep".into()), Some(Tag::Byte(value)) if *value != 0);
    let sick = match citizen.get(&"disease".into()) {
        None => false, Some(Tag::Compound(data)) => data.contains_key(&"disease_id".into()), _ => return None,
    };
    // Java handles illness before hunger for non-guards.
    if sick { return None; }
    let health = f64::from(host.living(entity)?.health(host)?);
    should_eat(EatCheck { just_ate, saturation, job_interruptible: true, already_eating: false,
        cook: false, cook_roll: 0, sick, asleep, health }).then_some(CitizenAIState::Eating)
}

pub(crate) fn tick(
    host: &mut dyn mod_api::ServerHost, manager: &crate::colony_manager::ColonyManager,
    colony: &Compound, citizen: &Compound, colony_id: i32, citizen_id: i32, progress: &mut u8,
) -> Option<minecolonies_colony::state_machine::CitizenAIState> {
    use minecolonies_colony::state_machine::CitizenAIState;
    let (item, _, home_level) = match isolated_inventory(colony, citizen) {
        Some(food) => food, None => { *progress = 0; return Some(CitizenAIState::Idle); }
    };
    let nutrition = nutrition(host, &item)?;
    if !can_eat_at_home(nutrition, home_level) { *progress = 0; return Some(CitizenAIState::Idle); }
    let bonus = crate::research_effects::strength_or_zero(host, colony_id, "minecolonies:effects/saturationmultiplier").ok()?;
    *progress = progress.saturating_add(1);
    if *progress < 5 { return Some(CitizenAIState::Eating); }
    let (next, done) = stage_consume(manager, colony_id, citizen_id, &item, nutrition, bonus)?;
    crate::colony_manager::write_level(host, next).ok()?;
    *progress = 0;
    Some(if done { CitizenAIState::Idle } else { CitizenAIState::Eating })
}

/// Mutate a private copy, preserving stack extensions; returns whether the
/// meal ended. Callers commit the returned manager only on success.
fn stage_consume(
    manager: &crate::colony_manager::ColonyManager, colony_id: i32, citizen_id: i32,
    expected_item: &str, nutrition: i32, research: f64,
) -> Option<(crate::colony_manager::ColonyManager, bool)> {
    if nutrition <= 0 || !research.is_finite() { return None; }
    let mut next = manager.clone();
    let colony = next.colonies.iter_mut().find(|colony|
        colony.get(&"id".into()) == Some(&Tag::Int(colony_id)))?;
    let records = crate::colony_manager::ColonyManager::citizens(colony).ok()?;
    let record = records.iter().find(|citizen| citizen.get(&"id".into()) == Some(&Tag::Int(citizen_id)))?;
    match record.get(&"lastfoods".into()) {
        None => {}
        Some(Tag::List(values)) if values.len() <= 10 && values.iter().all(|entry|
            matches!(entry, Tag::String(value) if value.to_string().is_ok_and(|value| value != "minecraft:air"))) => {}
        _ => return None,
    }
    let names = super::names::for_colony(colony)?;
    let mut rand = minecolonies_data::rand::JavaRandom::new(i64::from(citizen_id));
    let mut loaded = super::decode::read(record, &minecolonies_data::colony::Diseases::default(), &mut rand,
        &mut |rng, female| names.generate(rng, female, &|_| false))?;
    let [stack] = loaded.inventory.main.as_mut_slice() else { return None };
    let (item, count) = safe_food(stack)?;
    if item != expected_item || !loaded.model.saturation.is_finite() { return None; }
    loaded.model.saturation = (loaded.model.saturation + (f64::from(nutrition) * (1.0 + research)).abs()).min(60.0);
    let done = count == 1 || loaded.model.saturation >= 60.0;
    if count == 1 { loaded.inventory.main.clear(); }
    else { stack.insert("count".into(), Tag::Int(count - 1)); }
    if done {
        if loaded.model.food.last_eaten() != Some(item.as_str()) { loaded.model.food.add(&item); }
        loaded.model.just_ate = true;
    }
    crate::colony_manager::ColonyManager::save_citizen(colony, &loaded).ok()?;
    Some((next, done))
}

// TODO(Library) ItemStackUtils.java::consumeFood: finishUsingItem effects and
// returned containers. Until supported, only plain items above are consumed.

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
    fn refuses_food_with_container_or_unknown_component() {
        let stack = |id: &str| -> Compound { [
            ("id".into(), Tag::String(id.into())), ("count".into(), Tag::Int(1)),
        ].into() };
        assert!(safe_food(&stack("minecraft:mushroom_stew")).is_none());
        let mut bread = stack("minecraft:bread");
        bread.insert("components".into(), Tag::Compound([("unknown".into(), Tag::Int(1))].into()));
        assert!(safe_food(&bread).is_none());
    }
    #[test]
    fn home_level_controls_eligibility_without_blocking_other_residents() {
        let citizen: Compound = [
            ("id".into(), Tag::Int(7)), ("invsize".into(), Tag::Int(27)),
            ("armorinventory".into(), Tag::List(vec![])),
            ("inventory".into(), Tag::List(vec![Tag::Compound([
                ("id".into(), Tag::String("minecraft:bread".into())),
                ("count".into(), Tag::Int(1)),
            ].into())])),
        ].into();
        let colony: Compound = [("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(vec![Tag::Compound([
                ("type".into(), Tag::String("minecolonies:residence".into())),
                ("level".into(), Tag::Int(5)),
                ("building_modules".into(), Tag::Compound([
                    ("living".into(), Tag::Compound([("residents".into(), Tag::IntArray(vec![7]))].into())),
                ].into())),
            ].into())])),
        ].into()))].into();
        assert_eq!(isolated_inventory(&colony, &citizen).unwrap().2, 5);
        assert!(!can_eat_at_home(5, 5));
        assert!(can_eat_at_home(6, 5));
        assert!(can_eat_at_home(1, 2));
        let mut neighbour = citizen.clone();
        neighbour.insert("id".into(), Tag::Int(8));
        assert_eq!(isolated_inventory(&colony, &neighbour).unwrap().2, 0);
    }
    #[test]
    fn early_conditions_keep_java_order() {
        assert!(!should_eat(EatCheck { just_ate: true, already_eating: true, ..input() }));
        assert!(!should_eat(EatCheck { job_interruptible: false, already_eating: true, ..input() }));
        assert!(should_eat(EatCheck { already_eating: true, sick: true, asleep: true, ..input() }));
        assert!(!should_eat(EatCheck { cook: true, cook_roll: 1, ..input() }));
        assert!(!should_eat(EatCheck { sick: true, asleep: true, ..input() }));
    }

    #[test]
    fn stages_consumption_and_history_without_losing_stack_fields() {
        let citizen: Compound = [
            ("id".into(), Tag::Int(7)), ("name".into(), Tag::String("Ada".into())),
            ("suffix".into(), Tag::String("_a".into())), ("soundProfile".into(), Tag::Int(0)),
            ("height".into(), Tag::Double(1.0_f64.to_bits())),
            ("saturation".into(), Tag::Double(2.0_f64.to_bits())),
            ("invsize".into(), Tag::Int(27)), ("armorinventory".into(), Tag::List(vec![])),
            ("inventory".into(), Tag::List(vec![Tag::Compound([
                ("Slot".into(), Tag::Byte(0)), ("id".into(), Tag::String("minecraft:bread".into())),
                ("count".into(), Tag::Int(2)), ("future".into(), Tag::Int(9)),
            ].into())])),
        ].into();
        let colony: Compound = [("id".into(), Tag::Int(1)),
            ("citizens".into(), Tag::List(vec![Tag::Compound(citizen)]))].into();
        let manager = crate::colony_manager::ColonyManager { colonies: vec![colony], ..Default::default() };
        let (first, done) = stage_consume(&manager, 1, 7, "minecraft:bread", 5, 0.0).unwrap();
        assert!(!done);
        let saved = crate::colony_manager::ColonyManager::citizens(&first.colonies[0]).unwrap();
        assert_eq!(saved[0].get(&"saturation".into()), Some(&Tag::Double(7.0_f64.to_bits())));
        let Some(Tag::List(items)) = saved[0].get(&"inventory".into()) else { panic!() };
        let Tag::Compound(stack) = &items[0] else { panic!() };
        assert_eq!(stack.get(&"count".into()), Some(&Tag::Int(1)));
        assert_eq!(stack.get(&"future".into()), Some(&Tag::Int(9)));
        let (last, done) = stage_consume(&first, 1, 7, "minecraft:bread", 5, 0.0).unwrap();
        assert!(done);
        let saved = crate::colony_manager::ColonyManager::citizens(&last.colonies[0]).unwrap();
        assert_eq!(saved[0].get(&"justAte".into()), Some(&Tag::Byte(1)));
        assert_eq!(saved[0].get(&"lastfoods".into()), Some(&Tag::List(vec![Tag::String("minecraft:bread".into())])));
    }
}
