//! Recipe registration and lookup through Horizon's recipe API.
pub use mod_api::{CraftingGrid, CraftingRecipeCodec, CraftingRecipeKind, RecipeSerializer};
pub use mod_api::CraftingRecipeKind as CustomRecipe;
pub use crate::pure::recipe_type::RecipeType;

impl RecipeType {
    /// Declare a read-only SDK recipe type in the consumer's register hook.
    pub fn register(&self, registrar: &mut dyn mod_api::Registrar) {
        registrar.register_recipe_type(self.id());
    }
}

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

/// Engine matching without consuming the input; custom read-only types refuse matching.
pub fn get_recipe_for(
    host: &dyn mod_api::Host,
    level: mod_api::LevelRef,
    recipe_type: &mod_api::Identifier,
    input: &mod_api::RecipeInput,
) -> Result<Option<mod_api::RecipeMatch>, mod_api::RecipeLookupError> {
    level.recipe_for(host, recipe_type, input)
}

/// Java-shaped access to the engine's matchable recipe types.
pub struct RecipeManager;
impl RecipeManager {
    pub fn get_recipe_for(
        host: &dyn mod_api::Host,
        level: mod_api::LevelRef,
        recipe_type: &mod_api::Identifier,
        input: &mod_api::RecipeInput,
    ) -> Result<Option<mod_api::RecipeMatch>, mod_api::RecipeLookupError> {
        get_recipe_for(host, level, recipe_type, input)
    }
}
