//! Identity of a recipe type; admission is performed by the SDK registrar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeType(String);
impl RecipeType {
    pub fn new(id: impl Into<String>) -> Self { Self(id.into()) }
    pub fn id(&self) -> &str { &self.0 }
}
