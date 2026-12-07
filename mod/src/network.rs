//! Negotiated, typed play packets. Call `register` in the consumer's registration phase.
//! Keep the token returned by `play_to_server_typed` or `play_to_client_typed` for sending.
pub use mod_api::{PayloadCodec, PayloadId, PayloadRegistrar, ToClient, ToServer};
pub fn register<R>(r: &mut dyn mod_api::Registrar, version: &str, declare: impl FnOnce(&mut PayloadRegistrar<'_>) -> R) -> R {
    declare(&mut r.payload_handlers().registrar(version))
}
