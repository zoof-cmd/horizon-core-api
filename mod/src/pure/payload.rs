//! Identifiers for application-defined packet payloads.
use std::marker::PhantomData;

/// A payload declares its typed channel; transport registration remains explicit.
pub trait CustomPacketPayload: Sized {
    fn payload_type() -> PayloadType<Self>;
}

/// Java `CustomPacketPayload.Type`: the type parameter prevents mixing payloads.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct PayloadType<T> {
    id: &'static str,
    marker: PhantomData<fn() -> T>,
}
impl<T> PayloadType<T> {
    pub const fn new(id: &'static str) -> Self {
        Self {
            id,
            marker: PhantomData,
        }
    }
    pub const fn id(&self) -> &'static str {
        self.id
    }
}
impl<T> Copy for PayloadType<T> {}
impl<T> Clone for PayloadType<T> {
    fn clone(&self) -> Self {
        *self
    }
}

use super::stream_codec::StreamCodec;
use super::{bytebuf::FriendlyByteBuf, stream_codec::MAX_FRAME};
use std::any::Any;
use std::any::TypeId;

/// One Rust message type per nonnegative discriminator.
pub struct Messages<H> {
    version: String,
    codecs: BTreeMap<TypeId, (i32, Box<dyn Any + Send + Sync>)>,
    handlers: BTreeMap<i32, H>,
}
impl<H> Messages<H> {
    pub fn new(
        version: &str,
        client: impl FnOnce(&str) -> bool,
        server: impl FnOnce(&str) -> bool,
    ) -> Result<Self, String> {
        if version.trim().is_empty() || !client(version) || !server(version) {
            return Err("protocol version rejected".into());
        }
        Ok(Self {
            version: version.into(),
            codecs: BTreeMap::new(),
            handlers: BTreeMap::new(),
        })
    }
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn add<M: 'static>(
        &mut self,
        id: i32,
        codec: StreamCodec<M>,
        handler: H,
    ) -> Result<(), String> {
        if id < 0 || self.handlers.contains_key(&id) {
            return Err(format!("invalid or duplicate discriminator {id}"));
        }
        let key = TypeId::of::<M>();
        if self.codecs.contains_key(&key) {
            return Err("duplicate message type".into());
        }
        self.codecs.insert(key, (id, Box::new(codec)));
        self.handlers.insert(id, handler);
        Ok(())
    }
    pub fn encode<M: 'static>(&self, value: &M) -> Result<Vec<u8>, String> {
        let (id, codec) = self
            .codecs
            .get(&TypeId::of::<M>())
            .ok_or("unknown message type")?;
        let codec = codec
            .downcast_ref::<StreamCodec<M>>()
            .ok_or("wrong message type")?;
        let mut buf = FriendlyByteBuf::bounded(MAX_FRAME);
        buf.write_var_int(*id);
        buf.write_bytes(&codec.encode_frame(value).map_err(|e| format!("{e:?}"))?);
        buf.finish().map_err(|e| format!("{e:?}"))
    }
    pub fn route(&self, frame: Vec<u8>) -> Result<(&H, Vec<u8>), String> {
        if frame.len() > MAX_FRAME {
            return Err("oversized message".into());
        }
        let mut buf = FriendlyByteBuf::from_bytes(frame);
        let id = buf.read_var_int().map_err(|e| format!("{e:?}"))?;
        Ok((
            self.handlers.get(&id).ok_or("unknown discriminator")?,
            buf.unread().to_vec(),
        ))
    }
}
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

pub struct Endpoint<T, K> {
    pub codec: StreamCodec<T>,
    token: Arc<OnceLock<K>>,
}
impl<T, K> Endpoint<T, K> {
    pub fn token(&self) -> Result<&K, String> {
        self.token
            .get()
            .ok_or_else(|| "payload registry not installed".into())
    }
}
struct Entry<K, H> {
    codec: Box<dyn Any + Send + Sync>,
    token: Arc<OnceLock<K>>,
    handler: Option<H>,
}
pub struct Direction<K, H> {
    entries: BTreeMap<&'static str, Entry<K, H>>,
    closed: bool,
}
impl<K, H> Default for Direction<K, H> {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
            closed: false,
        }
    }
}
impl<K, H> Direction<K, H> {
    pub fn register<T: 'static>(
        &mut self,
        ty: PayloadType<T>,
        codec: StreamCodec<T>,
    ) -> Result<Endpoint<T, K>, String> {
        if self.closed {
            return Err("payload registration closed".into());
        }
        if self.entries.contains_key(ty.id()) {
            return Err(format!("duplicate payload {}", ty.id()));
        }
        let token = Arc::new(OnceLock::new());
        self.entries.insert(
            ty.id(),
            Entry {
                codec: Box::new(codec),
                token: token.clone(),
                handler: None,
            },
        );
        Ok(Endpoint { codec, token })
    }
    pub fn receive<T: 'static>(
        &mut self,
        ty: PayloadType<T>,
        make: impl FnOnce(StreamCodec<T>) -> H,
    ) -> Result<(), String> {
        if self.closed {
            return Err("payload registration closed".into());
        }
        let entry = self
            .entries
            .get_mut(ty.id())
            .ok_or_else(|| format!("unknown payload {}", ty.id()))?;
        if entry.handler.is_some() {
            return Err(format!("duplicate receiver {}", ty.id()));
        }
        let codec = entry
            .codec
            .downcast_ref::<StreamCodec<T>>()
            .ok_or("wrong payload type")?;
        entry.handler = Some(make(*codec));
        Ok(())
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.closed {
            return Err("payload registration closed".into());
        }
        for (id, entry) in &self.entries {
            if entry.handler.is_none() {
                return Err(format!("missing receiver {id}"));
            }
        }
        Ok(())
    }
    pub fn close(&mut self) -> Result<BTreeMap<&'static str, (Arc<OnceLock<K>>, H)>, String> {
        self.validate()?;
        self.closed = true;
        Ok(std::mem::take(&mut self.entries)
            .into_iter()
            .map(|(id, e)| (id, (e.token, e.handler.expect("validated"))))
            .collect())
    }
}
