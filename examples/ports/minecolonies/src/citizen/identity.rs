//! The identifying fields read from `CitizenData`'s NBT record.
use mod_api::{Compound, Tag};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Identity {
    pub id: i32,
    pub name: String,
    pub female: bool,
}

impl Identity {
    pub fn read(data: &Compound) -> Option<Self> {
        let (Some(Tag::Int(id)), Some(Tag::String(name)), Some(Tag::Byte(female))) =
            (data.get(&"id".into()), data.get(&"name".into()), data.get(&"female".into()))
        else {
            return None;
        };
        if *id <= 0 { return None; }
        Some(Self { id: *id, name: name.to_string_lossy(), female: *female != 0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_java_identity_without_mutating_other_fields() {
        let data: Compound = [
            ("id".into(), Tag::Int(7)),
            ("name".into(), Tag::String("Ada".into())),
            ("female".into(), Tag::Byte(1)),
            ("unrelated".into(), Tag::IntArray(vec![1, 2, 3])),
        ].into();
        assert_eq!(Identity::read(&data), Some(Identity { id: 7, name: "Ada".into(), female: true }));
        assert_eq!(data.get(&"unrelated".into()), Some(&Tag::IntArray(vec![1, 2, 3])));
    }

    #[test]
    fn rejects_missing_or_invalid_identifiers() {
        assert!(Identity::read(&Compound::default()).is_none());
        let data: Compound = [
            ("id".into(), Tag::Int(0)),
            ("name".into(), Tag::String("Ada".into())),
            ("female".into(), Tag::Byte(1)),
        ].into();
        assert!(Identity::read(&data).is_none());
    }
}
