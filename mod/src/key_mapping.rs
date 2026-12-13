//! Owner-bound client key mappings, backed by Horizon's Controls registry.
use mod_api::{ClientHost, KeyRegistration, Registrar};

/// A reference to one mapping registered by the consuming mod.
#[derive(Clone, Debug)]
pub struct KeyMapping {
    key: crate::pure::key_identity::KeyIdentity,
}

impl KeyMapping {
    /// Register during the consuming mod's `Hooks::register`. `owner` must be its mod id.
    pub fn register(registrar: &mut dyn Registrar, owner: &str, mapping: KeyRegistration) -> Self {
        let key = Self { key: crate::pure::key_identity::KeyIdentity::new(owner, &mapping.id) };
        registrar.register_key_mapping(mapping);
        key
    }

    /// Whether the configured key is currently held in its active context.
    pub fn is_pressed(&self, host: &dyn ClientHost) -> bool {
        self.is_down(host)
    }

    /// NeoForge spelling of `is_pressed`.
    pub fn is_down(&self, host: &dyn ClientHost) -> bool {
        host.is_down(&self.key.owner, &self.key.id)
    }

    /// Consume exactly one queued press, if any.
    pub fn was_pressed(&self, host: &mut dyn ClientHost) -> bool {
        host.consume_click(&self.key.owner, &self.key.id)
    }

    /// NeoForge spelling of `was_pressed`.
    pub fn consume_click(&self, host: &mut dyn ClientHost) -> bool {
        self.was_pressed(host)
    }
}
