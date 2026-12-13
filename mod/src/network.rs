//! Negotiated, typed play packets. Call `register` in the consumer's registration phase.
//! Keep the token returned by `play_to_server_typed` or `play_to_client_typed` for sending.
pub use mod_api::{PayloadCodec, PayloadId, PayloadRegistrar, ToClient, ToServer};
pub use crate::pure::bytebuf::{Error as ByteBufError, FriendlyByteBuf};
pub use crate::pure::stream_codec::{ByteBufCodecs, StreamCodec, Composite, encode_optional, decode_optional, encode_list, decode_list};
pub use crate::pure::payload::{CustomPacketPayload, PayloadType};
pub fn register<R>(r: &mut dyn mod_api::Registrar, version: &str, declare: impl FnOnce(&mut PayloadRegistrar<'_>) -> R) -> R {
    declare(&mut r.payload_handlers().registrar(version))
}
