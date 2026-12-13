//! Server-only saved data scoped to the host's current level.
use crate::attachments::{saved, AttachmentCodec, AttachmentType, AttachmentError, Audience, Holder};
use crate::pure::saved::Save;
use mod_api::{Compound, ServerHost};

pub trait SavedData: Clone + Send + Sync + 'static {
    fn save(&self, tag: &mut Compound) -> Result<(), AttachmentError>;
}
impl<T: SavedData> Save<Compound, AttachmentError> for T {
    fn save(&self, tag: &mut Compound) -> Result<(), AttachmentError> {
        SavedData::save(self, tag)
    }
}

pub struct Factory<T>(pub fn() -> T, pub fn(&Compound) -> Result<T, AttachmentError>);
pub struct DataStorage<'a>(&'a mut dyn ServerHost);
pub trait LevelData {
    fn get_data_storage(&mut self) -> DataStorage<'_>;
}
impl LevelData for dyn ServerHost + '_ {
    fn get_data_storage(&mut self) -> DataStorage<'_> { DataStorage(self) }
}
pub struct Entry<'a, T: SavedData> {
    host: &'a mut dyn ServerHost,
    key: AttachmentType<T>,
    pub value: T,
}
impl<T: SavedData> Entry<'_, T> {
    /// Publish the current snapshot. Subsequent edits need another call.
    pub fn set_dirty(&mut self) -> Result<(), AttachmentError> {
        self.key.set(self.host, Holder::Level, self.value.clone())
    }
}
impl<'a> DataStorage<'a> {
    pub fn compute_if_absent<T: SavedData>(self, Factory(ctor, load): Factory<T>, name: &'static str)
        -> Result<Entry<'a, T>, AttachmentError>
    {
        let (namespace, path) = name.split_once(':').unwrap_or((crate::MOD_ID, name));
        let key = saved(namespace, path, ctor, AttachmentCodec { encode: Save::encode, decode: load },
            false, Audience::ServerOnly);
        let value = key.get(self.0, Holder::Level)?;
        Ok(Entry { host: self.0, key, value })
    }

    pub fn get_or_create<T: SavedData>(self, factory: Factory<T>, name: &'static str)
        -> Result<Entry<'a, T>, AttachmentError>
    {
        self.compute_if_absent(factory, name)
    }
}
