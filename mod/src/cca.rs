//! Cardinal-style player components backed by persistent Horizon attachments.
use crate::attachments::{self, AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder};
use crate::pure::{cca::{Keys, Slot}, event::Event};
pub use crate::pure::cca::{RegistryError, RespawnCopyStrategy};
use mod_api::{Compound, ServerHost};
use std::sync::{Arc, LazyLock, Mutex};

pub trait Component: Clone + Send + Sync + 'static {
    fn read_from_nbt(data: &Compound) -> Result<Self, AttachmentError>;
    fn write_to_nbt(&self) -> Result<Compound, AttachmentError>;
}

/// Opt in to sending the full saved form to tracking clients.
pub trait AutoSyncedComponent: Component {}

#[derive(Clone)]
pub struct ComponentKey<T: Component>(Arc<Slot<AttachmentType<T>>>);
pub struct ComponentRegistry;
static KEYS: LazyLock<Mutex<Keys>> = LazyLock::new(Default::default);

impl ComponentRegistry {
    pub fn get_or_create<T: Component>(id: &'static str) -> Result<ComponentKey<T>, RegistryError> {
        Self::key(id, false)
    }

    pub fn get_or_create_synced<T: AutoSyncedComponent>(id: &'static str) -> Result<ComponentKey<T>, RegistryError> {
        Self::key(id, true)
    }

    fn key<T: Component>(id: &'static str, synced: bool) -> Result<ComponentKey<T>, RegistryError> {
        KEYS.lock().unwrap_or_else(|e| e.into_inner()).get_or_create(id, synced).map(ComponentKey)
    }
}

pub struct EntityComponentInitializer;
pub struct EntityComponentFactoryRegistry;
impl EntityComponentInitializer {
    pub fn register_entity_component_factories<R>(f: impl FnOnce(&EntityComponentFactoryRegistry) -> R) -> R {
        f(&EntityComponentFactoryRegistry)
    }
}

type Reset = dyn Fn(&mut dyn ServerHost, u128) -> Result<(), AccessError> + Send + Sync;
pub(crate) static RESET_ON_LOSSLESS: Event<Reset> = Event::new();

impl EntityComponentFactoryRegistry {
    pub fn register_for_players<T: Component>(&self, key: &ComponentKey<T>, factory: fn() -> T,
        policy: RespawnCopyStrategy) -> Result<(), RegistryError>
    {
        let slot = &key.0;
        let audience = if slot.synced { Audience::TrackingClients } else { Audience::ServerOnly };
        let codec = AttachmentCodec { encode: T::write_to_nbt, decode: T::read_from_nbt };
        // The SDK has only a static death flag, not the inventory retention decision.
        let attachment = attachments::saved(slot.namespace, slot.name, factory, codec,
            policy.copies(false, false), audience);
        slot.value.set(attachment).map_err(|_| RegistryError::AlreadyRegistered)?;
        if !policy.copies(true, false) {
            let key = key.clone();
            RESET_ON_LOSSLESS.register_arc(Arc::new(move |host, player| {
                key.attachment()?.remove(host, Holder::Player(player))?;
                Ok(())
            }));
        }
        Ok(())
    }
}

pub type PlayerProvider<'a> = (&'a mut dyn ServerHost, u128);

#[derive(Debug)]
pub enum AccessError { NotRegistered, Attachment(AttachmentError) }
impl From<AttachmentError> for AccessError {
    fn from(error: AttachmentError) -> Self { Self::Attachment(error) }
}

impl<T: Component> ComponentKey<T> {
    fn attachment(&self) -> Result<&AttachmentType<T>, AccessError> {
        self.0.value.get().ok_or(AccessError::NotRegistered)
    }

    /// Returns a snapshot. Commit changes with `set` before requesting a resend.
    pub fn get(&self, (host, player): PlayerProvider<'_>) -> Result<T, AccessError> {
        Ok(self.attachment()?.get(host, Holder::Player(player))?)
    }

    pub fn set(&self, (host, player): PlayerProvider<'_>, value: T) -> Result<(), AccessError> {
        Ok(self.attachment()?.set(host, Holder::Player(player), value)?)
    }

    pub fn sync(&self, (host, player): PlayerProvider<'_>) -> Result<(), AccessError> {
        Ok(self.attachment()?.sync_data(host, Holder::Player(player))?)
    }
}
