//! Declarative spawn placement and biome spawn registration.
pub use mod_api::{BiomeModifier, BiomeModifierError, BiomeModifierOperation, BiomeModifierSpawner, SpawnPlacementError, SpawnPlacementRule};

/// `RegisterSpawnPlacementsEvent`: register for a type owned by this consumer.
pub fn register_placement(
    registrar: &mut dyn mod_api::Registrar, id: &str, rule: SpawnPlacementRule,
) -> Result<(), SpawnPlacementError> {
    registrar.declare_spawn_placement(id, rule)
}

/// Fabric-style biome spawn addition using SDK biome ids or tags.
pub fn add_spawn(
    registrar: &mut dyn mod_api::Registrar,
    id: &str,
    biomes: Vec<String>,
    spawners: Vec<BiomeModifierSpawner>,
) -> Result<(), BiomeModifierError> {
    registrar.declare_biome_modifier(id, BiomeModifier {
        biomes,
        operation: BiomeModifierOperation::AddSpawns { spawners },
    })
}
