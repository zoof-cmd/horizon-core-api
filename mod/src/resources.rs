//! Two-phase server data and client asset reloads. The SDK resolves pack overrides.
pub use crate::pure::catalog::Catalog;
pub use crate::pure::codec::{Codec, RecordCodecBuilder};
use crate::pure::event::Event;
use mod_api::{AddServerReloadListenersEvent, Host};
use std::sync::Arc;
use mod_api::{ClientReloadContext, ClientReloadListener, FileToIdConverter, Identifier,
    ReloadApply, ReloadResourceError, ServerReloadContext, ServerReloadListener};
pub use serde_json::Value;
pub type JsonMap = std::collections::BTreeMap<String, Value>;
pub(crate) mod sync;
pub use sync::SyncedJson;

/// A view scoped to the listener's converter. IDs omit the directory and extension.
#[derive(Clone, Copy)]
pub enum ResourceManager<'a> {
    Server(&'a ServerReloadContext),
    Client(&'a ClientReloadContext),
}
impl<'a> ResourceManager<'a> {
    pub fn get_resource(self, id: &Identifier) -> Option<&'a [u8]> {
        match self { Self::Server(c) => c.read(id), Self::Client(c) => c.read(id) }
    }
    pub fn list_resources(self) -> Vec<&'a Identifier> {
        match self { Self::Server(c) => c.list().collect(), Self::Client(c) => c.list().collect() }
    }
    /// Outside reload use the published stack and a full resource ID including extension.
    pub fn published(host: &dyn Host, pack: mod_api::PackType, id: &Identifier) -> Option<Vec<u8>> {
        host.resource(pack, id)
    }
}

pub trait PreparableReloadListener: Send + Sync + 'static {
    fn prepare(&self, resources: ResourceManager<'_>) -> Result<Box<dyn ReloadApply>, ReloadResourceError>;
}

pub struct SimpleJsonResourceReloadListener {
    apply: Arc<dyn Fn(JsonMap) + Send + Sync>,
    strict: bool,
}
impl SimpleJsonResourceReloadListener {
    pub fn new(apply: impl Fn(JsonMap) + Send + Sync + 'static) -> Self {
        Self { apply: Arc::new(apply), strict: false }
    }
    pub fn strict(mut self) -> Self { self.strict = true; self }
}
impl PreparableReloadListener for SimpleJsonResourceReloadListener {
    fn prepare(&self, manager: ResourceManager<'_>) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let mut next = JsonMap::new();
        for id in manager.list_resources() {
            let Some(bytes) = manager.get_resource(id) else { continue };
            match serde_json::from_slice(bytes) {
                Ok(value) => { next.insert(id.to_string(), value); }
                Err(e) if self.strict => return Err((id.clone(), e.to_string()).into()),
                Err(e) => eprintln!("Skipping {id}: {e}"),
            }
        }
        let apply = self.apply.clone();
        Ok(<dyn ReloadApply>::new(move || apply(next)))
    }
}

pub struct IdentifiableResourceReloadListener {
    id: Identifier,
    converter: Box<dyn Fn() -> FileToIdConverter + Send + Sync>,
    listener: Arc<dyn PreparableReloadListener>,
}
impl IdentifiableResourceReloadListener {
    /// The SDK consumes its converter on each registration, including later reloads.
    pub fn new(id: Identifier, converter: impl Fn() -> FileToIdConverter + Send + Sync + 'static,
        listener: impl PreparableReloadListener) -> Self {
        Self { id, converter: Box::new(converter), listener: Arc::new(listener) }
    }
}
impl ServerReloadListener for IdentifiableResourceReloadListener {
    fn prepare(&self, c: &ServerReloadContext) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        self.listener.prepare(ResourceManager::Server(c))
    }
}
impl ClientReloadListener for IdentifiableResourceReloadListener {
    fn prepare(&self, c: &ClientReloadContext) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        self.listener.prepare(ResourceManager::Client(c))
    }
}

#[derive(Clone, Copy)]
pub enum ResourceType { ServerData, ClientResources }
pub const SERVER_DATA: ResourceType = ResourceType::ServerData;
pub const CLIENT_RESOURCES: ResourceType = ResourceType::ClientResources;
pub struct ResourceManagerHelper(ResourceType);
impl ResourceManagerHelper {
    pub fn get(kind: ResourceType) -> Self { Self(kind) }
    pub fn register_reload_listener(&self, listener: IdentifiableResourceReloadListener) {
        let listener = Arc::new(listener);
        match self.0 {
            ResourceType::ServerData => SERVER_RELOAD_LISTENERS.register(move |_, event| {
                if let Err(e) = event.listeners.add_listener(listener.id.clone(), (listener.converter)(), listener.clone()) {
                    eprintln!("Cannot register {}: {e:?}", listener.id);
                }
            }),
            ResourceType::ClientResources => CLIENT_RELOAD_LISTENERS.register(move |event| {
                if let Err(e) = event.listeners.add_listener(listener.id.clone(), (listener.converter)(), listener.clone()) {
                    eprintln!("Cannot register {}: {e:?}", listener.id);
                }
            }),
        }
    }
}

pub type ClientRegister = dyn Fn(&mut mod_api::AddClientReloadListenersEvent<'_>) + Send + Sync;
pub static CLIENT_RELOAD_LISTENERS: Event<ClientRegister> = Event::new();
impl Event<ClientRegister> {
    pub fn register(&self, listener: impl Fn(&mut mod_api::AddClientReloadListenersEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}
pub type Register = dyn Fn(&dyn Host, &mut AddServerReloadListenersEvent<'_>) + Send + Sync;
pub static SERVER_RELOAD_LISTENERS: Event<Register> = Event::new();
impl Event<Register> {
    pub fn register(&self, listener: impl Fn(&dyn Host, &mut AddServerReloadListenersEvent<'_>) + Send + Sync + 'static) {
        self.register_arc(Arc::new(listener));
    }
}
