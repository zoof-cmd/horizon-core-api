//! Per-level snapshots. Namespaces and NBT fields follow the 1.0.0 data.
use horizon_core_api::attachments::AttachmentError;
use horizon_core_api::saved::{Factory, LevelData, SavedData};
use mod_api::{Compound, ServerHost, Tag};

#[derive(Clone, Default)]
pub struct State(pub Compound);
impl SavedData for State {
    fn save(&self, output: &mut Compound) -> Result<(), AttachmentError> {
        *output = self.0.clone();
        Ok(())
    }
}
fn load(value: &Compound) -> Result<State, AttachmentError> {
    Ok(State(value.clone()))
}
pub fn read(host: &mut dyn ServerHost, name: &'static str) -> Result<State, AttachmentError> {
    Ok(host
        .get_data_storage()
        .get_or_create(Factory(State::default, load), name)?
        .value)
}
pub fn write(
    host: &mut dyn ServerHost,
    name: &'static str,
    value: State,
) -> Result<(), AttachmentError> {
    let mut entry = host
        .get_data_storage()
        .get_or_create(Factory(State::default, load), name)?;
    entry.value = value;
    entry.set_dirty()
}

pub const APPEARED: &str = "mcfriend:appeared";
pub const PLACED: &str = "mcfriend:placed";
pub const PRESENCE: &str = "mcfriend:presence";
pub const OWN_LOADING: &str = "mcfriend:own_loading";
pub const CHOPS: &str = "mcfriend:chops";

pub fn remember_chunk(data: &mut State, uuid: u128, x: i32, z: i32) -> bool {
    let id = format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        uuid >> 96,
        (uuid >> 80) & 0xffff,
        (uuid >> 64) & 0xffff,
        (uuid >> 48) & 0xffff,
        uuid & 0xffffffffffff
    );
    let chunk = ((z as u32 as u64) << 32 | x as u32 as u64) as i64;
    let entry = data
        .0
        .entry("borya".into())
        .or_insert_with(|| Tag::Compound(Compound::new()));
    let Tag::Compound(positions) = entry else {
        return false;
    };
    let key = id.as_str().into();
    if positions.get(&key) == Some(&Tag::Long(chunk)) {
        return false;
    }
    positions.insert(key, Tag::Long(chunk));
    true
}

pub fn pack([x, y, z]: [i32; 3]) -> i64 {
    ((((x as i64) & 0x3ffffff) << 38) | (((z as i64) & 0x3ffffff) << 12) | ((y as i64) & 0xfff))
        as i64
}
pub fn unpack(v: i64) -> [i32; 3] {
    [
        (v >> 38) as i32,
        (v << 52 >> 52) as i32,
        (v << 26 >> 38) as i32,
    ]
}
pub fn cells(data: &State) -> Vec<i64> {
    match data.0.get(&"cells".into()) {
        Some(Tag::List(chunks)) => chunks
            .iter()
            .filter_map(|v| match v {
                Tag::LongArray(a) => Some(a.as_slice()),
                _ => None,
            })
            .flatten()
            .copied()
            .collect(),
        _ => Vec::new(),
    }
}
pub fn nearby(data: &State, center: [i32; 3], radius: i32, cap: usize) -> Vec<i64> {
    cells(data)
        .into_iter()
        .filter(|&key| {
            let p = unpack(key);
            (0..3).all(|i| (i64::from(p[i]) - i64::from(center[i])).abs() <= i64::from(radius))
        })
        .take(cap)
        .collect()
}

pub fn mark(data: &mut State, pos: [i32; 3], present: bool) -> bool {
    let target = pack(pos);
    let mut all = cells(data);
    let old = all.contains(&target);
    if old == present {
        return false;
    }
    if present {
        all.push(target);
    } else {
        all.retain(|&v| v != target);
    }
    let mut chunks = std::collections::BTreeMap::<(i32, i32), Vec<i64>>::new();
    for cell in all {
        let [x, _, z] = unpack(cell);
        chunks.entry((x >> 4, z >> 4)).or_default().push(cell);
    }
    data.0.insert(
        "cells".into(),
        Tag::List(chunks.into_values().map(Tag::LongArray).collect()),
    );
    true
}

/// Presence's exponentially decaying seconds, one four-block cell per player.
pub fn add_presence(data: &mut State, uuid: u128, pos: [i32; 3], now: i64, seconds: f64) {
    let key = pack([pos[0] >> 2, pos[1] >> 2, pos[2] >> 2]);
    let id = [96, 64, 32, 0].map(|s| (uuid >> s) as i32).to_vec();
    let players = data
        .0
        .entry("players".into())
        .or_insert_with(|| Tag::List(Vec::new()));
    let Tag::List(players) = players else { return };
    let index = players.iter().position(|p| matches!(p, Tag::Compound(c) if c.get(&"player".into()) == Some(&Tag::IntArray(id.clone()))));
    let index = index.unwrap_or_else(|| {
        let mut p = Compound::new();
        p.insert("player".into(), Tag::IntArray(id));
        p.insert("cells".into(), Tag::LongArray(Vec::new()));
        p.insert("seconds".into(), Tag::IntArray(Vec::new()));
        p.insert("ticks".into(), Tag::LongArray(Vec::new()));
        players.push(Tag::Compound(p));
        players.len() - 1
    });
    let Tag::Compound(player) = &mut players[index] else {
        return;
    };
    let (Some(Tag::LongArray(keys)), Some(Tag::IntArray(values)), Some(Tag::LongArray(ticks))) = (
        player.get(&"cells".into()),
        player.get(&"seconds".into()),
        player.get(&"ticks".into()),
    ) else {
        return;
    };
    let (mut keys, mut values, mut ticks) = (keys.clone(), values.clone(), ticks.clone());
    let n = keys.len().min(values.len()).min(ticks.len());
    keys.truncate(n);
    values.truncate(n);
    ticks.truncate(n);
    if let Some(i) = keys.iter().position(|&k| k == key) {
        let old = f32::from_bits(values[i] as u32) as f64;
        let age = now.saturating_sub(ticks[i]).max(0) as f64;
        values[i] = ((old * 0.5_f64.powf(age / 120000.0) + seconds) as f32).to_bits() as i32;
        ticks[i] = now;
    } else {
        keys.push(key);
        values.push((seconds as f32).to_bits() as i32);
        ticks.push(now);
    }
    player.insert("cells".into(), Tag::LongArray(keys));
    player.insert("seconds".into(), Tag::IntArray(values));
    player.insert("ticks".into(), Tag::LongArray(ticks));
}

pub fn sweep_presence(data: &mut State, now: i64) -> bool {
    let Some(Tag::List(players)) = data.0.get_mut(&"players".into()) else {
        return false;
    };
    let mut changed = false;
    for player in players.iter_mut() {
        let Tag::Compound(player) = player else {
            continue;
        };
        let (Some(Tag::LongArray(keys)), Some(Tag::IntArray(values)), Some(Tag::LongArray(ticks))) = (
            player.get(&"cells".into()),
            player.get(&"seconds".into()),
            player.get(&"ticks".into()),
        ) else {
            continue;
        };
        let n = keys.len().min(values.len()).min(ticks.len());
        let (mut new_keys, mut new_values, mut new_ticks) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..n {
            let age = now.saturating_sub(ticks[i]).max(0) as f64;
            if f32::from_bits(values[i] as u32) as f64 * 0.5_f64.powf(age / 120000.0) < 1.0 {
                changed = true;
            } else {
                new_keys.push(keys[i]);
                new_values.push(values[i]);
                new_ticks.push(ticks[i]);
            }
        }
        if n != keys.len() || n != values.len() || n != ticks.len() {
            changed = true;
        }
        player.insert("cells".into(), Tag::LongArray(new_keys));
        player.insert("seconds".into(), Tag::IntArray(new_values));
        player.insert("ticks".into(), Tag::LongArray(new_ticks));
    }
    players.retain(|p| !matches!(p, Tag::Compound(c) if matches!(c.get(&"cells".into()), Some(Tag::LongArray(v)) if v.is_empty())));
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn positions_round_trip_negative_coordinates() {
        for p in [[-100, -64, 100], [0, 0, 0], [12345, 320, -54321]] {
            assert_eq!(unpack(pack(p)), p);
        }
    }
    #[test]
    fn marks_are_chunked_and_removable() {
        let mut data = State::default();
        assert!(mark(&mut data, [-1, 64, -1], true));
        assert!(mark(&mut data, [16, 64, 0], true));
        assert!(!mark(&mut data, [-1, 64, -1], true));
        assert_eq!(nearby(&data, [0, 64, 0], 8, 99), vec![pack([-1, 64, -1])]);
        assert!(mark(&mut data, [-1, 64, -1], false));
        assert!(nearby(&data, [0, 64, 0], 8, 99).is_empty());
    }
    #[test]
    fn own_loading_remembers_chunk_once_per_change() {
        let mut data = State::default();
        assert!(remember_chunk(&mut data, 1, -2, 5));
        assert!(!remember_chunk(&mut data, 1, -2, 5));
        let Tag::Compound(entries) = &data.0[&"borya".into()] else {
            panic!("borya")
        };
        let key = "00000000-0000-0000-0000-000000000001";
        assert_eq!(
            entries.get(&key.into()),
            Some(&Tag::Long(((5u64 << 32) | 0xffff_fffe) as i64))
        );
    }
    #[test]
    fn presence_decays_by_half_life() {
        let mut state = State::default();
        add_presence(&mut state, 5, [-1, 64, -1], 0, 4.0);
        add_presence(&mut state, 5, [-1, 64, -1], 120000, 1.0);
        let Tag::List(players) = &state.0[&"players".into()] else {
            panic!("players")
        };
        let Tag::Compound(p) = &players[0] else {
            panic!("player")
        };
        let Tag::IntArray(v) = &p[&"seconds".into()] else {
            panic!("seconds")
        };
        assert_eq!(f32::from_bits(v[0] as u32), 3.0);
    }
}
