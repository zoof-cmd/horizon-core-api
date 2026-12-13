//! Opt-in public data only. Keep server and client copies separate even in integrated play.
use super::{JsonMap, SimpleJsonResourceReloadListener};
use crate::network::{self, PayloadCodec, PayloadId};
use std::sync::{Arc, RwLock};

const LIMIT: usize = 256 * 1024;
struct Snapshot(String);
impl PayloadCodec for Snapshot {
    fn encode(&self, out: &mut mod_api::PayloadWriter) { out.str_within(&self.0, LIMIT); }
    fn decode(input: &mut mod_api::PayloadReader<'_>) -> Result<Self, mod_api::PayloadDecodeError> {
        Ok(Self(input.str_within(LIMIT)?.into()))
    }
    fn schema(_: &mut Vec<std::any::TypeId>) -> u64 {
        mod_api::payload_schema_leaf("horizon_core_api:json_snapshot/1")
    }
}

#[derive(Default)]
pub struct SyncedJson {
    server: RwLock<Arc<JsonMap>>,
    client: RwLock<Option<Arc<JsonMap>>>,
}

static CATALOGS: std::sync::Mutex<Vec<Arc<SyncedJson>>> = std::sync::Mutex::new(Vec::new());

impl SyncedJson {
    /// Register once from the owning mod's registration hook with its own payload ID.
    pub fn register(r: &mut dyn mod_api::Registrar, id: PayloadId) -> Arc<Self> {
        let catalog = Arc::new(Self::default());
        let client = catalog.clone();
        let channel = network::register(r, "1", |p| p.optional().play_to_client_typed::<Snapshot>(
            id, move |snapshot, _| {
                let next: JsonMap = serde_json::from_str(&snapshot.0).map_err(|e| e.to_string())?;
                *client.client.write().expect("client catalog") = Some(Arc::new(next));
                Ok(())
            }));
        let server = catalog.clone();
        crate::server::SYNC.register(move |host, player| {
            let data = server.server();
            match serde_json::to_string(&*data) {
                Ok(text) if text.len() <= LIMIT => {
                    if let Err(error) = channel.send(host, player, &Snapshot(text)) {
                        eprintln!("Cannot sync data pack snapshot: {error:?}");
                    }
                }
                _ => eprintln!("Cannot encode data pack snapshot within {LIMIT} bytes"),
            }
        });
        CATALOGS.lock().expect("catalog registry").push(catalog.clone());
        catalog
    }
    pub fn listener(self: &Arc<Self>) -> SimpleJsonResourceReloadListener {
        let catalog = self.clone();
        SimpleJsonResourceReloadListener::new(move |data| {
            *catalog.server.write().expect("server catalog") = Arc::new(data);
        })
    }
    pub fn server(&self) -> Arc<JsonMap> { self.server.read().expect("server catalog").clone() }
    pub fn client(&self) -> Option<Arc<JsonMap>> { self.client.read().expect("client catalog").clone() }
}

pub(crate) fn clear(client: bool) {
    for catalog in CATALOGS.lock().expect("catalog registry").iter() {
        if client { *catalog.client.write().expect("client catalog") = None; }
        else { *catalog.server.write().expect("server catalog") = Arc::default(); }
    }
}
