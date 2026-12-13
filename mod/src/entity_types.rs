//! Registration of the SDK's general (non-living) entity type.
pub use crate::pure::entity_type::EntityTypeBuilder;
pub use mod_api::{GeneralEntityCategory, GeneralEntityRegistrationError, GeneralSavePolicy};

pub struct EntityType;
impl EntityType {
    /// General SDK types currently have the `Misc` category only.
    pub fn builder() -> EntityTypeBuilder { EntityTypeBuilder::default() }
}
impl EntityTypeBuilder {
    /// Register through the declaring mod's registrar.
    pub fn build(
        &self, registrar: &mut dyn mod_api::Registrar, id: &str,
    ) -> Result<(), GeneralEntityRegistrationError> {
        registrar.declare_general_entity(
            id, GeneralEntityCategory::Misc, self.width, self.height,
            GeneralSavePolicy::Save, self.summonable, 5, 3, 1, &[],
        )
    }
}
