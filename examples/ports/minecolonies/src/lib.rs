//! Horizon port entry point. Content is added group by group; see
//! `docs/port-trial-minecolonies.md`.

pub use minecolonies_colony;
pub use minecolonies_data;
pub use minecolonies_quests;
pub use minecolonies_research;

mod registry;
mod raider_stats;
#[cfg(test)]
mod raider_entity_declarations;
mod raider_equipment;
mod raid_nbt;
mod raid_spawn;
mod raid_location;
mod raid_location_live;
mod items;
mod blocks;
mod block_entities;
mod rack;
mod research_data;
mod research_nbt;
mod research_runtime;
mod research_messages;
mod research_payment;
mod research_view;
pub mod research_effects;
mod quest_nbt;
mod quest_delivery;
mod quest_dialogue;
mod quest_rewards;
mod quest_snbt;
mod quest_runtime;
mod build_tool_orders;
mod build_tool_creative;
mod work_order_messages;
mod work_order_nbt;
mod hut_lifecycle;
mod hut_removal;
mod construction_tape;
mod build_request;
mod build_window;
mod build_tool_placement;
mod colony_creation;
mod building_claims;
mod building_claim_journal;
mod building_modules;
mod colony_manager;
mod colony_subscribers;
mod request_nbt;
mod commands;
mod citizens;
mod citizen;
mod permissions;
mod townhall_messages;
mod townhall_manage;
pub mod colony_view;

#[derive(Default)]
struct MineColonies {
    block_entity_validity: std::sync::Mutex<Option<block_entities::AdditionalValidity>>,
    claims: std::sync::Arc<std::sync::Mutex<Vec<colony_creation::ClaimRequest>>>,
    citizen_timers: std::sync::Mutex<std::collections::HashMap<(mod_api::LevelRef, i32), citizens::CitizenTimers>>,
    citizen_ai: std::sync::Mutex<std::collections::HashMap<(String, u32), citizen::ai_runtime::CitizenAi>>,
    racks: rack::RackQueue,
}

#[mod_api::horizon_mod]
impl mod_api::Hooks for MineColonies {
    fn add_server_reload_listeners(&self, _: &dyn mod_api::Host, event: &mut mod_api::AddServerReloadListenersEvent<'_>) {
        research_data::register(event);
    }
    fn server_stopped(&self, _: &mut dyn mod_api::ServerHost, _: &mut mod_api::ServerStoppedEvent) {
        colony_subscribers::clear();
        research_data::clear();
        quest_dialogue::clear_sessions();
        if let Ok(mut ai) = self.citizen_ai.lock() { ai.clear(); }
    }
    fn player_logged_out(&self, _: &mut dyn mod_api::ServerHost, event: &mut mod_api::PlayerLoggedOutEvent<'_>) {
        colony_subscribers::logout(event.player);
        quest_dialogue::player_left(event.player);
    }
    fn arrow_loose(&self, host: &mut dyn mod_api::ServerHost, _: &mut mod_api::ArrowLooseEvent<'_>) -> mod_api::Flow {
        permissions::shoot_arrow(host)
    }
    fn entity_interact_specific(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::EntityInteractSpecificEvent<'_>) -> mod_api::Flow {
        permissions::interact_entity(host, event.entity)
    }
    fn entity_interact(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::EntityInteractEvent<'_>) -> Option<mod_api::InteractionResult> {
        let mod_api::HostSide::Server(host) = host else { return None };
        if permissions::interact_entity(host, event.entity) == mod_api::Flow::Cancel {
            Some(mod_api::InteractionResult::Consume)
        } else if event.hand == mod_api::Hand::Main
            && u32::try_from(event.entity).ok().is_some_and(|id|
                host.players().acting_player().is_some_and(|player| quest_dialogue::open(host, player, id))) {
            Some(mod_api::InteractionResult::Consume)
        } else {
            None
        }
    }
    fn attack_entity(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::AttackEntityEvent<'_>) -> mod_api::Flow {
        permissions::attack(host, event)
    }
    fn fill_bucket(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::FillBucketEvent<'_>) -> mod_api::Flow {
        permissions::fill_bucket(host, event)
    }
    fn break_block(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::BreakBlockEvent<'_>) -> mod_api::Flow {
        permissions::break_block(host, event)
    }
    fn player_break_speed(&self, host: mod_api::HostSide<'_>, event: &mut mod_api::PlayerBreakSpeedEvent) -> mod_api::Flow {
        blocks::hut_break_speed(host, event)
    }
    fn player_destroyed_block(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::PlayerDestroyedBlockEvent) {
        hut_removal::destroyed(host, event);
        quest_runtime::block_destroyed(host, event);
    }
    fn mob_died(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::MobDiedEvent<'_>) {
        quest_runtime::mob_died(host, event);
    }
    fn entity_join_level(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::EntityJoinLevelEvent<'_>) -> mod_api::Flow {
        citizens::entity_join(host, event);
        raider_equipment::entity_join(host, event);
        mod_api::Flow::Continue
    }
    fn entity_tick_listened(&self, _: &mut dyn mod_api::ServerHost, event: &mut mod_api::EntityTickListenedEvent) {
        event.listened = true;
    }
    fn entity_tick_post(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::EntityTickPostEvent<'_>) {
        citizens::tick_ai(host, event, &self.citizen_ai);
    }
    fn entity_leave_level(&self, _: &mut dyn mod_api::ServerHost, event: &mut mod_api::EntityLeaveLevelEvent<'_>) {
        if event.kind == "minecolonies:citizen" {
            if let Ok(mut ai) = self.citizen_ai.lock() { ai.remove(&(event.dimension.to_owned(), event.entity)); }
        }
    }
    fn living_entity_use_item_finish(&self, mut host: mod_api::HostSide<'_>, event: &mut mod_api::LivingEntityUseItemFinishEvent<'_>) {
        items::bread::finish(host.reborrow(), event);
        items::scrolls::finish(host, event);
    }
    fn item_tooltip(&self, host: &dyn mod_api::ClientHost, event: &mut mod_api::ItemTooltipEvent<'_>) {
        items::adventure_token::item_tooltip(host, event);
    }
    fn entity_place(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::EntityPlaceEvent) -> mod_api::Flow {
        permissions::place(host, event)
    }
    fn right_click_block(&self, host: mod_api::HostSide, event: &mut mod_api::RightClickBlockEvent<'_>) -> mod_api::Flow {
        match host {
            mod_api::HostSide::Client(host) => {
                if blocks::reject_hut_offhand(host, event) {
                    *event.cancellation_result = mod_api::InteractionResult::Fail;
                    mod_api::Flow::Cancel
                } else if townhall_manage::click(host, event) || build_window::click(host, event) {
                    *event.cancellation_result = mod_api::InteractionResult::Success;
                    mod_api::Flow::Cancel
                } else { mod_api::Flow::Continue }
            }
            mod_api::HostSide::Server(host) => permissions::click(mod_api::HostSide::Server(host), event),
        }
    }
    fn client_tick_pre(&self, host: &mut dyn mod_api::ClientHost, _: &mut mod_api::ClientTickPreEvent) {
        townhall_manage::tick(host);
        build_window::tick(host);
        quest_dialogue::tick(host);
    }
    fn register_commands(&self, _: &mut dyn mod_api::ServerHost, event: &mut mod_api::RegisterCommandsEvent<'_>) {
        commands::register(event);
    }
    fn run_mod_command(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
        commands::run(host, event)
    }
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        items::register(r);
        blocks::register(r);
        research_messages::register(r);
        research_view::register(r);
        quest_runtime::register(r);
        quest_dialogue::register(r);
        build_request::register(r);
        build_window::register(r);
        hut_lifecycle::register(r);
        work_order_messages::register(r);
        structurize::build_tool::register_building_handler(build_tool_placement::place)
            .expect("unique MineColonies building handler");
        let validity = block_entities::register(r);
        self.racks.register(r);
        let controller = r.register_ticket_controller("colony_claim", false);
        building_claims::register(controller);
        colony_creation::register(r, validity.colonybuilding, controller, self.claims.clone());
        townhall_messages::register(r);
        townhall_manage::register(r);
        colony_view::register(r);
        citizen::view::register(r);
        citizen::work_messages::register(r);
        *self.block_entity_validity.lock().unwrap() = Some(validity);
    }
    fn level_tick_pre(&self, host: mod_api::HostSide, event: &mut mod_api::LevelTickPreEvent) {
        if let mod_api::HostSide::Server(host) = host {
            if let Some(id) = event.level.dimension().id(host) {
                self.racks.pre(&id);
            }
        }
    }
    fn level_tick_post(&self, host: mod_api::HostSide, event: &mut mod_api::LevelTickPostEvent) {
        if let mod_api::HostSide::Server(host) = host {
            self.racks.post(host, event.level);
            colony_creation::tick(host, event.level, &self.claims);
            building_claims::tick(host, event.level);
            if let Err(error) = colony_subscribers::tick(host, event.level) {
                eprintln!("minecolonies: subscriber tracking deferred: {error}");
            }
            citizens::tick(host, event.level, &self.citizen_timers);
            research_runtime::tick(host, event.level);
            quest_runtime::tick(host, event.level);
            if event.level.game_time(host).is_some_and(|time| time % 20 == 0) {
                if let Err(error) = quest_rewards::deliver_items(host, event.level) {
                    eprintln!("minecolonies: quest item rewards deferred: {error}");
                }
            }
            colony_view::tick(host, event.level);
        }
    }
    fn client_level_unload(&self, _: &mut dyn mod_api::ClientHost, _: &mut mod_api::ClientLevelUnloadEvent<'_>) {
        research_view::clear();
        quest_dialogue::clear();
        colony_view::clear();
        townhall_manage::clear();
        build_window::clear();
    }
    fn level_unload(&self, host: &mut dyn mod_api::ServerHost, event: &mut mod_api::LevelUnloadEvent<'_>) {
        colony_subscribers::unload(event.dimension);
        self.racks.unload(event.dimension);
        colony_creation::unload(host, event.dimension, &self.claims);
        building_claims::unload(host, event.dimension);
        self.citizen_timers.lock().unwrap().retain(|(level, _), _| {
            level.dimension().id(host).as_deref() != Some(event.dimension)
        });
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
