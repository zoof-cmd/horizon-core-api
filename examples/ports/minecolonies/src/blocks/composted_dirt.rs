//! `BlockCompostedDirt::canSustainPlant`.

struct CompostedDirt;

#[mod_api::horizon_part]
impl mod_api::BlockPart for CompostedDirt {
    fn can_sustain_plant(&self, _: &dyn mod_api::LevelHost, _: &mut mod_api::CanSustainPlantEvent) -> Option<bool> {
        Some(true)
    }

    fn can_sustain_plant_v2(&self, _: &dyn mod_api::WorldgenHost, _: &mut mod_api::CanSustainPlantV2Event) -> Option<bool> {
        Some(true)
    }
}

pub(super) fn register(registrar: &mut dyn mod_api::Registrar) {
    let block = registrar.block_key("minecolonies:composted_dirt");
    registrar.block_part(block, CompostedDirt);
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::BlockPart;

    #[test]
    fn soil_subscribes_to_live_and_worldgen_plant_checks() {
        let hooks = CompostedDirt.block_subscribed();
        assert!(hooks.iter().any(|hook| matches!(hook, Some(mod_api::HookId::CanSustainPlant))));
        assert!(hooks.iter().any(|hook| matches!(hook, Some(mod_api::HookId::CanSustainPlantV2))));
    }
}
