//! Villager profession registration with the consumer's load-scoped SDK registrar.
pub use mod_api::{
    PoiKey, PoiTypeExtensions, ProfessionDefinition, ProfessionKey, ProfessionRegistrationError,
    ProfessionWorkstation, TradeSetKey, VillagerProfessions,
};

pub struct VillagerProfession;
impl VillagerProfession {
    /// Call only from the consumer's own `register_villager_professions` hook.
    pub fn register(registrar: &mut dyn VillagerProfessions, definition: ProfessionDefinition) {
        registrar.register(definition);
    }
}

pub struct PointOfInterestHelper;
impl PointOfInterestHelper {
    /// Construct the workstation entry that belongs in a profession declaration.
    /// An empty property list selects every state of the block.
    pub fn register(poi: PoiKey, block: mod_api::Identifier, properties: Vec<(String, String)>) -> ProfessionWorkstation {
        ProfessionWorkstation { poi, block, properties }
    }
}

/// NeoForge-shaped POI identity; a key by itself does not register a POI.
pub type PoiType = PoiKey;
