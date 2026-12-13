//! Selected item behavior from the upstream pearl classes.
use horizon_core_api::items::Item;
use horizon_core_api::world::{LivingEntity, MobEffectInstance};
use mod_api::{InventoryTickEvent, ServerHost};

pub struct AquaticPearlItem;

impl Item for AquaticPearlItem {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if !event.selected { return; }
        let Some(player) = host.players().acting_player() else { return };
        let Some(living) = host.living(player.entity()) else { return };
        let Some(effect) = host.effect_key("minecraft:water_breathing") else { return };
        LivingEntity::new(host, living)
            .add_effect(&MobEffectInstance::new(effect, 260, 0, false, true, true));
    }
}

pub fn register(registrar: &mut dyn mod_api::Registrar) {
    horizon_core_api::items::register(registrar, "vertigoes:aquatic_pearl", AquaticPearlItem);
}

// TODO(Library): port the remaining pearl, ring, flower and force item behaviors.
