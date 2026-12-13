//! Player component identity and respawn policy.
use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RespawnCopyStrategy { ALWAYS_COPY, INVENTORY, LOSSLESS_ONLY, NEVER_COPY }

impl RespawnCopyStrategy {
    /// `keep_inventory` includes the spectator exception.
    pub const fn copies(self, lossless: bool, keep_inventory: bool) -> bool {
        match self {
            Self::ALWAYS_COPY => true,
            Self::INVENTORY => lossless || keep_inventory,
            Self::LOSSLESS_ONLY => lossless,
            Self::NEVER_COPY => false,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RegistryError { InvalidId, TypeConflict, AlreadyRegistered, AudienceConflict }

#[derive(Default)]
pub struct Keys(HashMap<&'static str, Arc<dyn Any + Send + Sync>>);

pub struct Slot<T> {
    pub namespace: &'static str,
    pub name: &'static str,
    pub synced: bool,
    pub value: OnceLock<T>,
}

impl Keys {
    pub fn get_or_create<T: Send + Sync + 'static>(&mut self, id: &'static str, synced: bool)
        -> Result<Arc<Slot<T>>, RegistryError>
    {
        let (namespace, name) = id.split_once(':').ok_or(RegistryError::InvalidId)?;
        let valid = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_-.".contains(&c);
        if namespace.is_empty() || name.is_empty() || !namespace.bytes().all(valid)
            || !name.bytes().all(|c| valid(c) || c == b'/') {
            return Err(RegistryError::InvalidId);
        }
        let slot = self.0.entry(id).or_insert_with(|| Arc::new(Slot::<T> {
            namespace, name, synced, value: OnceLock::new(),
        })).clone().downcast::<Slot<T>>().map_err(|_| RegistryError::TypeConflict)?;
        if slot.synced != synced { return Err(RegistryError::AudienceConflict); }
        Ok(slot)
    }
}
