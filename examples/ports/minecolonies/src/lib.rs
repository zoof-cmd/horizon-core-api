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
mod commands;

#[derive(Default)]
struct MineColonies {
    block_entity_validity: std::sync::Mutex<Option<block_entities::AdditionalValidity>>,
    claims: std::sync::Arc<std::sync::Mutex<Vec<colony_creation::ClaimRequest>>>,
}

#[mod_api::horizon_mod]
impl mod_api::Hooks for MineColonies {
    fn register_commands(&self, _: &mut dyn mod_api::ServerHost, event: &mut mod_api::RegisterCommandsEvent<'_>) {
        commands::register(event);
    }
    fn run_mod_command(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
        commands::run(host, event)
    }
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        let validity = block_entities::register(r);
        let controller = r.register_ticket_controller("colony_claim", false);
        colony_creation::register(r, validity.colonybuilding, controller, self.claims.clone());
        *self.block_entity_validity.lock().unwrap() = Some(validity);
    }
    fn level_tick_post(&self, host: mod_api::HostSide, event: &mut mod_api::LevelTickPostEvent) {
        if let mod_api::HostSide::Server(host) = host {
            colony_creation::tick(host, event.level, &self.claims);
        }
    }
    fn level_unload(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::LevelUnloadEvent<'_>) {
        colony_creation::unload(host, event.dimension, &self.claims);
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
