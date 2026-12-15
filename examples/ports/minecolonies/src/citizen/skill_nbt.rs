//! CitizenSkillHandler NBT without lossy JSON conversion.
use minecolonies_colony::citizen::{Skill, Skills};
use mod_api::{Compound, Tag};

fn integer(data: &Compound, key: &str) -> Option<i32> {
    match data.get(&key.into()) {
        None => Some(0),
        Some(Tag::Byte(v)) => Some(i32::from(*v)),
        Some(Tag::Short(v)) => Some(i32::from(*v)),
        Some(Tag::Int(v)) => Some(*v),
        _ => None,
    }
}

fn number(data: &Compound, key: &str) -> Option<f64> {
    match data.get(&key.into()) {
        None => Some(0.0),
        Some(Tag::Byte(v)) => Some(f64::from(*v)),
        Some(Tag::Short(v)) => Some(f64::from(*v)),
        Some(Tag::Int(v)) => Some(f64::from(*v)),
        Some(Tag::Long(v)) => Some(*v as f64),
        Some(Tag::Float(v)) => Some(f64::from(f32::from_bits(*v))),
        Some(Tag::Double(v)) => Some(f64::from_bits(*v)),
        _ => None,
    }
}

pub(crate) fn equal(a: &Skills, b: &Skills) -> bool {
    a.skills.iter().zip(&b.skills).all(|(a, b)|
        a.level == b.level && a.experience.to_bits() == b.experience.to_bits())
}

pub(crate) fn read(citizen: &Compound) -> Option<Skills> {
    let mut skills = Skills::default();
    let data = match citizen.get(&"newSkills".into()) {
        None => return Some(skills),
        Some(Tag::Compound(data)) => data,
        _ => return None,
    };
    let entries = match data.get(&"levelMap".into()) {
        None => return Some(skills),
        Some(Tag::List(entries)) => entries,
        _ => return None,
    };
    for entry in entries {
        let Tag::Compound(entry) = entry else { return None };
        let ordinal = integer(entry, "skill")?;
        let Some(skill) = usize::try_from(ordinal).ok().and_then(Skill::from_ordinal) else { continue };
        skills.skills[skill as usize].level = integer(entry, "level")?.clamp(1, 99);
        skills.skills[skill as usize].experience = number(entry, "experience")?;
    }
    Some(skills)
}

pub(crate) fn write(citizen: &Compound, before: &Skills, after: &Skills) -> Option<Compound> {
    let mut result = citizen.clone();
    let mut data = match result.remove(&"newSkills".into()) {
        None => Compound::new(), Some(Tag::Compound(data)) => data, _ => return None,
    };
    let entries = match data.remove(&"levelMap".into()) {
        None => Vec::new(), Some(Tag::List(entries)) => entries, _ => return None,
    };
    let mut seen = [false; 11];
    let mut out = Vec::new();
    for entry in entries {
        let Tag::Compound(mut entry) = entry else { return None };
        let ordinal = integer(&entry, "skill")?;
        let Some(skill) = usize::try_from(ordinal).ok().and_then(Skill::from_ordinal) else {
            out.push(Tag::Compound(entry));
            continue;
        };
        let index = skill as usize;
        if seen[index] { return None; }
        seen[index] = true;
        let old = before.skills[index];
        let new = after.skills[index];
        if old.level != new.level { entry.insert("level".into(), Tag::Int(new.level)); }
        if old.experience.to_bits() != new.experience.to_bits() {
            entry.insert("experience".into(), Tag::Double(new.experience.to_bits()));
        }
        out.push(Tag::Compound(entry));
    }
    for skill in Skill::ALL {
        let i = skill as usize;
        if !seen[i] {
            out.push(Tag::Compound([
                ("skill".into(), Tag::Int(i as i32)),
                ("level".into(), Tag::Int(after.skills[i].level)),
                ("experience".into(), Tag::Double(after.skills[i].experience.to_bits())),
            ].into()));
        }
    }
    data.insert("levelMap".into(), Tag::List(out));
    result.insert("newSkills".into(), Tag::Compound(data));
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_nan_and_unknown_tags_when_updating_another_skill() {
        let input: Compound = [("newSkills".into(), Tag::Compound([
            ("future".into(), Tag::Long(7)),
            ("levelMap".into(), Tag::List(vec![Tag::Compound([
                ("skill".into(), Tag::Int(0)), ("level".into(), Tag::Int(2)),
                ("experience".into(), Tag::Double(0x7ff8_0000_0000_0001)),
                ("extra".into(), Tag::Int(3)),
            ].into())])),
        ].into()))].into();
        let before = read(&input).unwrap();
        let mut after = before.clone();
        after.increment_level(Skill::Mana, 2);
        let saved = write(&input, &before, &after).unwrap();
        assert!(equal(&read(&saved).unwrap(), &after));
        let Some(Tag::Compound(data)) = saved.get(&"newSkills".into()) else { panic!() };
        assert_eq!(data.get(&"future".into()), Some(&Tag::Long(7)));
        let Some(Tag::List(entries)) = data.get(&"levelMap".into()) else { panic!() };
        let Tag::Compound(first) = &entries[0] else { panic!() };
        assert_eq!(first.get(&"experience".into()), Some(&Tag::Double(0x7ff8_0000_0000_0001)));
        assert_eq!(first.get(&"extra".into()), Some(&Tag::Int(3)));
    }
}
