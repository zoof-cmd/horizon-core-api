//! Building module persistence infrastructure. Concrete modules opt in separately.
use minecolonies_colony::buildings::{BuildingRegistry, ModuleDef};
use mod_api::{Compound, Tag};

mod warehouse;
mod warehouse_queue;
mod settings;
mod crafting;
mod furnace;
mod minimum_stock;
mod item_list;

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
    /// `IModuleWithExternalBlocks.onBlockPlacedInBuilding`, when supported.
    fn on_registered_block(&mut self, _block: &str, _position: [i32; 3]) -> bool { false }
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
        "SettingsModule" => settings::SettingsModule::new(building, &producer.key)
            .map(|module| Box::new(module) as Box<dyn PersistentBuildingModule>),
        "FurnaceUserModule" => Some(Box::new(furnace::FurnaceModule::new(
            building, &producer.key,
        ))),
        "MinimumStockModule" => Some(Box::new(minimum_stock::MinimumStock::new(
            building, &producer.key,
        ))),
        "ItemListModule" => item_list::ItemListModule::new(producer, building)
            .map(|module| Box::new(module) as Box<dyn PersistentBuildingModule>),
        _ if producer.crafting_job.is_some() || producer.kind == "SimpleCraftingModule" =>
            crafting::CraftingModule::new(producer, building)
                .map(|module| Box::new(module) as Box<dyn PersistentBuildingModule>),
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

/// Supported module instances for one building. Unknown producers remain in
/// the original NBT and can continue to be managed by other groups.
pub(crate) struct BuildingModules {
    modules: Vec<Box<dyn PersistentBuildingModule>>,
}

impl BuildingModules {
    pub(crate) fn new(kind: &str, position: [i32; 3]) -> Result<Self, String> {
        let registry = BuildingRegistry::minecolonies();
        let modules = server_producers(registry, kind)?.into_iter()
            .filter_map(|producer| produce_module(producer, position))
            .collect();
        Ok(Self { modules })
    }

    pub(crate) fn load(kind: &str, position: [i32; 3], building: &Compound) -> Result<Self, String> {
        let mut result = Self::new(kind, position)?;
        for module in &mut result.modules {
            read_module(module.as_mut(), building)?;
        }
        Ok(result)
    }

    /// Commit only once all module serialization succeeds.
    pub(crate) fn save(&self, building: &mut Compound) -> Result<(), String> {
        let mut next = building.clone();
        for module in &self.modules {
            write_module(module.as_ref(), &mut next)?;
        }
        *building = next;
        Ok(())
    }

    pub(crate) fn register_block(&mut self, block: &str, position: [i32; 3]) -> bool {
        self.modules.iter_mut().fold(false, |changed, module|
            module.on_registered_block(block, position) || changed)
    }
}

/// New hut records begin with the default NBT of supported server modules.
pub(crate) fn initialize(kind: &str, position: [i32; 3], building: &mut Compound) -> Result<(), String> {
    BuildingModules::new(kind, position)?.save(building)
}

/// The attachment stores buildings as NBT rather than long-lived objects.
/// Materialize supported modules on save, preserving unsupported records.
pub(crate) fn save_colony_modules(colony: &mut Compound) -> Result<(), String> {
    let Some(Tag::Compound(manager)) = colony.get_mut(&"buildingManager".into()) else { return Ok(()) };
    let Some(Tag::List(buildings)) = manager.get_mut(&"buildings".into()) else { return Ok(()) };
    let registry = BuildingRegistry::minecolonies();
    for entry in buildings {
        let Tag::Compound(building) = entry else { continue };
        let Some(Tag::String(kind)) = building.get(&"type".into()) else { continue };
        let kind = kind.to_string_lossy();
        let Some(definition) = registry.get(&kind) else { continue };
        if !definition.modules.iter().any(|key| registry.modules.get(key)
            .is_some_and(|producer| produce_module(producer, [0, 0, 0]).is_some())) {
            continue;
        }
        let Some(Tag::Compound(location)) = building.get(&"location".into()) else { continue };
        let [Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))] =
            ["x", "y", "z"].map(|key| location.get(&key.into())) else { continue };
        let position = [*x, *y, *z];
        BuildingModules::load(&kind, position, building)?.save(building)?;
    }
    Ok(())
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
    #[test]
    fn building_modules_load_legacy_and_save_without_losing_foreign_modules() {
        let mut building: Compound = [
            ("tagStorage".into(), Tag::Int(2)),
            ("building_modules".into(), Tag::Compound([
                ("worker".into(), Tag::Compound([("other".into(), Tag::Int(9))].into())),
            ].into())),
        ].into();
        let modules = BuildingModules::load("minecolonies:warehouse", [1, 2, 3], &building).unwrap();
        modules.save(&mut building).unwrap();
        let Tag::Compound(modules) = building.get(&"building_modules".into()).unwrap() else { panic!() };
        let Tag::Compound(warehouse) = modules.get(&"warehouse_options".into()).unwrap() else { panic!() };
        assert_eq!(warehouse.get(&"tagStorage".into()), Some(&Tag::Int(2)));
        assert!(modules.contains_key(&"worker".into()));
    }
    #[test]
    fn module_save_is_atomic_if_any_module_is_malformed() {
        let modules = BuildingModules::new("minecolonies:warehouse", [1, 2, 3]).unwrap();
        let mut building: Compound = [("building_modules".into(), Tag::Compound([
            ("warehouse_request_queue".into(), Tag::Int(1)),
        ].into()))].into();
        let before = building.clone();
        assert!(modules.save(&mut building).is_err());
        assert_eq!(building, before);
    }
}
