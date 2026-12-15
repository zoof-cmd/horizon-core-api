//! Recipe token persistence from Java AbstractCraftingBuildingModule.
use mod_api::{Compound, Tag};
use minecolonies_colony::buildings::ModuleDef;
use super::{ModuleBinding, PersistentBuildingModule};

pub(super) struct CraftingModule {
    binding: ModuleBinding,
    legacy_id: &'static str,
    recipes: Vec<Compound>,
    disabled: Vec<Compound>,
}

fn legacy_id(kind: &str) -> Option<&'static str> {
    match kind {
        "SimpleCraftingModule" => Some("crafting"),
        k if k.ends_with(".SmeltingModule") => Some("smelting"),
        k if k.ends_with(".BrewingModule") => Some("brewing"),
        k if k.ends_with(".DOCraftingModule") || k.ends_with(".OreBreakingModule") => Some("custom"),
        "BuildingCrusher.CraftingModule" | "BuildingNetherWorker.CraftingModule"
        | "BuildingEnchanter.CraftingModule" | "BuildingConcreteMixer.CraftingModule"
        | "BuildingSifter.CraftingModule" | "BuildingLumberjack.CraftingModule" => Some("custom"),
        k if k.ends_with(".CraftingModule") => Some("crafting"),
        _ => None,
    }
}

impl CraftingModule {
    pub(super) fn new(producer: &ModuleDef, building: [i32; 3]) -> Option<Self> {
        Some(Self {
            binding: ModuleBinding { building, producer_key: producer.key.clone(), dirty: false },
            legacy_id: legacy_id(&producer.kind)?,
            recipes: Vec::new(),
            disabled: Vec::new(),
        })
    }
}

fn read_tokens(source: &Compound, key: &str) -> Result<Vec<Compound>, String> {
    let entries = match source.get(&key.into()) {
        None => return Ok(Vec::new()),
        Some(Tag::List(entries)) => entries,
        _ => return Err(format!("invalid {key}")),
    };
    let mut tokens = Vec::new();
    let mut ids = Vec::new();
    for entry in entries {
        let Tag::Compound(token) = entry else { return Err(format!("invalid {key} token")) };
        let id = crate::request_nbt::read_token(token).ok_or_else(|| format!("unsupported {key} token"))?;
        if !ids.contains(&id) {
            ids.push(id);
            tokens.push(token.clone());
        }
    }
    Ok(tokens)
}

impl PersistentBuildingModule for CraftingModule {
    fn binding(&self) -> &ModuleBinding { &self.binding }

    fn read(&mut self, source: &Compound) -> Result<(), String> {
        let source = match source.get(&self.legacy_id.into()) {
            None => source,
            Some(Tag::Compound(nested)) => nested,
            Some(_) => return Err("invalid legacy crafting module".into()),
        };
        let recipes = read_tokens(source, "recipes")?;
        let disabled = read_tokens(source, "disabledrecipes")?;
        self.recipes = recipes;
        self.disabled = disabled;
        // TODO(Port): registerUse with the colony recipe manager on load.
        Ok(())
    }

    fn write(&self, target: &mut Compound) -> Result<(), String> {
        let recipes = Tag::List(self.recipes.iter().cloned().map(Tag::Compound).collect());
        let disabled = Tag::List(self.disabled.iter().cloned().map(Tag::Compound).collect());
        // Older nested module data takes precedence on load. Keep its unknown
        // fields but synchronize the lists so a later reload sees the update.
        if let Some(existing) = target.get_mut(&self.legacy_id.into()) {
            let Tag::Compound(nested) = existing else { return Err("invalid legacy crafting module".into()) };
            nested.insert("recipes".into(), recipes.clone());
            nested.insert("disabledrecipes".into(), disabled.clone());
        }
        target.insert("recipes".into(), recipes);
        target.insert("disabledrecipes".into(), disabled);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building_modules::{read_module, write_module};
    use minecolonies_colony::buildings::BuildingRegistry;

    fn token(id: i64) -> Compound {
        [("NType".into(), Tag::Short(0)), ("Data".into(), Tag::Compound([
            ("Id_MSB".into(), Tag::Long(id)), ("Id_LSB".into(), Tag::Long(4)),
        ].into()))].into()
    }

    #[test]
    fn legacy_crafting_deduplicates_tokens_and_preserves_disabled_recipes() {
        let registry = BuildingRegistry::minecolonies();
        let producer = &registry.modules["baker_craft"];
        let mut module = CraftingModule::new(producer, [1, 2, 3]).unwrap();
        let mut building: Compound = [("crafting".into(), Tag::Compound([
            ("recipes".into(), Tag::List(vec![Tag::Compound(token(1)), Tag::Compound(token(1))])),
            ("disabledrecipes".into(), Tag::List(vec![Tag::Compound(token(2))])),
        ].into()))].into();
        read_module(&mut module, &building).unwrap();
        assert_eq!(module.recipes.len(), 1);
        assert_eq!(module.disabled.len(), 1);
        write_module(&module, &mut building).unwrap();
        let mut restored = CraftingModule::new(producer, [1, 2, 3]).unwrap();
        read_module(&mut restored, &building).unwrap();
        assert_eq!(restored.recipes, module.recipes);
        assert_eq!(restored.disabled, module.disabled);
    }

    #[test]
    fn crafting_producer_policy_matches_java_legacy_ids() {
        assert_eq!(legacy_id("BuildingBaker.SmeltingModule"), Some("smelting"));
        assert_eq!(legacy_id("BuildingCrusher.CraftingModule"), Some("custom"));
        assert_eq!(legacy_id("BuildingAlchemist.BrewingModule"), Some("brewing"));
        assert_eq!(legacy_id("SimpleCraftingModule"), Some("crafting"));
    }

    #[test]
    fn saving_nested_legacy_data_does_not_restore_stale_recipes() {
        let producer = &BuildingRegistry::minecolonies().modules["baker_craft"];
        let mut module = CraftingModule::new(producer, [1, 2, 3]).unwrap();
        let mut target: Compound = [("crafting".into(), Tag::Compound([
            ("recipes".into(), Tag::List(vec![Tag::Compound(token(1))])),
            ("foreign".into(), Tag::Int(8)),
        ].into()))].into();
        module.read(&target).unwrap();
        module.recipes.push(token(2));
        module.write(&mut target).unwrap();
        let mut loaded = CraftingModule::new(producer, [1, 2, 3]).unwrap();
        loaded.read(&target).unwrap();
        assert_eq!(loaded.recipes.len(), 2);
        let Tag::Compound(nested) = target.get(&"crafting".into()).unwrap() else { panic!() };
        assert_eq!(nested.get(&"foreign".into()), Some(&Tag::Int(8)));
    }
}
