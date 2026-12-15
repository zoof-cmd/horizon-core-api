//! CompanionStore — saved snapshots keyed by owner UUID.
use horizon_core_api::attachments::AttachmentError;
use horizon_core_api::saved::{Factory, LevelData, SavedData};
use mod_api::{Compound, Registrar, ServerHost, Tag};
use std::collections::HashMap;

const KEY: &str = "borya_colors:borya_companions";

#[derive(Debug, Clone, Default)]
pub struct Entry {
    pub entity: Option<u128>,
    pub name: String,
    pub snapshot: Compound,
}

#[derive(Debug, Clone, Default)]
pub struct CompanionStore {
    pub entries: HashMap<u128, Entry>,
}

fn uuid_tag(uuid: u128) -> Tag {
    Tag::IntArray([96, 64, 32, 0].map(|shift| (uuid >> shift) as i32).to_vec())
}

fn uuid_from_tag(tag: Option<&Tag>) -> Option<u128> {
    let Tag::IntArray(parts) = tag? else {
        return None;
    };
    let [a, b, c, d] = parts.as_slice() else {
        return None;
    };
    Some(
        [a, b, c, d]
            .into_iter()
            .fold(0u128, |n, part| (n << 32) | u128::from(*part as u32)),
    )
}

impl SavedData for CompanionStore {
    fn save(&self, output: &mut Compound) -> Result<(), AttachmentError> {
        let rows = self
            .entries
            .iter()
            .map(|(&owner, entry)| {
                let mut row = Compound::new();
                row.insert("Owner".into(), uuid_tag(owner));
                if let Some(entity) = entry.entity {
                    row.insert("Entity".into(), uuid_tag(entity));
                }
                row.insert("Name".into(), Tag::String(entry.name.as_str().into()));
                row.insert("Companion".into(), Tag::Compound(entry.snapshot.clone()));
                Tag::Compound(row)
            })
            .collect();
        output.insert("Players".into(), Tag::List(rows));
        Ok(())
    }
}

fn load(compound: &Compound) -> Result<CompanionStore, AttachmentError> {
    let mut store = CompanionStore::default();
    if let Some(Tag::List(rows)) = compound.get(&"Players".into()) {
        for row in rows {
            let Tag::Compound(row) = row else { continue };
            let Some(owner) = uuid_from_tag(row.get(&"Owner".into())) else {
                continue;
            };
            let name = match row.get(&"Name".into()) {
                Some(Tag::String(name)) => name.to_string().unwrap_or_default(),
                _ => String::new(),
            };
            let name = if super::names::valid(&name) {
                super::names::normalize(&name)
            } else {
                String::new()
            };
            let snapshot = match row.get(&"Companion".into()) {
                Some(Tag::Compound(data)) => data.clone(),
                _ => Compound::new(),
            };
            store.entries.insert(
                owner,
                Entry {
                    entity: uuid_from_tag(row.get(&"Entity".into())),
                    name,
                    snapshot,
                },
            );
        }
    }
    Ok(store)
}

impl CompanionStore {
    pub fn try_of(host: &mut dyn ServerHost) -> Result<Self, AttachmentError> {
        Ok(host
            .get_data_storage()
            .get_or_create(Factory(Self::default, load), KEY)?
            .value)
    }

    pub fn of(host: &mut dyn ServerHost) -> Self {
        // TODO(Library): SavedData is scoped to the host's current level; the
        // original always reads the overworld, even from another dimension.
        match Self::try_of(host) {
            Ok(store) => store,
            Err(error) => {
                eprintln!("borya_colors: companion store read failed: {error:?}");
                Self::default()
            }
        }
    }

    pub fn of_mut(host: &mut dyn ServerHost) -> Self {
        Self::of(host)
    }

    pub fn entry(&mut self, owner: u128) -> &mut Entry {
        self.entries.entry(owner).or_default()
    }

    pub fn mark_dirty(&self, host: &mut dyn ServerHost) -> bool {
        let result = host
            .get_data_storage()
            .get_or_create(Factory(Self::default, load), KEY)
            .and_then(|mut entry| {
                entry.value = self.clone();
                entry.set_dirty()
            });
        if let Err(error) = result {
            eprintln!("borya_colors: companion store write failed: {error:?}");
            false
        } else {
            true
        }
    }

    pub fn register(_registrar: &mut dyn Registrar) {
        // SavedData resolves its attachment through get_data_storage.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_round_trip_keeps_full_uuids_and_data() {
        let owner = 0xfedc_ba98_7654_3210_0123_4567_89ab_cdef;
        let entity = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210;
        let mut store = CompanionStore::default();
        let entry = store.entry(owner);
        entry.entity = Some(entity);
        entry.name = "Боря".into();
        entry.snapshot.insert("value".into(), Tag::Int(42));
        let mut nbt = Compound::new();
        store.save(&mut nbt).unwrap();
        let decoded = load(&nbt).unwrap();
        let entry = &decoded.entries[&owner];
        assert_eq!(entry.entity, Some(entity));
        assert_eq!(entry.name, "Боря");
        assert_eq!(entry.snapshot.get(&"value".into()), Some(&Tag::Int(42)));
    }
}
