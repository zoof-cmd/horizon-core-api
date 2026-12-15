//! MinimumStockModule's Java-shaped item stacks and quantities.
use mod_api::{Compound, Tag};
use super::{ModuleBinding, PersistentBuildingModule};

pub(super) struct MinimumStock {
    binding: ModuleBinding,
    entries: Vec<Compound>,
}

impl MinimumStock {
    pub(super) fn new(building: [i32; 3], key: &str) -> Self {
        Self {
            binding: ModuleBinding { building, producer_key: key.to_owned(), dirty: false },
            entries: Vec::new(),
        }
    }
}

impl PersistentBuildingModule for MinimumStock {
    fn binding(&self) -> &ModuleBinding { &self.binding }

    fn read(&mut self, source: &Compound) -> Result<(), String> {
        let entries = match source.get(&"minstock".into()) {
            None => { self.entries.clear(); return Ok(()) },
            Some(Tag::List(entries)) => entries,
            _ => return Err("invalid minimum stock".into()),
        };
        let mut decoded = Vec::new();
        for entry in entries {
            let Tag::Compound(entry) = entry else { return Err("invalid minimum stock item".into()) };
            let mut item = entry.clone();
            match item.get(&"quantity".into()) {
                Some(Tag::Int(_)) => {},
                None => { item.insert("quantity".into(), Tag::Int(0)); },
                _ => return Err("invalid minimum stock quantity".into()),
            }
            decoded.push(item);
        }
        self.entries = decoded;
        // TODO(Port): ItemStorage equality and the building request lifecycle.
        Ok(())
    }

    fn write(&self, target: &mut Compound) -> Result<(), String> {
        target.insert("minstock".into(), Tag::List(self.entries.iter().cloned().map(Tag::Compound).collect()));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building_modules::{read_module, write_module};

    #[test]
    fn java_item_stack_fields_and_quantity_survive_legacy_migration() {
        let mut building: Compound = [("minstock".into(), Tag::List(vec![Tag::Compound([
            ("id".into(), Tag::String("minecraft:bread".into())),
            ("Count".into(), Tag::Byte(1)),
            ("quantity".into(), Tag::Int(5)),
            ("tag".into(), Tag::Compound([("foreign".into(), Tag::Int(9))].into())),
        ].into())]))].into();
        let mut module = MinimumStock::new([1, 2, 3], "min_stock");
        read_module(&mut module, &building).unwrap();
        let original = module.entries.clone();
        write_module(&module, &mut building).unwrap();
        let mut restored = MinimumStock::new([1, 2, 3], "min_stock");
        read_module(&mut restored, &building).unwrap();
        assert_eq!(restored.entries, original);
    }

    #[test]
    fn invalid_quantity_does_not_replace_existing_entries() {
        let mut module = MinimumStock::new([1, 2, 3], "min_stock");
        module.entries.push([("quantity".into(), Tag::Int(2))].into());
        let source: Compound = [("minstock".into(), Tag::List(vec![Tag::Compound([
            ("quantity".into(), Tag::String("bad".into())),
        ].into())]))].into();
        assert!(module.read(&source).is_err());
        assert_eq!(module.entries.len(), 1);
    }
}
