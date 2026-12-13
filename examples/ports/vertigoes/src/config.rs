//! Adaptation of Vertigoes Config.java.
use horizon_core_api::config::{ConfigType, ConfigValue, ModConfig, ModConfigSpec};
use std::sync::OnceLock;

pub struct Config {
    pub config: ModConfig,
    pub animal_req: ConfigValue<i32>,
    pub aquatic_req: ConfigValue<i32>,
    pub death_req: ConfigValue<i32>,
    pub animal_can_disable: ConfigValue<bool>,
    pub aquatic_can_disable: ConfigValue<bool>,
    pub death_can_disable: ConfigValue<bool>,
    pub end_to_overworld: ConfigValue<bool>,
    pub any_to_overworld: ConfigValue<bool>,
    pub glass_heart_radius: ConfigValue<i32>,
    pub debugging: ConfigValue<bool>,
}

pub fn get() -> &'static Config {
    static CONFIG: OnceLock<Config> = OnceLock::new();
    CONFIG.get_or_init(|| {
        let mut b = ModConfigSpec::builder();
        let animal_req = b.define_in_range("primalPearlAnimalReq", 20, 1, i32::MAX);
        let aquatic_req = b.define_in_range("primalPearlAquaticReq", 25, 1, i32::MAX);
        let death_req = b.define_in_range("primalPearlDeathReq", 13, 1, i32::MAX);
        let animal_can_disable = b.define("primalPearlAnimalCanBeDisabled", true);
        let aquatic_can_disable = b.define("primalPearlAquaticCanBeDisabled", true);
        let death_can_disable = b.define("primalPearlDeathCanBeDisabled", true);
        let end_to_overworld = b.define("unstoppableForceEndToOverworld", true);
        let any_to_overworld = b.define("unstoppableForceAnyDimToOverworld", true);
        let glass_heart_radius = b.define_in_range("glassHeartRadius", 4, 0, 30);
        let debugging = b.define("enableDebugging", false);
        Config {
            config: ModConfig { mod_id: "vertigoes", kind: ConfigType::COMMON, spec: b.build() },
            animal_req, aquatic_req, death_req, animal_can_disable, aquatic_can_disable,
            death_can_disable, end_to_overworld, any_to_overworld, glass_heart_radius, debugging,
        }
    })
}
