//! Migration of pre-`newSkills` `CitizenData.levelMap` records.
use minecolonies_colony::citizen::{Skill, Skills};
use minecolonies_data::rand::Rand;
use mod_api::{Compound, Tag};
use std::collections::HashMap;

/// Java calls this with the citizen's *live* happiness after loading its
/// happiness handler. The caller must not substitute colony-wide happiness.
pub(crate) fn migrate(data: &mut Compound, happiness: i32, rand: &mut dyn Rand) -> Option<bool> {
    if data.contains_key(&"newSkills".into()) { return Some(false); }
    let Some(raw) = data.get(&"levelMap".into()) else { return Some(false) };
    let Tag::List(entries) = raw else { return None };
    let mut levels: HashMap<Vec<u16>, (usize, i32)> = HashMap::new();
    for (order, entry) in entries.iter().enumerate() {
        let Tag::Compound(entry) = entry else { return None };
        let name = match entry.get(&"name".into()) {
            Some(Tag::String(value)) => value.0.clone(), None => Vec::new(), _ => return None,
        };
        let level = match entry.get(&"level".into()) {
            Some(Tag::Int(value)) => (*value).min(99), None => 0, _ => return None,
        };
        levels.entry(name).and_modify(|entry| entry.1 = level).or_insert((order, level));
    }
    // Java HashMap starts at capacity 16 and resizes at 0.75. Hash spread is
    // hashCode ^ (hashCode >>> 16); within a bucket insertion order is kept.
    let mut capacity = 16_usize;
    while levels.len() > capacity * 3 / 4 { capacity = capacity.checked_mul(2)?; }
    let hash = |name: &[u16]| {
        let h = name.iter().fold(0_u32, |h, unit| h.wrapping_mul(31).wrapping_add(u32::from(*unit)));
        h ^ (h >> 16)
    };
    let mut ordered: Vec<_> = levels.iter().collect();
    // Java may resize/treeify collision-heavy bins before the normal load
    // threshold. Refuse those uncommon inputs instead of changing RNG order.
    let mut initial_bins = [0_usize; 16];
    for name in levels.keys() {
        let bin = (hash(name) as usize) & 15;
        initial_bins[bin] += 1;
        if initial_bins[bin] >= 8 { return None; }
    }
    ordered.sort_by_key(|(name, (order, _))| ((hash(name) as usize) & (capacity - 1), *order));
    let mut skills = Skills::init(happiness, rand);
    for (_, (_, level)) in ordered {
        let primary = Skill::ALL[rand.next_int(Skill::ALL.len() as u32) as usize];
        let secondary = Skill::ALL[rand.next_int(Skill::ALL.len() as u32) as usize];
        skills.increment_level(primary, *level / 2);
        skills.increment_level(secondary, *level / 4);
    }
    data.insert("newSkills".into(), super::tag(&skills.to_json())?);
    Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;

    #[test]
    fn migrates_old_levels_once_and_preserves_unknown_fields() {
        let mut tag: Compound = [
            ("levelMap".into(), Tag::List(vec![Tag::Compound([
                ("name".into(), Tag::String("builder".into())),
                ("level".into(), Tag::Int(20)),
            ].into())])),
            ("future".into(), Tag::Long(8)),
        ].into();
        let mut rand = JavaRandom::new(4);
        assert_eq!(migrate(&mut tag, 5, &mut rand), Some(true));
        assert!(matches!(tag.get(&"newSkills".into()), Some(Tag::Compound(_))));
        assert_eq!(tag.get(&"future".into()), Some(&Tag::Long(8)));
        let saved = tag.clone();
        assert_eq!(migrate(&mut tag, 5, &mut rand), Some(false));
        assert_eq!(tag, saved);
    }
}
