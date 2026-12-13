//! Register before client resource loading. Keys are `minecraft:special` model types.
pub use mod_api::{SpecialModelRenderer as BlockEntityWithoutLevelRenderer, SpecialModelPart};
use crate::pure::event::Event;
use std::sync::Arc;

pub trait IClientItemExtensions {
    fn get_custom_renderer(&self) -> Arc<dyn BlockEntityWithoutLevelRenderer>;
}

struct Registration {
    id: String,
    renderer: Arc<dyn BlockEntityWithoutLevelRenderer>,
}
static RENDERERS: Event<Registration> = Event::new();

pub struct BuiltinItemRendererRegistry;
impl BuiltinItemRendererRegistry {
    pub const INSTANCE: Self = Self;
    pub fn register(&self, model_type: impl Into<String>, renderer: Arc<dyn BlockEntityWithoutLevelRenderer>) {
        RENDERERS.register_arc(Arc::new(Registration { id: model_type.into(), renderer }));
    }
}

pub(crate) fn install(event: &mut mod_api::RegisterSpecialModelRendererEvent<'_>) {
    for entry in RENDERERS.listeners() {
        event.renderers.register(entry.id.clone(), entry.renderer.clone());
    }
}
