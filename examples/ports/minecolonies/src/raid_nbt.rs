//! Java `RaidManager::read/write` NBT fields within a colony compound.
use minecolonies_colony::raids::{RaidHistory, RaidManager};
use mod_api::{Compound, Tag};

fn int(data: &Compound, key: &str, default: i32) -> Result<i32, &'static str> {
    match data.get(&key.into()) {
        None => Ok(default),
        Some(Tag::Int(n)) => Ok(*n),
        _ => Err("invalid raid integer"),
    }
}

fn list<'a>(data: &'a Compound, key: &str) -> Result<&'a [Tag], &'static str> {
    match data.get(&key.into()) {
        None => Ok(&[]),
        Some(Tag::List(list)) => Ok(list),
        _ => Err("invalid raid list"),
    }
}

fn compound(tag: &Tag) -> Result<&Compound, &'static str> {
    match tag { Tag::Compound(data) => Ok(data), _ => Err("invalid raid entry") }
}

pub(crate) fn load(data: &Compound) -> Result<RaidManager, &'static str> {
    let mut manager = RaidManager::default();
    manager.can_have_raider_events = match data.get(&"raidable".into()) {
        None => true,
        Some(Tag::Byte(value)) => *value != 0,
        _ => return Err("invalid raidable"),
    };
    manager.nights_since_last_raid = int(data, "nightsRaid", 0)?;
    manager.extra_days_to_next_raid = int(data, "delay", 0)?;
    manager.raid_difficulty = int(data, "difficulty", 0)?.clamp(1, 14);
    for entry in list(data, "raidhistory")? {
        let entry = compound(entry)?;
        let raid_time = match entry.get(&"raidTime".into()) {
            None => 0,
            Some(Tag::Long(value)) => *value,
            _ => return Err("invalid raid time"),
        };
        let mut history = RaidHistory::new(int(entry, "raiderAmount", 0)?, raid_time);
        history.lost_citizens = int(entry, "lostCitizens", 0)?;
        history.difficulty = match entry.get(&"difficulty".into()) {
            None => 0.0,
            Some(Tag::Double(value)) => f64::from_bits(*value),
            _ => return Err("invalid raid difficulty"),
        };
        for spawn in list(entry, "spawnInfo")? {
            let spawn = compound(spawn)?;
            let id = match spawn.get(&"raidtype".into()) {
                Some(Tag::String(value)) => value.to_string_lossy(),
                _ => return Err("invalid raid type"),
            };
            let id = if id.contains(':') { id } else { format!("minecraft:{id}") };
            history.spawns.push((id, [
                int(spawn, "x", 0)?, int(spawn, "y", 0)?, int(spawn, "z", 0)?,
            ]));
        }
        manager.histories.push(history);
    }
    Ok(manager)
}

/// Merge modeled keys while retaining unknown colony and raid-history fields.
pub(crate) fn save(data: &mut Compound, manager: &RaidManager) -> Result<(), &'static str> {
    let old_histories = list(data, "raidhistory")?.to_vec();
    let mut histories = Vec::new();
    for (index, history) in manager.histories.iter().enumerate() {
        let mut entry = match old_histories.get(index) {
            Some(tag) => compound(tag)?.clone(),
            None => Compound::new(),
        };
        let old_spawns = list(&entry, "spawnInfo")?.to_vec();
        let mut spawns = Vec::new();
        for (i, (id, pos)) in history.spawns.iter().enumerate() {
            let mut spawn = match old_spawns.get(i) {
                Some(tag) => compound(tag)?.clone(),
                None => Compound::new(),
            };
            spawn.insert("raidtype".into(), Tag::String(id.as_str().into()));
            for (key, value) in ["x", "y", "z"].into_iter().zip(pos) {
                spawn.insert(key.into(), Tag::Int(*value));
            }
            spawns.push(Tag::Compound(spawn));
        }
        entry.insert("lostCitizens".into(), Tag::Int(history.lost_citizens));
        entry.insert("raiderAmount".into(), Tag::Int(history.raider_amount));
        entry.insert("raidTime".into(), Tag::Long(history.raid_time));
        entry.insert("difficulty".into(), Tag::Double(history.difficulty.to_bits()));
        entry.insert("spawnInfo".into(), Tag::List(spawns));
        histories.push(Tag::Compound(entry));
    }
    data.insert("raidable".into(), Tag::Byte(i8::from(manager.can_have_raider_events)));
    data.insert("nightsRaid".into(), Tag::Int(manager.nights_since_last_raid));
    data.insert("difficulty".into(), Tag::Int(manager.raid_difficulty));
    data.insert("delay".into(), Tag::Int(manager.extra_days_to_next_raid));
    data.insert("raidhistory".into(), Tag::List(histories));
    Ok(())
}

/// Until live entities and citizen capacity are reconstructed, conservatively
/// treat progressing ship raids as active and defer unknown event types.
pub(crate) fn advance_unraided_night(data: &mut Compound, game_time: i64) -> Result<bool, &'static str> {
    let mut state = load(data)?;
    let events = match data.get(&"event_manager".into()) {
        None => &[][..],
        Some(Tag::Compound(events)) => list(events, "events_list")?,
        _ => return Err("invalid event manager"),
    };
    let mut active_raid = false;
    for event in events {
        let event = compound(event)?;
        let Some(Tag::String(name)) = event.get(&"name".into()) else { return Ok(false) };
        if !matches!(name.to_string_lossy().as_str(),
            "pirate_raid" | "barbarian_raid" | "egyptian_raid" | "amazon_raid" |
            "norsemen_raid" | "norsemen_ship_raid" | "pirate_ground_raid" | "drowned_pirate_raid") {
            return Ok(false);
        }
        let status = int(event, "eventStatus", 0)?;
        if !(0..=5).contains(&status) { return Ok(false); }
        active_raid |= matches!(status, 1 | 2);
    }
    if active_raid || game_time <= 0 {
        state.nights_since_last_raid = 0;
        save(data, &state)?;
        return Ok(true);
    }
    if state.nights_since_last_raid == 0 {
        if let Some(history) = state.histories.last() {
            if history.lost_citizens == 0 {
                state.raid_difficulty = state.raid_difficulty.saturating_add(1).min(14);
            } else {
                // With an explicitly empty building list Java's maxCitizens is
                // provably 1, regardless of research and configuration.
                let empty_buildings = matches!(data.get(&"buildingManager".into()),
                    Some(Tag::Compound(manager))
                        if matches!(manager.get(&"buildings".into()), Some(Tag::List(buildings)) if buildings.is_empty()));
                if !empty_buildings || history.lost_citizens < 0 { return Ok(false); }
                let lost_fraction = f64::from(history.lost_citizens);
                let reduction = (lost_fraction / 0.15) as i32;
                state.raid_difficulty = state.raid_difficulty.saturating_sub(reduction).max(1);
                state.extra_days_to_next_raid = (f64::from(
                    minecolonies_colony::raids::RaidConfig::default().average_nights_between_raids
                ) * 0.4).ceil() as i32;
            }
        }
    }
    state.nights_since_last_raid = state.nights_since_last_raid.wrapping_add(1);
    save(data, &state)?;
    Ok(true)
}

/// Java `determineRaidForNextDay` / `raidThisNight`; `pending` is transient.
pub(crate) fn schedule_raid(
    state: &RaidManager,
    pending: bool,
    eligible: bool,
    config: &minecolonies_colony::raids::RaidConfig,
    random: impl FnOnce() -> f64,
) -> bool {
    if pending { return true; }
    if !eligible || !config.enable_colony_raids || !state.can_have_raider_events {
        return false;
    }
    if state.nights_since_last_raid < config.minimum_nights_between_raids.wrapping_add(state.extra_days_to_next_raid) {
        return false;
    }
    if state.nights_since_last_raid > config.average_nights_between_raids.wrapping_add(2) {
        return true;
    }
    let denominator = config.average_nights_between_raids.wrapping_sub(config.minimum_nights_between_raids);
    random() < 1.0 / f64::from(denominator)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nbt_defaults_and_history_round_trip() {
        let mut source = Compound::new();
        assert_eq!(load(&source).unwrap().raid_difficulty, 1);
        source.insert("unrelated".into(), Tag::Int(9));
        let mut state = RaidManager::default();
        let mut history = RaidHistory::new(13, 9000);
        history.spawns.push(("minecolonies:barbarian_raid".into(), [-5, 64, 12]));
        history.lost_citizens = 2;
        history.difficulty = 1.25;
        state.histories.push(history);
        state.nights_since_last_raid = 4;
        save(&mut source, &state).unwrap();
        assert_eq!(load(&source).unwrap(), state);
        assert_eq!(source.get(&"unrelated".into()), Some(&Tag::Int(9)));
    }

    #[test]
    fn invalid_history_does_not_modify_input() {
        let mut source: Compound = [("raidhistory".into(), Tag::Int(3))].into();
        let original = source.clone();
        assert!(save(&mut source, &RaidManager::default()).is_err());
        assert_eq!(source, original);
    }

    #[test]
    fn history_extensions_survive_a_write() {
        let spawn: Compound = [
            ("raidtype".into(), Tag::String("minecolonies:amazon_raid".into())),
            ("extension".into(), Tag::Int(7)),
        ].into();
        let history: Compound = [
            ("extra".into(), Tag::Long(88)),
            ("spawnInfo".into(), Tag::List(vec![Tag::Compound(spawn)])),
        ].into();
        let mut source: Compound = [("raidhistory".into(), Tag::List(vec![Tag::Compound(history)]))].into();
        let state = load(&source).unwrap();
        save(&mut source, &state).unwrap();
        let Tag::Compound(history) = &list(&source, "raidhistory").unwrap()[0] else { panic!() };
        assert_eq!(history.get(&"extra".into()), Some(&Tag::Long(88)));
        let Tag::Compound(spawn) = &list(history, "spawnInfo").unwrap()[0] else { panic!() };
        assert_eq!(spawn.get(&"extension".into()), Some(&Tag::Int(7)));
    }

    #[test]
    fn nightfall_advances_only_if_existing_event_state_is_unambiguous() {
        let mut colony = Compound::new();
        assert_eq!(advance_unraided_night(&mut colony, 13000), Ok(true));
        assert_eq!(load(&colony).unwrap().nights_since_last_raid, 1);
        let events: Compound = [("events_list".into(), Tag::List(vec![Tag::Compound(Compound::new())]))].into();
        colony.insert("event_manager".into(), Tag::Compound(events));
        let before = colony.clone();
        assert_eq!(advance_unraided_night(&mut colony, 37000), Ok(false));
        assert_eq!(colony, before);
    }

    #[test]
    fn raid_frequency_respects_minimum_maximum_and_pending() {
        let config = minecolonies_colony::raids::RaidConfig::default();
        let mut state = RaidManager::default();
        state.nights_since_last_raid = 9;
        assert!(!schedule_raid(&state, false, true, &config, || panic!("too early")));
        state.nights_since_last_raid = 10;
        assert!(schedule_raid(&state, false, true, &config, || 0.24));
        assert!(!schedule_raid(&state, false, true, &config, || 0.25));
        state.extra_days_to_next_raid = 3;
        assert!(!schedule_raid(&state, false, true, &config, || panic!("delayed")));
        state.nights_since_last_raid = 17;
        assert!(schedule_raid(&state, false, true, &config, || panic!("guaranteed")));
        assert!(schedule_raid(&state, true, false, &config, || panic!("pending")));
        assert!(!schedule_raid(&state, false, false, &config, || panic!("ineligible")));
    }

    #[test]
    fn past_raid_without_losses_increases_difficulty_once() {
        let mut colony = Compound::new();
        let mut state = RaidManager::default();
        state.histories.push(RaidHistory::new(8, 1000));
        save(&mut colony, &state).unwrap();
        assert_eq!(advance_unraided_night(&mut colony, 13000), Ok(true));
        let state = load(&colony).unwrap();
        assert_eq!((state.raid_difficulty, state.nights_since_last_raid), (8, 1));
        assert_eq!(advance_unraided_night(&mut colony, 37000), Ok(true));
        let state = load(&colony).unwrap();
        assert_eq!((state.raid_difficulty, state.nights_since_last_raid), (8, 2));
    }

    #[test]
    fn first_night_after_losses_waits_for_population_capacity() {
        let mut colony = Compound::new();
        let mut state = RaidManager::default();
        let mut history = RaidHistory::new(8, 1000);
        history.lost_citizens = 1;
        state.histories.push(history);
        save(&mut colony, &state).unwrap();
        let before = colony.clone();
        assert_eq!(advance_unraided_night(&mut colony, 13000), Ok(false));
        assert_eq!(colony, before);
    }

    #[test]
    fn first_night_after_losses_uses_proven_minimum_capacity() {
        let mut colony = Compound::new();
        let mut state = RaidManager::default();
        let mut history = RaidHistory::new(8, 1000);
        history.lost_citizens = 1;
        state.histories.push(history);
        save(&mut colony, &state).unwrap();
        colony.insert("buildingManager".into(), Tag::Compound([
            ("buildings".into(), Tag::List(Vec::new())),
        ].into()));
        assert_eq!(advance_unraided_night(&mut colony, 13000), Ok(true));
        let state = load(&colony).unwrap();
        assert_eq!(state.raid_difficulty, 1);
        assert_eq!(state.extra_days_to_next_raid, 6);
        assert_eq!(state.nights_since_last_raid, 1);
    }

    #[test]
    fn known_active_raid_resets_nights_and_finished_raid_does_not() {
        let mut colony = Compound::new();
        let mut state = RaidManager::default();
        state.nights_since_last_raid = 5;
        save(&mut colony, &state).unwrap();
        let event = |status| Tag::Compound([
            ("name".into(), Tag::String("barbarian_raid".into())),
            ("eventStatus".into(), Tag::Int(status)),
        ].into());
        colony.insert("event_manager".into(), Tag::Compound([
            ("events_list".into(), Tag::List(vec![event(2)])),
        ].into()));
        assert_eq!(advance_unraided_night(&mut colony, 13000), Ok(true));
        assert_eq!(load(&colony).unwrap().nights_since_last_raid, 0);
        colony.insert("event_manager".into(), Tag::Compound([
            ("events_list".into(), Tag::List(vec![event(4)])),
        ].into()));
        assert_eq!(advance_unraided_night(&mut colony, 37000), Ok(true));
        assert_eq!(load(&colony).unwrap().nights_since_last_raid, 1);
    }
}
