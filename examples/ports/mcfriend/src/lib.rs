//! Registration-only first stage of the mcfriend port.
mod borya;
mod entities;
mod items;
mod packets;
mod sounds;

use mod_api::{Hooks, ItemsEvent, Registrar, RegistrationContext};

#[derive(Default)]
struct McFriend;

#[mod_api::horizon_mod]
impl Hooks for McFriend {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        entities::register(registrar);
        borya::register(registrar);
        items::register_tab(registrar);
        packets::register(registrar).expect("mcfriend payload registration");
        sounds::prepare();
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
}
