//! Citizen inventory NBT. Stack compounds remain opaque so 26.3 components
//! and tags unknown to the port are not lost.
use mod_api::{Compound, Tag};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Inventory {
    pub size: i32,
    pub main: Vec<Compound>,
    pub armor: Vec<Compound>,
    pub main_hand: i32,
    pub off_hand: i32,
}

impl Default for Inventory {
    fn default() -> Self {
        Self { size: 27, main: Vec::new(), armor: Vec::new(), main_hand: -1, off_hand: -1 }
    }
}

impl Inventory {
    pub fn read(citizen: &Compound) -> Option<Self> {
        fn int(c: &Compound, key: &str) -> Option<i32> {
            match c.get(&key.into()) { Some(Tag::Int(v)) => Some(*v), _ => None }
        }
        fn list(c: &Compound, key: &str) -> Option<Vec<Compound>> {
            let Tag::List(values) = c.get(&key.into())? else { return None };
            values.iter().map(|v| match v {
                Tag::Compound(value) => Some(value.clone()),
                _ => None,
            }).collect()
        }
        Some(Self {
            size: int(citizen, "invsize")?,
            main: list(citizen, "inventory")?,
            armor: list(citizen, "armorinventory")?,
            main_hand: int(citizen, "HeldItemSlot")?,
            off_hand: int(citizen, "OffhandHeldItemSlot")?,
        })
    }

    pub fn write(&self, citizen: &mut Compound) {
        citizen.insert("invsize".into(), Tag::Int(self.size));
        citizen.insert("inventory".into(), Tag::List(self.main.iter().cloned().map(Tag::Compound).collect()));
        citizen.insert("armorinventory".into(), Tag::List(self.armor.iter().cloned().map(Tag::Compound).collect()));
        citizen.insert("HeldItemSlot".into(), Tag::Int(self.main_hand));
        citizen.insert("OffhandHeldItemSlot".into(), Tag::Int(self.off_hand));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_stack_components_and_unrelated_citizen_tags() {
        let components: Compound = [
            ("minecraft:custom_data".into(), Tag::Compound([
                ("opaque".into(), Tag::IntArray(vec![1, -2, 3])),
            ].into())),
        ].into();
        let stack: Compound = [
            ("Slot".into(), Tag::Byte(5)),
            ("id".into(), Tag::String("minecraft:diamond_pickaxe".into())),
            ("count".into(), Tag::Int(1)),
            ("components".into(), Tag::Compound(components)),
        ].into();
        let expected = Inventory { size: 36, main: vec![stack], armor: Vec::new(), main_hand: 5, off_hand: -1 };
        let mut original: Compound = [("unknown".into(), Tag::Long(42))].into();
        expected.write(&mut original);
        let decoded = Inventory::read(&original).unwrap();
        let mut saved: Compound = [("unknown".into(), Tag::Long(42))].into();
        decoded.write(&mut saved);
        assert_eq!(decoded, expected);
        assert_eq!(saved, original);
    }

    #[test]
    fn malformed_inventory_does_not_become_empty() {
        let mut value = Compound::default();
        Inventory::default().write(&mut value);
        value.insert("inventory".into(), Tag::List(vec![Tag::Int(1)]));
        assert!(Inventory::read(&value).is_none());
    }
}
