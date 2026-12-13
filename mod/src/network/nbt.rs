//! Nameless network NBT. Stacks use the SDK's named-item representation,
//! not vanilla's numeric registry and per-component packet codecs.
use super::{ByteBufCodecs, ByteBufError as Error, FriendlyByteBuf, ItemStack, StreamCodec};
use mod_api::{Host, Tag};

const NORMAL: usize = 2 << 20;
const TRUSTED: usize = 8 << 20;

impl FriendlyByteBuf {
    pub fn write_nbt(&mut self, tag: &Tag) -> Result<(), Error> {
        self.write_limited(tag, NORMAL)
    }
    fn write_limited(&mut self, tag: &Tag, limit: usize) -> Result<(), Error> {
        let bytes = tag.to_network_bytes().map_err(|_| Error::InvalidData)?;
        if bytes.len() > limit {
            return Err(Error::Length);
        }
        self.write_bytes(&bytes);
        Ok(())
    }
    pub fn read_nbt(&mut self) -> Result<Tag, Error> {
        self.read_limited(NORMAL)
    }
    fn read_limited(&mut self, limit: usize) -> Result<Tag, Error> {
        let bytes = &self.unread()[..self.remaining().min(limit)];
        let (tag, used) =
            Tag::from_network_bytes(bytes, Some(limit as u64)).map_err(|_| Error::InvalidData)?;
        self.read_bytes(used)?;
        Ok(tag)
    }
    pub fn write_item(&mut self, host: &dyn Host, stack: Option<&ItemStack>) -> Result<(), Error> {
        match stack {
            Some(stack) => self.write_nbt(&Tag::Compound(
                stack.to_nbt(host).ok_or(Error::InvalidData)?,
            )),
            None => self.write_nbt(&Tag::End),
        }
    }
    pub fn read_item(&mut self, host: &dyn Host) -> Result<Option<ItemStack>, Error> {
        match self.read_nbt()? {
            Tag::End => Ok(None),
            Tag::Compound(data) => ItemStack::from_nbt(host, &data)
                .map(Some)
                .ok_or(Error::InvalidData),
            _ => Err(Error::InvalidData),
        }
    }
}

const fn compound<const LIMIT: usize>() -> StreamCodec<Tag> {
    StreamCodec::new(
        |b, t| match t {
            Tag::Compound(_) => b.write_limited(t, LIMIT),
            _ => Err(Error::InvalidData),
        },
        |b| match b.read_limited(LIMIT)? {
            t @ Tag::Compound(_) => Ok(t),
            _ => Err(Error::InvalidData),
        },
    )
}
impl ByteBufCodecs {
    pub const COMPOUND_TAG: StreamCodec<Tag> = compound::<NORMAL>();
    pub const TRUSTED_COMPOUND_TAG: StreamCodec<Tag> = compound::<TRUSTED>();
}

/// Registry lookup needs the caller's current host on both sides.
pub struct RegistryCodec<T> {
    pub encode: fn(&mut FriendlyByteBuf, &dyn Host, &T) -> Result<(), Error>,
    pub decode: fn(&mut FriendlyByteBuf, &dyn Host) -> Result<T, Error>,
}
pub trait ItemStackCodecs: Sized {
    const STREAM_CODEC: RegistryCodec<Self>;
    const OPTIONAL_STREAM_CODEC: RegistryCodec<Option<Self>>;
}
impl ItemStackCodecs for ItemStack {
    const STREAM_CODEC: RegistryCodec<Self> = RegistryCodec {
        encode: |b, h, v| b.write_item(h, Some(v)),
        decode: |b, h| b.read_item(h)?.ok_or(Error::InvalidData),
    };
    const OPTIONAL_STREAM_CODEC: RegistryCodec<Option<Self>> = RegistryCodec {
        encode: |b, h, v| b.write_item(h, v.as_ref()),
        decode: FriendlyByteBuf::read_item,
    };
}
