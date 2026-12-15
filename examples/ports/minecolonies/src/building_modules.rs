//! Building module persistence infrastructure. Concrete modules opt in separately.
use minecolonies_colony::buildings::{BuildingRegistry, ModuleDef};
use mod_api::{Compound, Tag};

mod warehouse;
mod warehouse_queue;

/// Identifies a module instance without borrowing its owning building.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModuleBinding {
    pub building: [i32; 3],
    pub producer_key: String,
    pub dirty: bool,
}

/// The persistence portion of Java's IBuildingModule and IPersistentModule.
/// Runtime lifecycle and networking are intentionally not implemented here.
pub(crate) trait PersistentBuildingModule {
    fn binding(&self) -> &ModuleBinding;
    fn read(&mut self, source: &Compound) -> Result<(), String>;
    fn write(&self, target: &mut Compound) -> Result<(), String>;
}

/// Construct supported modules from registered producers. Unsupported
/// producers remain owned by their respective ports and are left untouched.
pub(crate) fn produce_module(
    producer: &ModuleDef,
    building: [i32; 3],
) -> Option<Box<dyn PersistentBuildingModule>> {
    match producer.kind.as_str() {
        "WarehouseModule" => Some(Box::new(warehouse::WarehouseModule::new(
            building,
            &producer.key,
        ))),
        "WarehouseRequestQueueModule" => Some(Box::new(warehouse_queue::WarehouseQueue::new(
            building,
            &producer.key,
        ))),
        _ => None,
    }
}

/// Java BuildingEntry creates server modules in the registered order. A `null`
/// producer is view-only, and does not create a server module.
pub(crate) fn server_producers<'a>(
    registry: &'a BuildingRegistry,
    building_type: &str,
) -> Result<Vec<&'a ModuleDef>, String> {
    let building = registry.get(building_type).ok_or("unknown building type")?;
    building.modules.iter().filter_map(|key| {
        match registry.modules.get(key) {
            Some(module) if module.kind == "null" => None,
            Some(module) => Some(Ok(module)),
            None => Some(Err(format!("unknown module producer: {key}"))),
        }
    }).collect()
}

/// Select the named module compound or the legacy building root.
pub(crate) fn module_source<'a>(building: &'a Compound, key: &str) -> Result<&'a Compound, String> {
    match building.get(&"building_modules".into()) {
        None => Ok(building),
        Some(Tag::Compound(modules)) => match modules.get(&key.into()) {
            None => Ok(building),
            Some(Tag::Compound(module)) => Ok(module),
            Some(_) => Err(format!("invalid module {key}")),
        },
        Some(_) => Err("invalid building_modules".into()),
    }
}

pub(crate) fn read_module(module: &mut dyn PersistentBuildingModule, building: &Compound) -> Result<(), String> {
    let source = module_source(building, &module.binding().producer_key)?;
    module.read(source)
}

/// Preserve unrelated NBT, including modules managed by other groups. Commit
/// only after the module has serialized successfully.
pub(crate) fn write_module(module: &dyn PersistentBuildingModule, building: &mut Compound) -> Result<(), String> {
    let key = &module.binding().producer_key;
    let mut modules = match building.get(&"building_modules".into()) {
        None => Compound::default(),
        Some(Tag::Compound(modules)) => modules.clone(),
        Some(_) => return Err("invalid building_modules".into()),
    };
    let mut data = match modules.get(&key.as_str().into()) {
        None => Compound::default(),
        Some(Tag::Compound(data)) => data.clone(),
        Some(_) => return Err(format!("invalid module {key}")),
    };
    module.write(&mut data)?;
    modules.insert(key.as_str().into(), Tag::Compound(data));
    building.insert("building_modules".into(), Tag::Compound(modules));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestModule { binding: ModuleBinding, value: i32 }
    impl PersistentBuildingModule for TestModule {
        fn binding(&self) -> &ModuleBinding { &self.binding }
        fn read(&mut self, source: &Compound) -> Result<(), String> {
            self.value = match source.get(&"value".into()) {
                Some(Tag::Int(value)) => *value,
                None => 0,
                _ => return Err("invalid value".into()),
            };
            Ok(())
        }
        fn write(&self, target: &mut Compound) -> Result<(), String> {
            target.insert("value".into(), Tag::Int(self.value));
            Ok(())
        }
    }
    fn module() -> TestModule {
        TestModule { binding: ModuleBinding { building: [1, 2, 3], producer_key: "example".into(), dirty: false }, value: 0 }
    }
    #[test]
    fn reads_legacy_or_named_module_and_preserves_other_data() {
        let mut building: Compound = [("value".into(), Tag::Int(2))].into();
        let mut module = module();
        read_module(&mut module, &building).unwrap();
        assert_eq!(module.value, 2);
        building.insert("building_modules".into(), Tag::Compound([
            ("example".into(), Tag::Compound([("value".into(), Tag::Int(3)), ("extra".into(), Tag::Int(4))].into())),
            ("living".into(), Tag::Compound([("residents".into(), Tag::IntArray(vec![9]))].into())),
        ].into()));
        read_module(&mut module, &building).unwrap();
        assert_eq!(module.value, 3);
        module.value = 5;
        write_module(&module, &mut building).unwrap();
        let Tag::Compound(modules) = building.get(&"building_modules".into()).unwrap() else { panic!() };
        let Tag::Compound(data) = modules.get(&"example".into()).unwrap() else { panic!() };
        assert_eq!(data.get(&"value".into()), Some(&Tag::Int(5)));
        assert_eq!(data.get(&"extra".into()), Some(&Tag::Int(4)));
        assert!(modules.contains_key(&"living".into()));
        assert_eq!(building.get(&"value".into()), Some(&Tag::Int(2)));
    }
    #[test]
    fn malformed_modules_are_not_overwritten() {
        let mut building: Compound = [("building_modules".into(), Tag::Int(4))].into();
        let before = building.clone();
        assert!(read_module(&mut module(), &building).is_err());
        assert!(write_module(&module(), &mut building).is_err());
        assert_eq!(building, before);
    }
    #[test]
    fn registered_server_modules_keep_building_order() {
        let registry = BuildingRegistry::minecolonies();
        let building = registry.get("minecolonies:baker").unwrap();
        let producers = server_producers(&registry, &building.id).unwrap();
        let expected: Vec<_> = building.modules.iter().filter(|key| registry.modules[*key].kind != "null").collect();
        assert_eq!(producers.iter().map(|p| &p.key).collect::<Vec<_>>(), expected);
    }
}
