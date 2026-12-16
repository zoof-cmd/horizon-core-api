//! ItemListModule NBT, including the legacy list identifier compound.
use minecolonies_colony::buildings::ModuleDef;
use mod_api::{Compound, Tag};
use super::{ModuleBinding, PersistentBuildingModule};

pub(super) struct ItemListModule {
    binding: ModuleBinding,
    list_id: String,
    items: Vec<Compound>,
}

impl ItemListModule {
    pub(super) fn new(producer: &ModuleDef, building: [i32; 3]) -> Option<Self> {
        let items = producer.list_default.iter().map(|id| [
            ("id".into(), Tag::String(id.as_str().into())),
            ("Count".into(), Tag::Byte(1)),
        ].into()).collect();
        Some(Self {
            binding: ModuleBinding { building, producer_key: producer.key.clone(), dirty: false },
            list_id: producer.list_id.clone()?,
            items,
        })
    }
}

impl PersistentBuildingModule for ItemListModule {
    fn binding(&self) -> &ModuleBinding { &self.binding }

    fn read(&mut self, source: &Compound) -> Result<(), String> {
        let source = match source.get(&self.list_id.as_str().into()) {
            Some(Tag::Compound(nested)) => nested,
            Some(_) => return Err("invalid legacy item list".into()),
            None => source,
        };
        let items = match source.get(&"itemList".into()) {
            None => Vec::new(),
            Some(Tag::List(items)) => items.iter().map(|item| match item {
                Tag::Compound(item) => Ok(item.clone()),
                _ => Err("invalid item list entry".to_owned()),
            }).collect::<Result<Vec<_>, _>>()?,
            _ => return Err("invalid item list".into()),
        };
        self.items = items;
        Ok(())
    }

    fn write(&self, target: &mut Compound) -> Result<(), String> {
        let list = Tag::List(self.items.iter().cloned().map(Tag::Compound).collect());
        // Legacy compounds take precedence on read; keep their extensions and
        // update the list there too, so the next load cannot restore old data.
        if let Some(value) = target.get_mut(&self.list_id.as_str().into()) {
            let Tag::Compound(nested) = value else { return Err("invalid legacy item list".into()) };
            nested.insert("itemList".into(), list.clone());
        }
        target.insert("itemList".into(), list);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_colony::buildings::BuildingRegistry;
    use crate::building_modules::{read_module, write_module};

    #[test]
    fn fuel_defaults_match_java_and_stacks_keep_extra_nbt() {
        let registry = BuildingRegistry::minecolonies();
        let producer = &registry.modules["itemlist_fuel"];
        let module = ItemListModule::new(producer, [0, 0, 0]).unwrap();
        assert_eq!(module.items.len(), 2);
        assert_eq!(module.items[0].get(&"id".into()), Some(&Tag::String("minecraft:coal".into())));
        let mut building: Compound = [("fuel".into(), Tag::Compound([
            ("itemList".into(), Tag::List(vec![Tag::Compound([
                ("id".into(), Tag::String("minecraft:stick".into())),
                ("Count".into(), Tag::Byte(1)),
                ("tag".into(), Tag::Compound([("extra".into(), Tag::Int(3))].into())),
            ].into())])),
        ].into()))].into();
        let mut loaded = ItemListModule::new(producer, [0, 0, 0]).unwrap();
        read_module(&mut loaded, &building).unwrap();
        let original = loaded.items.clone();
        write_module(&loaded, &mut building).unwrap();
        let mut restored = ItemListModule::new(producer, [0, 0, 0]).unwrap();
        read_module(&mut restored, &building).unwrap();
        assert_eq!(restored.items, original);
    }

    #[test]
    fn nested_legacy_list_is_updated_without_losing_other_fields() {
        let producer = &BuildingRegistry::minecolonies().modules["itemlist_fuel"];
        let mut module = ItemListModule::new(producer, [0, 0, 0]).unwrap();
        let mut saved: Compound = [("fuel".into(), Tag::Compound([
            ("itemList".into(), Tag::List(vec![])), ("extra".into(), Tag::Int(7)),
        ].into()))].into();
        module.read(&saved).unwrap();
        module.items.push([("id".into(), Tag::String("minecraft:coal".into()))].into());
        module.write(&mut saved).unwrap();
        let mut restored = ItemListModule::new(producer, [0, 0, 0]).unwrap();
        restored.read(&saved).unwrap();
        assert_eq!(restored.items, module.items);
        let Tag::Compound(nested) = saved.get(&"fuel".into()).unwrap() else { panic!() };
        assert_eq!(nested.get(&"extra".into()), Some(&Tag::Int(7)));
    }
}
