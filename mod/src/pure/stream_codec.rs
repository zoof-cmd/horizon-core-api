//! Explicit packet codecs; no dependency on the SDK's separate typed wire format.
use super::bytebuf::{Error, FriendlyByteBuf};

/// SDK PayloadCodec for Vec<u8> permits 4096 list entries. The SDK owns
/// the outer length and schema; bump the protocol version for codec changes.
pub const MAX_FRAME: usize = 4096;
impl<T> StreamCodec<T> {
    pub fn encode_frame(self, value: &T) -> Result<Vec<u8>, Error> {
        let mut buf = FriendlyByteBuf::bounded(MAX_FRAME);
        (self.encode)(&mut buf, value)?;
        let bytes = buf.finish()?;
        if bytes.len() > MAX_FRAME { return Err(Error::Length); }
        Ok(bytes)
    }
    pub fn decode_frame(self, bytes: Vec<u8>) -> Result<T, Error> {
        if bytes.len() > MAX_FRAME { return Err(Error::Length); }
        let mut buf = FriendlyByteBuf::from_bytes(bytes);
        let value = (self.decode)(&mut buf)?;
        if buf.remaining() != 0 { return Err(Error::TrailingBytes); }
        Ok(value)
    }
}

pub struct StreamCodec<T> {
    pub encode: fn(&mut FriendlyByteBuf, &T) -> Result<(), Error>,
    pub decode: fn(&mut FriendlyByteBuf) -> Result<T, Error>,
}
impl<T> Copy for StreamCodec<T> {}
impl<T> Clone for StreamCodec<T> { fn clone(&self) -> Self { *self } }
impl<T> StreamCodec<T> {
    pub const fn new(encode: fn(&mut FriendlyByteBuf, &T) -> Result<(), Error>, decode: fn(&mut FriendlyByteBuf) -> Result<T, Error>) -> Self { Self { encode, decode } }
}

/// A tuple of one to six field codecs, in packet order.
pub trait Composite {
    type Value;
    fn encode_fields(&self, buffer: &mut FriendlyByteBuf, value: &Self::Value) -> Result<(), Error>;
    fn decode_fields(&self, buffer: &mut FriendlyByteBuf) -> Result<Self::Value, Error>;
}
macro_rules! composite {
    ($( $name:ident : $index:tt ),+) => {
        impl<$($name),+> Composite for ($(StreamCodec<$name>,)+) {
            type Value = ($($name,)+);
            fn encode_fields(&self, buffer: &mut FriendlyByteBuf, value: &Self::Value) -> Result<(), Error> {
                $((self.$index.encode)(buffer, &value.$index)?;)+
                Ok(())
            }
            fn decode_fields(&self, buffer: &mut FriendlyByteBuf) -> Result<Self::Value, Error> {
                Ok(($((self.$index.decode)(buffer)?,)+))
            }
        }
    };
}
composite!(A:0);
composite!(A:0,B:1);
composite!(A:0,B:1,C:2);
composite!(A:0,B:1,C:2,D:3);
composite!(A:0,B:1,C:2,D:3,E:4);
composite!(A:0,B:1,C:2,D:3,E:4,F:5);

pub struct ByteBufCodecs;
impl ByteBufCodecs {
    pub const VAR_INT: StreamCodec<i32> = StreamCodec::new(|b,v| { b.write_var_int(*v); Ok(()) }, |b| b.read_var_int());
    pub const INT: StreamCodec<i32> = StreamCodec::new(|b,v| { b.write_bytes(&v.to_be_bytes()); Ok(()) }, |b| Ok(i32::from_be_bytes(b.read_bytes(4)?.try_into().unwrap())));
    pub const LONG: StreamCodec<i64> = StreamCodec::new(|b,v| { b.write_bytes(&v.to_be_bytes()); Ok(()) }, |b| Ok(i64::from_be_bytes(b.read_bytes(8)?.try_into().unwrap())));
    pub const FLOAT: StreamCodec<f32> = StreamCodec::new(|b,v| { b.write_bytes(&v.to_be_bytes()); Ok(()) }, |b| Ok(f32::from_be_bytes(b.read_bytes(4)?.try_into().unwrap())));
    pub const DOUBLE: StreamCodec<f64> = StreamCodec::new(|b,v| { b.write_bytes(&v.to_be_bytes()); Ok(()) }, |b| Ok(f64::from_be_bytes(b.read_bytes(8)?.try_into().unwrap())));
    pub const BOOL: StreamCodec<bool> = StreamCodec::new(|b,v| { b.write_bytes(&[*v as u8]); Ok(()) }, |b| Ok(b.read_bytes(1)?[0] != 0));
    pub const STRING_UTF8: StreamCodec<String> = StreamCodec::new(|b,v| b.write_utf(v,32767), |b| b.read_utf(32767));
}

pub fn encode_optional<T>(codec: StreamCodec<T>, b: &mut FriendlyByteBuf, value: &Option<T>) -> Result<(), Error> {
    (ByteBufCodecs::BOOL.encode)(b, &value.is_some())?;
    if let Some(value) = value { (codec.encode)(b, value)?; }
    Ok(())
}
pub fn decode_optional<T>(codec: StreamCodec<T>, b: &mut FriendlyByteBuf) -> Result<Option<T>, Error> {
    if (ByteBufCodecs::BOOL.decode)(b)? { Ok(Some((codec.decode)(b)?)) } else { Ok(None) }
}
pub fn encode_list<T>(codec: StreamCodec<T>, b: &mut FriendlyByteBuf, values: &[T], max: usize) -> Result<(), Error> {
    if values.len() > max || values.len() > i32::MAX as usize { return Err(Error::Length); }
    b.write_var_int(values.len() as i32);
    for value in values { (codec.encode)(b, value)?; }
    Ok(())
}
pub fn decode_list<T>(codec: StreamCodec<T>, b: &mut FriendlyByteBuf, max: usize) -> Result<Vec<T>, Error> {
    let n = b.read_var_int()?;
    if n < 0 || n as usize > max { return Err(Error::Length); }
    let mut values = Vec::new();
    for _ in 0..n { values.push((codec.decode)(b)?); }
    Ok(values)
}
