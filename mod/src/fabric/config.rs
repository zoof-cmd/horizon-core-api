//! Fabric configs use Horizon's Common lifecycle and the owning mod's scoped file service.
pub use crate::pure::auto_config::*;
use mod_api::{Config, ConfigFileError, ConfigFiles, ConfigKind, ConfigPath, RegisterConfigsEvent};
use std::sync::{Arc, Mutex};

static FILES: Mutex<Vec<Arc<ConfigFile>>> = Mutex::new(Vec::new());

impl ConfigFile {
    pub fn register(self: &Arc<Self>, event: &mut RegisterConfigsEvent<'_>) {
        let mut files = FILES.lock().expect("config registry");
        if !files.iter().any(|file| Arc::ptr_eq(file, self)) {
            files.push(self.clone());
        }
        event.configs.push(Config::new(self.mod_id, ConfigKind::Common, &self.serialize(true)).file(&self.name()));
    }
    pub fn save(&self, files: &dyn ConfigFiles) -> Result<(), ConfigFileError> {
        files.write(&ConfigPath::new(&self.name())?, self.serialize(false).as_bytes())
    }
}

impl<T> ConfigHolder<T> {
    pub fn register(&self, event: &mut RegisterConfigsEvent<'_>) { self.file.register(event); }
    pub fn save(&self, files: &dyn ConfigFiles) -> Result<(), ConfigFileError> {
        self.file.save(files)
    }
}

pub(crate) fn load(id: &str, name: &str, text: &str) {
    let file = FILES.lock().expect("config registry").iter()
        .find(|f| f.mod_id == id && f.name() == name).cloned();
    if let Some(file) = file {
        if let Err(error) = file.load(text) {
            eprintln!("Invalid config {name}, retaining previous values: {error}");
        }
    }
}
