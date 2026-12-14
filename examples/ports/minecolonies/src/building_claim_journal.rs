//! Persistent operations awaiting building-claim chunks.

use mod_api::{Compound, Tag};
const KEY: &str = "pendingBuildingClaims";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub target: [i32; 3],
    pub upgrade: Option<i32>,
    pub claims: Vec<([i32; 3], [i32; 2])>,
}

fn position(pos: [i32; 3]) -> Tag {
    Tag::Compound(
        [
            ("x".into(), Tag::Int(pos[0])),
            ("y".into(), Tag::Int(pos[1])),
            ("z".into(), Tag::Int(pos[2])),
        ]
        .into(),
    )
}

fn decode(tag: &Tag) -> Result<Entry, &'static str> {
    let Tag::Compound(c) = tag else {
        return Err("invalid pending claim");
    };
    let target = c
        .get(&"target".into())
        .and_then(crate::hut_removal::position)
        .ok_or("invalid pending target")?;
    let upgrade = match c.get(&"upgrade".into()) {
        None => None,
        Some(Tag::Int(level)) if *level > 0 => Some(*level),
        _ => return Err("invalid pending upgrade"),
    };
    let Some(Tag::List(values)) = c.get(&"claims".into()) else {
        return Err("invalid pending claims");
    };
    let mut claims = Vec::new();
    for value in values {
        let Tag::Compound(value) = value else {
            return Err("invalid pending claim entry");
        };
        let at = value
            .get(&"building".into())
            .and_then(crate::hut_removal::position)
            .ok_or("invalid pending building")?;
        let (Some(Tag::Int(x)), Some(Tag::Int(z))) =
            (value.get(&"x".into()), value.get(&"z".into()))
        else {
            return Err("invalid pending chunk");
        };
        claims.push((at, [*x, *z]));
    }
    Ok(Entry {
        target,
        upgrade,
        claims,
    })
}

fn encode(entry: &Entry) -> Tag {
    let mut c: Compound = [
        ("target".into(), position(entry.target)),
        (
            "claims".into(),
            Tag::List(
                entry
                    .claims
                    .iter()
                    .map(|(at, chunk)| {
                        Tag::Compound(
                            [
                                ("building".into(), position(*at)),
                                ("x".into(), Tag::Int(chunk[0])),
                                ("z".into(), Tag::Int(chunk[1])),
                            ]
                            .into(),
                        )
                    })
                    .collect(),
            ),
        ),
    ]
    .into();
    if let Some(level) = entry.upgrade {
        c.insert("upgrade".into(), Tag::Int(level));
    }
    Tag::Compound(c)
}

pub(crate) fn read(colony: &Compound) -> Result<Vec<Entry>, &'static str> {
    match colony.get(&KEY.into()) {
        None => Ok(Vec::new()),
        Some(Tag::List(values)) => values.iter().map(decode).collect(),
        _ => Err("invalid pending claim journal"),
    }
}

pub(crate) fn insert(colony: &mut Compound, entry: &Entry) -> Result<(), &'static str> {
    if read(colony)?.contains(entry) {
        return Ok(());
    }
    match colony
        .entry(KEY.into())
        .or_insert_with(|| Tag::List(Vec::new()))
    {
        Tag::List(values) => values.push(encode(entry)),
        _ => return Err("invalid pending claim journal"),
    }
    Ok(())
}

pub(crate) fn remove(colony: &mut Compound, entry: &Entry) -> Result<(), &'static str> {
    read(colony)?;
    if let Some(Tag::List(values)) = colony.get_mut(&KEY.into()) {
        values.retain(|value| decode(value).as_ref() != Ok(entry));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_operations_roundtrip_and_keep_other_colony_data() {
        let mut colony: mod_api::Compound = [("other".into(), mod_api::Tag::Int(42))].into();
        let entry = Entry {
            target: [-1, 70, 33],
            upgrade: Some(4),
            claims: vec![([-1, 70, 33], [-1, 2]), ([-1, 70, 33], [0, 2])],
        };
        insert(&mut colony, &entry).unwrap();
        insert(&mut colony, &entry).unwrap();
        assert_eq!(read(&colony).unwrap(), vec![entry.clone()]);
        remove(&mut colony, &entry).unwrap();
        assert!(read(&colony).unwrap().is_empty());
        assert_eq!(colony.get(&"other".into()), Some(&mod_api::Tag::Int(42)));
    }

    #[test]
    fn malformed_journal_is_never_overwritten() {
        let mut colony: mod_api::Compound =
            [("pendingBuildingClaims".into(), mod_api::Tag::Int(7))].into();
        let before = colony.clone();
        let entry = Entry {
            target: [0, 0, 0],
            upgrade: None,
            claims: vec![],
        };
        assert!(insert(&mut colony, &entry).is_err());
        assert_eq!(colony, before);
    }
}
