//! Java WarehouseModule's storage upgrade value.
use mod_api::{Compound, Tag};

use super::{ModuleBinding, PersistentBuildingModule};

pub(super) struct WarehouseModule {
    binding: ModuleBinding,
    storage_upgrade: i32,
}

impl WarehouseModule {
    pub(super) fn new(building: [i32; 3], key: &str) -> Self {
        Self {
            binding: ModuleBinding { building, producer_key: key.to_owned(), dirty: false },
            storage_upgrade: 0,
        }
    }

    pub(super) fn storage_upgrade(&self) -> i32 { self.storage_upgrade }

    /// Java increments without marking the module or building dirty.
    pub(super) fn increment_storage_upgrade(&mut self) {
        self.storage_upgrade = self.storage_upgrade.wrapping_add(1);
    }
}

impl PersistentBuildingModule for WarehouseModule {
    fn binding(&self) -> &ModuleBinding { &self.binding }

    fn read(&mut self, source: &Compound) -> Result<(), String> {
        self.storage_upgrade = match source.get(&"tagStorage".into()) {
            Some(Tag::Int(value)) => *value,
            None => 0,
            _ => return Err("invalid tagStorage".into()),
        };
        Ok(())
    }

    fn write(&self, target: &mut Compound) -> Result<(), String> {
        target.insert("tagStorage".into(), Tag::Int(self.storage_upgrade));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building_modules::{produce_module, read_module, server_producers, write_module};
    use minecolonies_colony::buildings::BuildingRegistry;

    #[test]
    fn java_legacy_nested_roundtrip_and_increment() {
        let mut module = WarehouseModule::new([1, 2, 3], "warehouse_options");
        let mut building: Compound = [("tagStorage".into(), Tag::Int(2))].into();
        read_module(&mut module, &building).unwrap();
        assert_eq!(module.storage_upgrade(), 2);
        module.increment_storage_upgrade();
        assert!(!module.binding.dirty);
        write_module(&module, &mut building).unwrap();
        let mut loaded = WarehouseModule::new([1, 2, 3], "warehouse_options");
        read_module(&mut loaded, &building).unwrap();
        assert_eq!(loaded.storage_upgrade(), 3);
        assert_eq!(building.get(&"tagStorage".into()), Some(&Tag::Int(2)));
    }

    #[test]
    fn factory_uses_registered_warehouse_producer() {
        let registry = BuildingRegistry::minecolonies();
        let producer = server_producers(&registry, "minecolonies:warehouse").unwrap()
            .into_iter().find(|p| p.key == "warehouse_options").unwrap();
        let module = produce_module(producer, [1, 2, 3]).unwrap();
        assert_eq!(module.binding().producer_key, "warehouse_options");
        assert_eq!(module.binding().building, [1, 2, 3]);
    }
}
