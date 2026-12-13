//! Client setup helpers. A registration event is tied to the consuming mod's registrar.
pub use crate::key_mapping::KeyMapping;
pub use crate::world_render::RenderLevelStageEventBus as RenderLevelStageEvent;
pub use crate::particles::RegisterParticleProviders as RegisterParticleProvidersEvent;
#[allow(non_snake_case)]
pub mod RegisterColorHandlersEvent {
    pub use crate::colors::RegisterBlockTintSources as BlockTintSources;
}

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

/// Explicit registration context for content-owned, blockless menu layouts.
pub struct RegisterMenuScreensEvent<'a> {
    registrar: &'a mut dyn mod_api::Registrar,
}
impl<'a> RegisterMenuScreensEvent<'a> {
    pub fn new(registrar: &'a mut dyn mod_api::Registrar) -> Self { Self { registrar } }
    pub fn register(&mut self, menu: &str, factory: impl Fn(&dyn mod_api::ClientHost, &mut mod_api::MenuScreenEvent<'_>) -> Option<mod_api::Screen> + Send + Sync + 'static) {
        crate::menu_screens::register(self.registrar, menu, factory);
    }
}
