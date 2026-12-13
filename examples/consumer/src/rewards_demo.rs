//! Data packs can replace `hca_consumer:starter` or add their own rewards.
use horizon_core_api::fabric::{IdentifiableResourceReloadListener, ResourceManagerHelper, SERVER_DATA};
use horizon_core_api::resources::{Codec, RecordCodecBuilder, SimpleJsonResourceReloadListener};
use mod_api::{FileToIdConverter, Identifier};
use std::collections::BTreeMap;
use std::sync::RwLock;

static REWARDS: RwLock<BTreeMap<String, (String, i64)>> = RwLock::new(BTreeMap::new());

pub fn register() {
    let codec = RecordCodecBuilder::create(|record| {
        let item = record.field("item", &Codec::string())?;
        let count = record.optional("count", &Codec::int_range(1, 64), 1)?;
        Ok((item, count))
    });
    let listener = SimpleJsonResourceReloadListener::new(move |files| {
        let mut next = BTreeMap::new();
        for (id, value) in files {
            match codec.decode(&value) {
                Ok(reward) => { next.insert(id, reward); }
                Err(error) => eprintln!("Skipping reward {id}: {error}"),
            }
        }
        println!("hca_consumer: loaded {} rewards", next.len());
        *REWARDS.write().expect("reward catalog") = next;
    });
    ResourceManagerHelper::get(SERVER_DATA).register_reload_listener(
        IdentifiableResourceReloadListener::new(
            Identifier::parse("hca_consumer:rewards").expect("listener id"),
            || FileToIdConverter::json("hca_rewards").expect("reward directory"),
            listener,
        ),
    );
}
