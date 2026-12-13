//! One synced attachment per mod entity class. Allocate fields in stable order on both sides.
use crate::attachments::{self, AttachmentCodec, AttachmentError, AttachmentType, Audience, Holder};
use crate::pure::entity_data::{Schema, SchemaError};
use mod_api::{BlockPos, Compound, Host, ItemStack, ServerHost, Tag};
use std::sync::Arc;

pub struct Serializer<T> {
    encode: fn(&dyn Host, &T) -> Option<Tag>,
    decode: fn(&dyn Host, &Tag) -> Option<T>,
}
pub struct EntityDataSerializers;
impl EntityDataSerializers {
    pub const INT: Serializer<i32> = Serializer {
        encode: |_, v| Some(Tag::Int(*v)), decode: |_, t| if let Tag::Int(v) = t { Some(*v) } else { None },
    };
    pub const FLOAT: Serializer<f32> = Serializer {
        encode: |_, v| Some(Tag::Float(v.to_bits())),
        decode: |_, t| if let Tag::Float(v) = t { Some(f32::from_bits(*v)) } else { None },
    };
    pub const BOOLEAN: Serializer<bool> = Serializer {
        encode: |_, v| Some(Tag::Byte(*v as i8)), decode: |_, t| if let Tag::Byte(v) = t { Some(*v != 0) } else { None },
    };
    pub const STRING: Serializer<String> = Serializer {
        encode: |_, v| Some(Tag::String(v.as_str().into())),
        decode: |_, t| if let Tag::String(v) = t { Some(v.to_string_lossy().to_string()) } else { None },
    };
    pub const BLOCK_POS: Serializer<BlockPos> = Serializer {
        encode: |_, p| Some(Tag::Long(p.pack())),
        decode: |_, t| if let Tag::Long(v) = t { Some(BlockPos::unpack(*v)) } else { None },
    };
    pub const OPTIONAL_UUID: Serializer<Option<u128>> = Serializer {
        encode: |_, v| Some(Tag::IntArray(v.map_or_else(Vec::new, |n| [96,64,32,0].map(|s| (n >> s) as i32).to_vec()))),
        decode: |_, t| match t {
            Tag::IntArray(a) if a.is_empty() => Some(None),
            Tag::IntArray(a) if a.len() == 4 => Some(Some(a.iter().fold(0u128, |n, v| (n << 32) | u128::from(*v as u32)))),
            _ => None,
        },
    };
    pub const ITEM_STACK: Serializer<Option<ItemStack>> = Serializer {
        encode: |host, stack| Some(Tag::Compound(match stack {
            None => Compound::new(), Some(s) => s.to_saved_nbt(host)?,
        })),
        decode: |host, tag| match tag {
            Tag::Compound(c) if c.is_empty() => Some(None),
            Tag::Compound(c) => ItemStack::from_saved_nbt(host, c).map(Some),
            _ => None,
        },
    };
}

pub struct EntityDataAccessor<T> {
    class: Arc<()>,
    id: u8,
    serializer: Serializer<T>,
}
impl<T> EntityDataAccessor<T> {
    pub fn id(&self) -> u8 { self.id }
}
#[derive(Debug)]
pub enum DataError { Schema(SchemaError), Foreign, Codec, Attachment(AttachmentError) }
pub struct Builder {
    class: Arc<()>,
    schema: Schema,
    defaults: Compound,
}
impl Builder {
    pub fn define<T: 'static>(&mut self, host: &dyn Host, key: &EntityDataAccessor<T>, value: T) -> Result<(), DataError> {
        if !Arc::ptr_eq(&self.class, &key.class) { return Err(DataError::Foreign); }
        let tag = (key.serializer.encode)(host, &value).ok_or(DataError::Codec)?;
        self.schema.define::<T>(key.id).map_err(DataError::Schema)?;
        self.defaults.insert(key.id.to_string().as_str().into(), tag);
        Ok(())
    }
}

pub struct SynchedEntityData {
    class: Arc<()>,
    defaults: Compound,
    storage: AttachmentType<Compound>,
    updated: Option<fn(Holder, u8)>,
}
impl SynchedEntityData {
    pub fn define_id<T: 'static>(class: &mut Builder, serializer: Serializer<T>) -> Result<EntityDataAccessor<T>, DataError> {
        let id = class.schema.allocate::<T>().map_err(DataError::Schema)?;
        Ok(EntityDataAccessor { class: class.class.clone(), id, serializer })
    }
    pub fn define_synched_data<K>(namespace: &'static str, name: &'static str,
        define: impl FnOnce(&mut Builder) -> Result<K, DataError>) -> Result<(Self, K), DataError> {
        let mut builder = Builder { class: Arc::new(()), schema: Schema::default(), defaults: Compound::new() };
        let keys = define(&mut builder)?;
        builder.schema.finish().map_err(DataError::Schema)?;
        let storage = attachments::saved(namespace, name, Compound::new, AttachmentCodec {
            encode: |c| Ok(c.clone()), decode: |c| Ok(c.clone()),
        }, false, Audience::TrackingClients);
        Ok((Self { class: builder.class, defaults: builder.defaults, storage, updated: None }, keys))
    }
    pub fn on_synced_data_updated(&mut self, callback: fn(Holder, u8)) { self.updated = Some(callback); }
    pub fn get<T>(&self, host: &mut dyn Host, holder: Holder, key: &EntityDataAccessor<T>) -> Result<T, DataError> {
        if !Arc::ptr_eq(&self.class, &key.class) { return Err(DataError::Foreign); }
        let values = self.storage.get(host, holder).map_err(DataError::Attachment)?;
        let id = key.id.to_string().as_str().into();
        let tag = values.get(&id).or_else(|| self.defaults.get(&id)).ok_or(DataError::Codec)?;
        (key.serializer.decode)(host, tag).ok_or(DataError::Codec)
    }
    pub fn set<T>(&self, host: &mut dyn ServerHost, holder: Holder, key: &EntityDataAccessor<T>, value: T) -> Result<bool, DataError> {
        if !Arc::ptr_eq(&self.class, &key.class) { return Err(DataError::Foreign); }
        let tag = (key.serializer.encode)(host, &value).ok_or(DataError::Codec)?;
        let mut values = self.storage.get(host, holder).map_err(DataError::Attachment)?;
        let id = key.id.to_string().as_str().into();
        if values.get(&id).or_else(|| self.defaults.get(&id)) == Some(&tag) { return Ok(false); }
        values.insert(id, tag);
        self.storage.set(host, holder, values).map_err(DataError::Attachment)?;
        if let Some(notify) = self.updated { notify(holder, key.id); }
        Ok(true)
    }
}
