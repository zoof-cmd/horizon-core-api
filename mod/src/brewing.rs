//! Java-shaped brewing registration through Horizon's recipe data overlay.
pub use crate::pure::brewing::BrewingRecipeRegistry;
use crate::pure::event::Event;
use std::sync::Arc;

pub type Build = dyn Fn(&mut BrewingRecipeRegistry) + Send + Sync;
pub static BUILD: Event<Build> = Event::new();
impl Event<Build> {
    pub fn register(&self, listener: impl Fn(&mut BrewingRecipeRegistry) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}

pub(crate) fn contribute(files: &mut Vec<(String, Vec<u8>)>) {
    let mut registry = BrewingRecipeRegistry::default();
    for listener in BUILD.listeners() { listener(&mut registry); }
    crate::forge::NeoForge::EVENT_BUS.post::<crate::forge::event::RegisterBrewingRecipesEvent>(&mut registry);
    files.extend(registry.into_files());
}
