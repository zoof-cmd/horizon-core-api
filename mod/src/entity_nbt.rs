//! Additional mod data lives in an isolated, server-only saved attachment.
use crate::attachments::{self, AttachmentCodec, AttachmentError, AttachmentType, Audience};
use mod_api::{Compound, ServerHost, Tag};

#[derive(Default, Clone)]
pub struct CompoundTag(pub Compound);
pub type ValueInput = CompoundTag;
pub type ValueOutput = CompoundTag;

impl CompoundTag {
    pub fn new() -> Self { Self::default() }
    /// Java 1.20.1 `CompoundTag.hashCode` over this SDK compound.
    pub fn hash_code(&self) -> i32 { crate::nbt_hash::compound_hash_code(&self.0) }
    pub fn contains(&self, key: &str) -> bool { self.0.contains_key(&key.into()) }
    pub fn get(&self, key: &str) -> Option<&Tag> { self.0.get(&key.into()) }
    pub fn put(&mut self, key: &str, tag: Tag) { self.0.insert(key.into(), tag); }
    pub fn put_int(&mut self, key: &str, n: i32) { self.put(key, Tag::Int(n)); }
    pub fn put_long(&mut self, key: &str, n: i64) { self.put(key, Tag::Long(n)); }
    pub fn put_boolean(&mut self, key: &str, b: bool) { self.put(key, Tag::Byte(b as i8)); }
    pub fn put_float(&mut self, key: &str, f: f32) { self.put(key, Tag::Float(f.to_bits())); }
    pub fn put_string(&mut self, key: &str, s: &str) { self.put(key, Tag::String(s.into())); }
    pub fn get_int(&self, key: &str) -> Option<i32> {
        match self.get(key)? { Tag::Int(n) => Some(*n), _ => None }
    }
    pub fn get_long(&self, key: &str) -> Option<i64> {
        match self.get(key)? { Tag::Long(n) => Some(*n), _ => None }
    }
    pub fn get_boolean(&self, key: &str) -> Option<bool> {
        match self.get(key)? { Tag::Byte(n) => Some(*n != 0), _ => None }
    }
    pub fn get_float(&self, key: &str) -> Option<f32> {
        match self.get(key)? { Tag::Float(n) => Some(f32::from_bits(*n)), _ => None }
    }
    pub fn get_string(&self, key: &str) -> Option<String> {
        match self.get(key)? { Tag::String(s) => Some(s.to_string_lossy().to_string()), _ => None }
    }
}

pub trait AdditionalSaveData: Clone + Default + Send + Sync + 'static {
    fn add_additional_save_data(&self, out: &mut ValueOutput);
    fn read_additional_save_data(&mut self, input: &ValueInput) -> Result<(), AttachmentError>;
}

/// The codec is called by attachment serialization, not on every entity tick.
pub fn saved<T: AdditionalSaveData>(namespace: &'static str, name: &'static str) -> AttachmentType<T> {
    attachments::saved(namespace, name, T::default, AttachmentCodec {
        encode: |value: &T| {
            let mut tag = CompoundTag::new();
            value.add_additional_save_data(&mut tag);
            Ok(tag.0)
        },
        decode: |tag| {
            let mut value = T::default();
            value.read_additional_save_data(&CompoundTag(tag.clone()))?;
            Ok(value)
        },
    }, false, Audience::ServerOnly)
}

pub fn snapshot(host: &mut dyn ServerHost, entity: mod_api::EntityRef) -> Option<CompoundTag> {
    entity.nbt(host).map(CompoundTag)
}
pub fn merge(host: &mut dyn ServerHost, entity: mod_api::EntityRef, tag: CompoundTag) -> bool {
    entity.merge_nbt(host, tag.0)
}
