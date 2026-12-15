//! Registration-only first stage of the mcfriend port.
mod borya;
mod client_face;
mod client_skills;
mod client_wheel;
mod combat;
mod commands;
mod entities;
mod events;
mod home;
mod home_guess;
mod home_zones;
mod item_behavior;
mod items;
mod meter;
mod mine;
mod movement;
mod nodes;
mod packets;
mod skills;
mod sounds;
mod state;
mod talk;
mod tasks;
mod wood;

use mod_api::{Hooks, ItemsEvent, Registrar, RegistrationContext};

#[derive(Default)]
struct McFriend;

#[mod_api::horizon_mod]
impl Hooks for McFriend {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        entities::register(registrar);
        borya::register(registrar);
        combat::register();
        events::register();
        items::register_tab(registrar);
        item_behavior::register(registrar);
        commands::register();
        talk::register(registrar);
        skills::register(registrar);
        client_wheel::register_client(registrar).expect("mcfriend wheel registration");
        client_skills::register_client(registrar).expect("mcfriend skills screen registration");
        client_face::register_client(registrar).expect("mcfriend face registration");
        packets::register(registrar).expect("mcfriend payload registration");
        sounds::prepare();
        println!("mcfriend: loaded");
    }

    fn items(&self, _: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        items::register(event);
    }

    fn living_incoming_damage(
        &self,
        level: &mut dyn mod_api::LevelRandomHost,
        event: &mut mod_api::LivingIncomingDamageEvent<'_>,
    ) -> mod_api::Flow {
        borya::incoming_damage(level, event);
        mod_api::Flow::Continue
    }

    fn level_tick_post(&self, host: mod_api::HostSide, event: &mut mod_api::LevelTickPostEvent) {
        if let mod_api::HostSide::Server(host) = host {
            events::level_tick(host, event.level);
        }
    }

    fn player_destroyed_block(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::PlayerDestroyedBlockEvent,
    ) {
        events::player_destroyed(host, event);
    }

    fn entity_tick_post(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::EntityTickPostEvent<'_>,
    ) {
        events::entity_tick(host, event);
    }

    fn entity_place(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::EntityPlaceEvent,
    ) -> mod_api::Flow {
        events::queue_placement(host, event);
        mod_api::Flow::Continue
    }
}
