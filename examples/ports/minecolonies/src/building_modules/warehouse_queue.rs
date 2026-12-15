//! Persist the warehouse request queue without truncating factory token NBT.
use mod_api::{Compound, Tag};
use super::{ModuleBinding, PersistentBuildingModule};

pub(super) struct WarehouseQueue {
    binding: ModuleBinding,
    requests: Vec<Compound>,
}

impl WarehouseQueue {
    pub(super) fn new(building: [i32; 3], key: &str) -> Self {
        Self {
            binding: ModuleBinding { building, producer_key: key.to_owned(), dirty: false },
            requests: Vec::new(),
        }
    }

    /// TODO(Port): propagate markDirty to the owning runtime building.
    pub(super) fn add_request(&mut self, token: Compound) {
        self.requests.push(token);
        self.binding.dirty = true;
    }
}

impl PersistentBuildingModule for WarehouseQueue {
    fn binding(&self) -> &ModuleBinding { &self.binding }

    fn read(&mut self, source: &Compound) -> Result<(), String> {
        let requests = match source.get(&"Request".into()) {
            None => return Ok(()),
            Some(Tag::List(requests)) => requests,
            _ => return Err("invalid Request list".into()),
        };
        let decoded = requests.iter().map(|item| match item {
            Tag::Compound(token) => Ok(token.clone()),
            _ => Err("invalid Request token".to_owned()),
        }).collect::<Result<Vec<_>, _>>()?;
        self.requests.extend(decoded);
        Ok(())
    }

    fn write(&self, target: &mut Compound) -> Result<(), String> {
        if self.requests.is_empty() {
            target.remove(&"Request".into());
        } else {
            target.insert("Request".into(), Tag::List(self.requests.iter().cloned().map(Tag::Compound).collect()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building_modules::{produce_module, read_module, server_producers, write_module};
    use minecolonies_colony::buildings::BuildingRegistry;

    #[test]
    fn queue_roundtrips_factory_token_and_marks_dirty() {
        let mut queue = WarehouseQueue::new([0, 1, 2], "warehouse_request_queue");
        let token: Compound = [("opaque".into(), Tag::IntArray(vec![1, 2, 3, 4]))].into();
        let mut building = Compound::default();
        queue.add_request(token.clone());
        assert!(queue.binding.dirty);
        write_module(&queue, &mut building).unwrap();
        let mut loaded = WarehouseQueue::new([0, 1, 2], "warehouse_request_queue");
        read_module(&mut loaded, &building).unwrap();
        assert_eq!(loaded.requests, vec![token]);
        assert!(!loaded.binding.dirty);
    }

    #[test]
    fn registered_factory_creates_queue() {
        let registry = BuildingRegistry::minecolonies();
        let producer = server_producers(&registry, "minecolonies:warehouse").unwrap()
            .into_iter().find(|p| p.kind == "WarehouseRequestQueueModule").unwrap();
        assert!(produce_module(producer, [0, 0, 0]).is_some());
    }
}
