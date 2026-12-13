//! Client setup helpers. A registration event is tied to the consuming mod's registrar.
pub use crate::key_mapping::KeyMapping;

/// NeoForge-shaped key registration context. Construct inside the consumer's `Hooks::register`.
pub struct RegisterKeyMappingsEvent<'a> {
    registrar: &'a mut dyn mod_api::Registrar,
    owner: &'a str,
}

impl<'a> RegisterKeyMappingsEvent<'a> {
    /// `owner` is the id of the mod whose registrar is passed.
    pub fn new(registrar: &'a mut dyn mod_api::Registrar, owner: &'a str) -> Self {
        Self { registrar, owner }
    }

    /// Register one mapping in the SDK and return its owner-bound handle.
    pub fn register(&mut self, mapping: mod_api::KeyRegistration) -> KeyMapping {
        KeyMapping::register(self.registrar, self.owner, mapping)
    }
}
