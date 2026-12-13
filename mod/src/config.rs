//! Register from the owning mod's `register_configs`; Horizon checks the caller's id.
pub use crate::pure::config::*;
use mod_api::{Config, ConfigFileError, ConfigFiles, ConfigKind, ConfigPath, RegisterConfigsEvent};
use std::sync::Mutex;
pub(crate) mod sync;

pub struct ModConfig {
    pub mod_id: &'static str,
    pub kind: ConfigType,
    pub spec: ModConfigSpec,
}

static CONFIGS: Mutex<Vec<&'static ModConfig>> = Mutex::new(Vec::new());

impl ModConfig {
    pub fn file(&self) -> String { self.kind.file(self.mod_id) }
    fn sdk_kind(&self) -> ConfigKind {
        match self.kind {
            ConfigType::COMMON | ConfigType::STARTUP => ConfigKind::Common,
            ConfigType::CLIENT => ConfigKind::Client,
            ConfigType::SERVER => ConfigKind::Server,
        }
    }
    /// Reuse the same static config each time Horizon collects declarations.
    pub fn register(&'static self, event: &mut RegisterConfigsEvent<'_>) {
        let mut configs = CONFIGS.lock().expect("config registry");
        if !configs.iter().any(|c| std::ptr::eq(*c, self)) {
            configs.push(self);
        }
        event.configs.push(Config::new(self.mod_id, self.sdk_kind(), &self.spec.defaults_toml()).file(&self.file()));
    }
    /// Explicit export to the owner's `host.config_files()` (global config directory).
    /// For SERVER this writes the fallback, never a world's override.
    pub fn save_global(&self, files: &dyn ConfigFiles) -> Result<(), ConfigFileError> {
        files.write(&ConfigPath::new(&self.file())?, self.spec.to_toml().as_bytes())
    }
}

pub struct ConfigArgs<'a> {
    pub config: &'a ModConfig,
    pub corrected: &'a [Vec<String>],
}

#[allow(non_snake_case)]
pub mod ModConfigEvent {
    use crate::forge::BusEvent;
    pub struct Loading;
    pub struct Reloading;
    pub struct Unloading;
    impl BusEvent for Loading { type Args<'a> = super::ConfigArgs<'a>; }
    impl BusEvent for Reloading { type Args<'a> = super::ConfigArgs<'a>; }
    impl BusEvent for Unloading { type Args<'a> = super::ConfigArgs<'a>; }
}

pub(crate) fn dispatch(id: &str, file: &str, kind: ConfigKind, text: Option<&str>, reload: bool) -> Option<&'static ModConfig> {
    if let (ConfigKind::Common, Some(text)) = (kind, text) {
        crate::fabric::config::load(id, file, text);
    }
    let config = CONFIGS.lock().expect("config registry").iter().copied()
        .find(|c| c.mod_id == id && c.sdk_kind() == kind && c.file() == file);
    let config = config?;
    let Some(text) = text else {
        crate::post::<ModConfigEvent::Unloading>(ConfigArgs { config, corrected: &[] });
        config.spec.reset();
        return None;
    };
    if reload && config.kind == ConfigType::STARTUP { return None; }
    match config.spec.correct(text) {
        Ok(corrected) => {
            let args = ConfigArgs { config, corrected: &corrected };
            if reload { crate::post::<ModConfigEvent::Reloading>(args); }
            else { crate::post::<ModConfigEvent::Loading>(args); }
            Some(config)
        }
        Err(error) => {
            eprintln!("Invalid config {file}, retaining previous values: {error}");
            None
        }
    }
}
