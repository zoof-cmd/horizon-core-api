//! Compare a reload snapshot against the engine's published pack stack.
use horizon_core_api::resources::{ResourceIndexHandle, ResourceManagerHelper, SERVER_DATA};
use mod_api::{Identifier, PackType, ServerHost, Text};
use std::sync::OnceLock;

static INDEXES: OnceLock<[ResourceIndexHandle; 2]> = OnceLock::new();

pub fn register() {
    let indexes = [ResourceIndexHandle::new(), ResourceIndexHandle::new()];
    for (handle, dir) in indexes.iter().zip(["recipe", "recipes"]) {
        let id = Identifier::parse(&format!("hca_consumer:index_{dir}")).expect("listener id");
        let listener = handle.listener(id, dir, ".json").expect("valid converter");
        ResourceManagerHelper::get(SERVER_DATA).register_reload_listener(listener);
    }
    let _ = INDEXES.set(indexes);
}

pub fn run(host: &mut dyn ServerHost, event: &mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
    if event.command.literals.first().map(String::as_str) != Some("hca_resource_index") {
        return mod_api::Flow::Continue;
    }
    let snapshots: Vec<_> = INDEXES.get().into_iter().flatten().filter_map(ResourceIndexHandle::current).collect();
    let index = snapshots.iter().find(|index| !index.is_empty()).or_else(|| snapshots.first());
    if let Some(index) = index {
        let _ = host.messages().broadcast(Text::literal(format!(
            "hca_consumer: resource_index dir={} count={} namespaces={}",
            index.directory(), index.len(), index.namespaces().collect::<Vec<_>>().join(",")
        )));
        if let Some(id) = index.ids().first() {
            let bytes = index.resource_id(id).and_then(|full| host.resource(PackType::ServerData, &full));
            let _ = host.messages().broadcast(Text::literal(format!(
                "hca_consumer: resource_index_read id={id} bytes={}", bytes.map_or(0, |bytes| bytes.len())
            )));
        }
    } else {
        let _ = host.messages().broadcast(Text::literal("hca_consumer: resource_index index=none"));
    }
    mod_api::Flow::Cancel
}
