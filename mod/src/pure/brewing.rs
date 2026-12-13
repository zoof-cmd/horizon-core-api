//! Brewing recipes contributed to Horizon's data-pack overlay.
use super::worldgen::ResourceKey;
use std::collections::HashSet;

enum Id {}

/// A fresh registry is built for every server data load.
#[derive(Default)]
pub struct BrewingRecipeRegistry {
    ids: HashSet<String>,
    files: Vec<(String, Vec<u8>)>,
}

impl BrewingRecipeRegistry {
    /// Add a potion-to-potion mix for normal, splash and lingering bottles.
    /// `id` is a namespaced, single-segment name (not a full recipe path).
    /// Matching and conflicts are governed by the engine's sorted recipe IDs.
    pub fn add_mix(&mut self, id: &str, input: &str, reagent: &str, output: &str) -> Result<(), &'static str> {
        let key = ResourceKey::<Id>::new(id)?;
        let (namespace, name) = key.location().split_once(':').unwrap();
        if name.contains('/') { return Err("brewing recipe name must be one segment"); }
        ResourceKey::<Id>::new(input)?;
        ResourceKey::<Id>::new(reagent.strip_prefix('#').unwrap_or(reagent))?;
        ResourceKey::<Id>::new(output)?;
        if !self.ids.insert(id.to_owned()) { return Err("duplicate brewing recipe id"); }
        for (suffix, bottle) in [
            ("potion", "minecraft:potion"),
            ("splash", "minecraft:splash_potion"),
            ("lingering", "minecraft:lingering_potion"),
        ] {
            let recipe = serde_json::json!({
                "type": "minecraft:brewing",
                "input": { "item": bottle, "potion_contents": { "potions": input } },
                "reagent": { "item": reagent },
                "output": { "id": bottle, "count": 1,
                    "components": { "minecraft:potion_contents": { "potion": output } } }
            });
            self.files.push((format!("recipe/{namespace}:brewing/{name}_{suffix}"),
                serde_json::to_vec(&recipe).expect("JSON value serializes")));
        }
        Ok(())
    }

    pub fn into_files(self) -> Vec<(String, Vec<u8>)> { self.files }
}
