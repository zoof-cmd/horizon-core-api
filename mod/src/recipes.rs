//! Recipe registration and lookup through Horizon's recipe API.
pub use mod_api::{CraftingGrid, CraftingRecipeCodec, CraftingRecipeKind, RecipeSerializer};

/// Register a crafting serializer in the consumer's own registration phase.
pub fn register_crafting<K: CraftingRecipeKind>(registrar: &mut dyn mod_api::Registrar, id: &str, kind: K) {
    registrar.register_crafting_recipe_serializer(id, kind);
}

/// Register a custom read-only recipe type and its serializer.
pub fn register_type<S: RecipeSerializer>(
    registrar: &mut dyn mod_api::Registrar, recipe_type: &str, serializer_id: &str, serializer: S,
) {
    registrar.register_recipe_type(recipe_type);
    registrar.register_read_only_recipe_serializer(serializer_id, recipe_type, serializer);
}

/// Return the currently published recipes of a type, including custom machine recipes.
pub fn recipes_of_type(host: &dyn mod_api::Host, recipe_type: &str) -> std::sync::Arc<[mod_api::Recipe]> {
    host.recipes_of_type(recipe_type)
}
