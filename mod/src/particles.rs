//! Simple particle options backed by an SDK key requested during mod registration.

/// Fabric-shaped constructor for an already requested and resolved particle key.
pub struct FabricParticleTypes;
impl FabricParticleTypes {
    /// Create options without payload. This does not insert a particle type in a registry.
    pub fn simple(key: mod_api::ParticleKey) -> mod_api::ParticleOptions {
        mod_api::ParticleOptions::simple(key)
    }
}
