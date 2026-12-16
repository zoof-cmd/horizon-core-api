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
    /// `InventoryCitizen.write`: research grows the inventory but never shrinks it.
    pub fn apply_research(&mut self, effect: f64) -> bool {
        if !(effect > 0.0) { return false; }
        let target = (27.0 + effect) as i32;
        if self.size >= target { return false; }
        self.size = target;
        true
    }

    pub fn read(citizen: &Compound) -> Option<Self> {
        fn int(c: &Compound, key: &str) -> i32 {
            match c.get(&key.into()) { Some(Tag::Int(v)) => *v, _ => 0 }
        }
        fn list(c: &Compound, key: &str) -> Option<Vec<Compound>> {
            let Tag::List(values) = c.get(&key.into())? else { return None };
            values.iter().map(|v| match v {
                Tag::Compound(value) => Some(value.clone()),
                _ => None,
            }).collect()
        }
        // CitizenData only invokes InventoryCitizen.read when inventory exists.
        if citizen.get(&"inventory".into()).is_none() {
            return Some(Self::default());
        }
        let mut main = list(citizen, "inventory")?;
        let (saved_size, armor) = if citizen.get(&"armorinventory".into()).is_some() {
            (int(citizen, "invsize"), list(citizen, "armorinventory")?)
        } else {
            // Pre-armor saves store the inventory size in the first list entry.
            let size = main.first().map(|header| int(header, "tagSIze")).unwrap_or(0);
            if !main.is_empty() { main.remove(0); }
            (size, Vec::new())
        };
        let size = if saved_size > 27 { saved_size - saved_size % 9 } else { 27 };
        Some(Self {
            size,
            main,
            armor,
            main_hand: int(citizen, "HeldItemSlot"),
            off_hand: int(citizen, "OffhandHeldItemSlot"),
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

    #[test]
    fn absent_inventory_keeps_java_constructor_defaults() {
        assert_eq!(Inventory::read(&Compound::default()), Some(Inventory::default()));
    }

    #[test]
    fn research_grows_only_and_uses_java_integer_conversion() {
        let mut inventory = Inventory::default();
        assert!(!inventory.apply_research(0.0));
        assert!(!inventory.apply_research(-1.0));
        assert!(!inventory.apply_research(0.5));
        assert!(inventory.apply_research(9.8));
        assert_eq!(inventory.size, 36);
        assert!(!inventory.apply_research(3.0));
        assert_eq!(inventory.size, 36);
    }

    #[test]
    fn reads_legacy_size_header_and_rounds_to_rows() {
        let citizen: Compound = [
            ("inventory".into(), Tag::List(vec![
                Tag::Compound([("tagSIze".into(), Tag::Int(38))].into()),
                Tag::Compound([
                    ("Slot".into(), Tag::Byte(1)),
                    ("id".into(), Tag::String("minecraft:stone".into())),
                    ("count".into(), Tag::Int(2)),
                ].into()),
            ])),
        ].into();
        let inventory = Inventory::read(&citizen).unwrap();
        assert_eq!(inventory.size, 36);
        assert_eq!(inventory.main.len(), 1);
        assert!(inventory.armor.is_empty());
        assert_eq!(inventory.main_hand, 0);
        assert_eq!(inventory.off_hand, 0);
    }
}
