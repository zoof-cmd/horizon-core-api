//! Loader-shaped access to process metadata available through a Horizon host.
//!
//! Path access requires a world-phase host. `on` is a user toggle, not a
//! loaded-mod query, so it must not be used to implement `is_mod_loaded`.
use mod_api::{Dist, Host};
use std::path::PathBuf;

pub struct FabricLoader;

impl FabricLoader {
    pub const fn get_instance() -> &'static Self { &Self }

    /// Stub: the SDK has no public installed-mod query; always returns false.
    pub fn is_mod_loaded(&self, _id: &str) -> bool { false }

    /// The instance directory. Only available in the SDK's World phase.
    pub fn get_game_dir(&self, host: &dyn Host) -> PathBuf { host.instance_dir() }

    /// World phase fallback; does not create the directory or detect relocation.
    pub fn get_config_dir(&self, host: &dyn Host) -> PathBuf {
        self.get_game_dir(host).join("config")
    }

    /// Physical process, not the logical side of an integrated server.
    pub fn get_environment_type(&self, host: &dyn Host) -> Dist { host.dist() }

    /// Horizon exposes no development-environment flag; always false.
    pub fn is_development_environment(&self) -> bool { false }
}

pub struct FMLPaths;
pub struct ConfigDir;
impl FMLPaths {
    pub const CONFIGDIR: ConfigDir = ConfigDir;
}
impl ConfigDir {
    pub fn get(&self, host: &dyn Host) -> PathBuf {
        FabricLoader::get_instance().get_config_dir(host)
    }
}

pub struct ModList;
impl ModList {
    pub const fn get() -> &'static Self { &Self }
    /// Stub: the SDK has no public installed-mod query; always returns false.
    pub fn is_loaded(&self, id: &str) -> bool { FabricLoader::get_instance().is_mod_loaded(id) }
}

pub struct FMLEnvironment;
impl FMLEnvironment {
    pub fn dist(host: &dyn Host) -> Dist { host.dist() }
}
