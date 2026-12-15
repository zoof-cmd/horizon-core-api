//! CompanionStore — world-persistent storage for companion data (SavedData equivalent).
use horizon_core_api::attachments::{
    self, AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder,
};
use horizon_core_api::fabric::AttachmentRegistry;
use mod_api::{AttachmentHolder, Compound, Host, Level, ServerHost, Tag};

type Uuid = u128;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct Entry {
    pub entity: Option<u32>, // Entity ID
    pub name: String,
    pub snapshot: Compound,
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            entity: None,
            name: String::new(),
            snapshot: Compound::new(),
        }
    }
}

#[derive(Debug, Default)]
pub struct CompanionStore {
    pub entries: HashMap<Uuid, Entry>,
}

static STORE_ATTACHMENT: OnceLock<AttachmentType<CompanionStore>> = OnceLock::new();

fn store_attachment() -> &'static AttachmentType<CompanionStore> {
    STORE_ATTACHMENT.get_or_init(|| {
        AttachmentRegistry::saved(
            "borya_colors",
            "companions",
            CompanionStore::default,
            AttachmentCodec {
                encode: |store| Ok(encode_store(store)),
                decode: |compound| Ok(decode_store(compound)),
            },
            true, // persistent
            Audience::ServerOnly,
        )
    })
}

fn encode_store(store: &CompanionStore) -> Compound {
    let mut nbt = Compound::new();
    let mut list = Vec::new();

    for (owner, entry) in &store.entries {
        let mut row = Compound::new();
        let (high, low) = uuid_to_long_array(*owner);
        row.insert("Owner".into(), Tag::LongArray(vec![high, low]));
        if let Some(entity) = entry.entity {
            row.insert("Entity".into(), Tag::Int(entity as i32));
        }
        row.insert("Name".into(), Tag::String(entry.name.clone()));
        row.insert("Companion".into(), Tag::Compound(entry.snapshot.clone()));
        list.push(Tag::Compound(row));
    }

    nbt.insert("Players".into(), Tag::List(list));
    nbt
}

fn decode_store(compound: &Compound) -> CompanionStore {
    let mut store = CompanionStore::default();
    if let Some(Tag::List(list)) = compound.get("Players") {
        for item in list {
            if let Tag::Compound(row) = item {
                if let Some(Tag::LongArray(arr)) = row.get("Owner") {
                    if arr.len() == 2 {
                        let owner =
                            ((arr[0] as u128) << 64) | (arr[1] as u128 & 0xFFFF_FFFF_FFFF_FFFF);
                        let mut entry = Entry::default();
                        entry.entity = row.get("Entity").and_then(Tag::as_int).map(|v| v as u32);
                        entry.name = row.get("Name").and_then(Tag::as_string).unwrap_or_default();
                        entry.snapshot = row
                            .get("Companion")
                            .and_then(Tag::as_compound)
                            .cloned()
                            .unwrap_or_default();
                        store.entries.insert(owner, entry);
                    }
                }
            }
        }
    }
    store
}

fn uuid_to_long_array(uuid: Uuid) -> (i64, i64) {
    ((uuid >> 64) as i64, (uuid & 0xFFFF_FFFF_FFFF_FFFF) as i64)
}

impl CompanionStore {
    /// Get or create the store for the overworld level.
    pub fn of(host: &dyn Host) -> Self {
        // In Horizon, SavedData is an attachment on the overworld level.
        // We need to get the overworld level first.
        if let Some(overworld) = host.level("minecraft:overworld") {
            if let Ok(Some(store)) =
                store_attachment().get_existing(host.attachments(), Holder::Level(overworld))
            {
                return store;
            }
        }
        // Return default if not found (will be created on first write)
        CompanionStore::default()
    }

    /// Get or create the store for the overworld level (mutable).
    pub fn of_mut(host: &mut dyn ServerHost) -> Self {
        if let Some(overworld) = host.level("minecraft:overworld") {
            if let Ok(Some(store)) =
                store_attachment().get_existing(host.attachments(), Holder::Level(overworld))
            {
                return store;
            }
        }
        CompanionStore::default()
    }

    /// Get or create an entry for a player.
    pub fn entry(&mut self, owner: Uuid) -> &mut Entry {
        self.entries.entry(owner).or_default()
    }

    /// Mark the store as dirty (save).
    pub fn mark_dirty(&self, host: &mut dyn ServerHost) {
        if let Some(overworld) = host.level("minecraft:overworld") {
            let _ = store_attachment().set(host, Holder::Level(overworld), self.clone());
        }
    }

    /// Register the store attachment with the registrar.
    pub fn register(registrar: &mut dyn mod_api::Registrar) {
        // The attachment is registered automatically when first used via AttachmentRegistry::saved
        // But we need to ensure it's known to the registrar for persistence.
        registrar.register_attachment(store_attachment().clone());
        tracing::debug!("borya_colors: CompanionStore attachment registered");
    }
}
