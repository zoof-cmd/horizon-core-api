//! Two-phase server data and client asset reloads. The SDK resolves pack overrides.
pub use crate::pure::catalog::Catalog;
pub use crate::pure::codec::{Codec, RecordCodecBuilder};
use crate::pure::event::Event;
use mod_api::{AddServerReloadListenersEvent, Host};
use std::sync::{Arc, RwLock};
use std::collections::BTreeMap;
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

/// IDs selected by one converter in the last successful reload.
///
/// This is a snapshot of the selected pack stack with overrides resolved, not a
/// live filesystem listing or a history of pack layers. IDs omit the converter's
/// directory and suffix; use [`Self::resource_id`] with `Host::resource`.
#[derive(Clone, Debug)]
pub struct ResourceIndex {
    directory: String,
    extension: String,
    ids: Vec<Identifier>,
    namespaces: BTreeMap<String, Vec<Identifier>>,
}
impl ResourceIndex {
    fn new(directory: String, extension: String, mut ids: Vec<Identifier>) -> Self {
        ids.sort();
        ids.dedup();
        let mut namespaces = BTreeMap::<String, Vec<Identifier>>::new();
        for id in &ids { namespaces.entry(id.namespace().to_owned()).or_default().push(id.clone()); }
        Self { directory, extension, ids, namespaces }
    }
    pub fn directory(&self) -> &str { &self.directory }
    pub fn extension(&self) -> &str { &self.extension }
    pub fn ids(&self) -> &[Identifier] { &self.ids }
    pub fn len(&self) -> usize { self.ids.len() }
    pub fn is_empty(&self) -> bool { self.ids.is_empty() }
    pub fn in_namespace(&self, namespace: &str) -> &[Identifier] {
        self.namespaces.get(namespace).map_or(&[], Vec::as_slice)
    }
    pub fn namespaces(&self) -> impl Iterator<Item = &str> {
        self.namespaces.keys().map(String::as_str)
    }
    /// Reconstruct a full published-stack ID only for an indexed entry.
    pub fn resource_id(&self, id: &Identifier) -> Option<Identifier> {
        self.ids.binary_search(id).ok()?;
        Identifier::from_parts(id.namespace(), &format!("{}/{}{}", self.directory, id.path(), self.extension)).ok()
    }
}

/// Shared publication handle for a converter's last successfully applied reload.
/// Before the first successful reload `current` returns `None`. If preparation
/// fails, apply is not called and the previous snapshot remains available.
#[derive(Clone, Default)]
pub struct ResourceIndexHandle(Arc<RwLock<Option<ResourceIndex>>>);
impl ResourceIndexHandle {
    pub fn new() -> Self { Self::default() }
    pub fn current(&self) -> Option<ResourceIndex> {
        match self.0.read() { Ok(guard) => guard.clone(), Err(poisoned) => poisoned.into_inner().clone() }
    }
    /// Build a listener for registration through `ResourceManagerHelper`.
    /// Use a separate handle for each listener, so reloads cannot overwrite each other.
    pub fn listener(&self, id: Identifier, directory: &str, extension: &str)
        -> Result<IdentifiableResourceReloadListener, mod_api::FileToIdConverterError> {
        FileToIdConverter::new(directory, extension)?;
        let directory = directory.to_owned();
        let extension = extension.to_owned();
        let listener = IndexListener { handle: self.clone(), directory: directory.clone(), extension: extension.clone() };
        Ok(IdentifiableResourceReloadListener::new(id, move || {
            match FileToIdConverter::new(&directory, &extension) {
                Ok(converter) => converter,
                Err(_) => unreachable!("validated converter"),
            }
        }, listener))
    }
}
struct IndexListener { handle: ResourceIndexHandle, directory: String, extension: String }
impl PreparableReloadListener for IndexListener {
    fn prepare(&self, resources: ResourceManager<'_>) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let index = ResourceIndex::new(self.directory.clone(), self.extension.clone(),
            resources.list_resources().into_iter().cloned().collect());
        let handle = self.handle.clone();
        Ok(<dyn ReloadApply>::new(move || {
            let mut guard = match handle.0.write() { Ok(guard) => guard, Err(poisoned) => poisoned.into_inner() };
            *guard = Some(index);
        }))
    }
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

#[cfg(test)]
mod index_tests {
    use super::*;
    #[test]
    fn index_sorts_groups_and_reconstructs_only_members() {
        let bread = Identifier::parse("minecraft:bread").expect("id");
        let nested = Identifier::parse("other:dir/apple").expect("id");
        let index = ResourceIndex::new("recipe".into(), ".json".into(), vec![nested.clone(), bread.clone(), bread.clone()]);
        assert_eq!(index.len(), 2);
        assert_eq!(index.ids(), &[bread.clone(), nested.clone()]);
        assert_eq!(index.namespaces().collect::<Vec<_>>(), vec!["minecraft", "other"]);
        assert_eq!(index.in_namespace("other"), &[nested.clone()]);
        assert!(index.in_namespace("missing").is_empty());
        assert_eq!(index.resource_id(&nested).expect("member").to_string(), "other:recipe/dir/apple.json");
        assert!(index.resource_id(&Identifier::parse("other:missing").expect("id")).is_none());
    }
    #[test]
    fn handle_starts_empty_and_validates_converter() {
        let handle = ResourceIndexHandle::new();
        assert!(handle.current().is_none());
        assert!(handle.listener(Identifier::parse("test:index").expect("id"), "../bad", ".json").is_err());
    }
}
