//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use minecolonies_colony;
pub use minecolonies_data;
pub use minecolonies_quests;
pub use minecolonies_research;

mod registry;
mod block_entities;
mod colony_creation;
mod colony_manager;

#[derive(Default)]
struct MineColonies {
    block_entity_validity: std::sync::Mutex<Option<block_entities::AdditionalValidity>>,
}

#[mod_api::horizon_mod]
impl mod_api::Hooks for MineColonies {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        let validity = block_entities::register(r);
        colony_creation::register(r, validity.colonybuilding);
        *self.block_entity_validity.lock().unwrap() = Some(validity);
    }
    fn block_entity_type_add_blocks(
        &self,
        _: &mod_api::RegistrationContext,
        event: &mut mod_api::BlockEntityTypeAddBlocksEvent<'_>,
    ) {
        if let Some(validity) = self.block_entity_validity.lock().unwrap().as_ref() {
            event.modify(validity.colonybuilding, &validity.specialized);
        }
    }
    fn blocks(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::BlocksEvent<'_>) {
        registry::blocks(event);
    }
    fn items(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::ItemsEvent<'_>) {
        registry::items(event);
    }
}
